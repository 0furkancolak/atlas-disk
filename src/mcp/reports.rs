//! The work behind the tools. Long work is kept between two calls, because assistants give up on
//! a call that takes minutes.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::cleanup;
use crate::duplicates::{self, Control, Duplicates};
use crate::format;
use crate::plain::{self, Topic};
use crate::scan::{Filesystems, Scan, ScanReport, Target};

pub const DEFAULT_COUNT: usize = 20;
/// More would only fill the memory of the assistant.
pub const MAX_COUNT: usize = 500;
pub const TOPICS: [(&str, Topic); 6] = [
    ("folders", Topic::Folders),
    ("files", Topic::Files),
    ("old", Topic::OldFiles),
    ("types", Topic::Types),
    ("cleanup", Topic::Cleanup),
    ("duplicates", Topic::Duplicates),
];
const LONGEST_ANSWER: Duration = Duration::from_secs(45);

pub struct Reports {
    patience: Duration,
    running: Option<Running>,
    kept: Option<Kept>,
}

struct Running {
    path: PathBuf,
    scan: Scan,
}

struct Kept {
    path: PathBuf,
    scanned: Instant,
    report: Arc<ScanReport>,
    duplicates: Search,
}

/// The search for equal files.
enum Search {
    NotStarted,
    Running { control: Arc<Control>, found: Receiver<Duplicates> },
    Done(Duplicates),
}

struct Request {
    path: PathBuf,
    topic: Topic,
    count: usize,
    refresh: bool,
}

impl Default for Reports {
    fn default() -> Self {
        Self { patience: LONGEST_ANSWER, running: None, kept: None }
    }
}

impl Request {
    fn read(arguments: &Value) -> Result<Self, String> {
        let path = arguments["path"].as_str().ok_or("the argument 'path' is missing")?;
        let topic = match &arguments["topic"] {
            Value::Null => Topic::default(),
            name => {
                let known = TOPICS.iter().find(|(known, _)| name == known);
                known.ok_or_else(|| format!("unknown topic: {name}"))?.1
            }
        };
        let count = match &arguments["count"] {
            Value::Null => Some(DEFAULT_COUNT),
            count => count.as_u64().and_then(|count| usize::try_from(count).ok()),
        };
        let count = count.filter(|count| (1..=MAX_COUNT).contains(count));
        let count = count.ok_or_else(|| format!("'count' must be a number from 1 to {MAX_COUNT}"))?;
        let refresh = arguments["refresh"].as_bool().unwrap_or(false);
        Ok(Self { path: full_path(path)?, topic, count, refresh })
    }
}

fn full_path(text: &str) -> Result<PathBuf, String> {
    let home = || cleanup::home().ok_or("the home folder is not known");
    let path = match text.strip_prefix('~') {
        Some("") => home()?,
        Some(rest) if rest.starts_with(std::path::is_separator) => home()?.join(&rest[1..]),
        _ => PathBuf::from(text),
    };
    if path.is_absolute() { Ok(path) } else { Err("'path' must be a full path".to_string()) }
}

impl Reports {
    /// The text for the assistant. An error is a sentence it can act on.
    pub fn report(&mut self, arguments: &Value) -> Result<String, String> {
        let request = Request::read(arguments)?;
        if let Some(progress) = self.scan(&request)? {
            return Ok(progress);
        }
        let kept = self.kept.as_mut().ok_or("the scan was lost, try again")?;
        let age = kept.scanned.elapsed().as_secs();
        let report = Arc::clone(&kept.report);
        let text = if request.topic == Topic::Duplicates {
            match kept.duplicates(self.patience)? {
                Some(found) => plain::duplicates_text(&report, found, request.count),
                None => return Ok("Still comparing files. Make the same call again to go on.".to_string()),
            }
        } else {
            plain::text(&report, request.topic, request.count)
        };
        let text = text.map_err(|error| error.to_string())?;
        Ok(format!("{text}\nScanned {age} seconds ago. The sizes are the space taken on the disk.\n"))
    }

    /// Makes sure that the scan of the path is kept. Returns how far it is if it takes longer.
    fn scan(&mut self, request: &Request) -> Result<Option<String>, String> {
        let is_running = self.running.as_ref().is_some_and(|running| running.path == request.path);
        let is_kept = self.kept.as_ref().is_some_and(|kept| kept.path == request.path);
        if is_kept && !is_running && !request.refresh {
            return Ok(None);
        }
        if !is_running {
            let target = Target { root: request.path.clone(), filesystems: Filesystems::RootOnly };
            let scan = target.scan().map_err(|error| format!("{}: {error}", request.path.display()))?;
            if let Some(old) = self.running.replace(Running { path: request.path.clone(), scan }) {
                old.scan.cancel();
            }
        }
        let Some(running) = self.running.take() else { return Ok(None) };
        if !running.scan.wait(self.patience) {
            let progress = running.scan.progress();
            self.running = Some(running);
            let (files, size) = (format::count(progress.files, "file"), format::size(progress.bytes));
            return Ok(Some(format!(
                "Still scanning: {files}, {size} so far. Make the same call again to go on."
            )));
        }
        let report = Arc::new(running.scan.finish());
        let (scanned, duplicates) = (Instant::now(), Search::NotStarted);
        self.kept = Some(Kept { path: running.path, scanned, report, duplicates });
        Ok(None)
    }
}

impl Kept {
    /// Nothing while the search goes on.
    fn duplicates(&mut self, patience: Duration) -> Result<Option<&Duplicates>, String> {
        if matches!(self.duplicates, Search::NotStarted) {
            let (control, report) = (Arc::new(Control::default()), Arc::clone(&self.report));
            let (sender, found) = mpsc::channel();
            let searching = Arc::clone(&control);
            thread::spawn(move || sender.send(duplicates::find(&report.tree, &searching)));
            self.duplicates = Search::Running { control, found };
        }
        if let Search::Running { found, .. } = &self.duplicates {
            match found.recv_timeout(patience) {
                Ok(found) => self.duplicates = Search::Done(found),
                Err(RecvTimeoutError::Timeout) => return Ok(None),
                Err(RecvTimeoutError::Disconnected) => {
                    self.duplicates = Search::NotStarted;
                    return Err("the search for equal files stopped, try again".to_string());
                }
            }
        }
        match &self.duplicates {
            Search::Done(found) => Ok(Some(found)),
            _ => Ok(None),
        }
    }
}

/// A newer scan makes the search for equal files useless.
impl Drop for Kept {
    fn drop(&mut self) {
        if let Search::Running { control, .. } = &self.duplicates {
            control.cancel();
        }
    }
}

pub fn list_disks() -> String {
    let home = cleanup::home().map(|home| format!("Home folder: {}\n", format::clean_name(home.as_os_str())));
    home.unwrap_or_default() + &disks()
}

#[cfg(feature = "gui")]
fn disks() -> String {
    let line = |disk: crate::disks::Disk| {
        let (name, path) =
            (format::clean_name(disk.name.as_ref()), format::clean_name(disk.path.as_os_str()));
        let (free, total) = (format::size(disk.free), format::size(disk.total));
        format!("Disk {name}: {path}, {free} free of {total}\n")
    };
    crate::disks::list().into_iter().map(line).collect()
}

/// Without the window there is no way to ask the system for them.
#[cfg(not(feature = "gui"))]
fn disks() -> String {
    String::new()
}

#[cfg(test)]
mod tests;
