//! Command line arguments.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use crate::filter::{AgeLimit, Filter};
use crate::plain::Topic;
use crate::scan::{Filesystems, Target};

mod values;

pub const DEFAULT_FOLDER_COUNT: usize = 20;
const LONG_OPTIONS_WITHOUT_VALUE: [&str; 9] = [
    "--help",
    "--version",
    "--plain",
    "--json",
    "--csv",
    "--gui",
    "--choose-folder",
    "--all-filesystems",
    "--mcp",
];

pub const HELP: &str = "\
atlas-disk: shows what takes up disk space. In the terminal it only reads.

Usage: atlas-disk [OPTIONS] [PATH]

Arguments:
  [PATH]                 Folder to scan (default: current folder)

Output:
  -p, --plain            Print the largest folders instead of the treemap
                         (automatic when the output is not a terminal)
      --show <WHAT>      Print something else: folders, files, old, types,
                         cleanup or duplicates (duplicates reads file contents)
      --json             Print the totals and the largest folders as JSON
      --csv              Print every file and folder as CSV
      --gui              Open a window (needs a build with the 'gui' feature)
      --choose-folder    Open the window and choose there what to scan
  -n, --count <N>        Number of printed lines, except for CSV (default: 20)

Filter:
      --min-size <SIZE>  Only files of at least this size, such as 500K, 10M or 2G
      --older-than <DAYS>  Only files that did not change for this many days
      --newer-than <DAYS>  Only files that changed within this many days
      --type <TYPE>      Only video, image, audio, document, archive, code,
                         program or other files

Saved scans:
      --save <FILE>      Save the scan to a new file
      --open <FILE>      Show a saved scan instead of scanning
      --compare <FILE>   Print what grew since a saved scan

Other options:
      --all-filesystems  Also scan other file systems mounted below PATH
  -h, --help             Show this help
  -V, --version          Show the version

AI assistants:
      --mcp              Answer an assistant such as Claude over the Model Context
                         Protocol. It can ask for reports, but not delete anything

Treemap keys:
  up/down or k/j         Select an entry
  PgUp/PgDn, Home/End    Move faster
  Enter, right or l      Open the selected folder
  Backspace, left or h   Go back to the parent folder
  /                      Search by name, Esc ends the search
  r                      Scan again
  q, Esc or Ctrl-C       Quit
  Mouse                  Click selects, a second click opens, right click goes back
";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    /// Answers an AI assistant.
    Mcp,
    Scan(ScanRequest),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ScanRequest {
    pub target: Target,
    pub start: Start,
    pub output: OutputMode,
    pub folder_count: usize,
    pub topic: Topic,
    pub filter: Filter,
    pub files: ScanFiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    AtOnce,
    /// The window asks for the folder first.
    AfterChoosing,
}

/// Files with saved scans.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ScanFiles {
    pub save: Option<PathBuf>,
    pub open: Option<PathBuf>,
    pub compare: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// The treemap when the output is a terminal, plain text otherwise.
    Automatic,
    Plain,
    Json,
    Csv,
    Window,
}

/// What was read so far.
struct Parsed {
    root: Option<PathBuf>,
    start: Start,
    filesystems: Filesystems,
    output: OutputMode,
    folder_count: usize,
    topic: Option<Topic>,
    filter: Filter,
    files: ScanFiles,
}

pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let mut parsed = Parsed::new();
    while let Some(argument) = arguments.next() {
        let (option, attached_value) = split_attached_value(&argument);
        if let Some(name) = option.filter(|name| LONG_OPTIONS_WITHOUT_VALUE.contains(name))
            && attached_value.is_some()
        {
            return Err(format!("option '{name}' does not take a value"));
        }
        let mut value = || attached_value.map(OsString::from).or_else(|| arguments.next());
        match option {
            Some("-h" | "--help") => return Ok(Command::Help),
            Some("-V" | "--version") => return Ok(Command::Version),
            Some("--mcp") => return Ok(Command::Mcp),
            Some("-p" | "--plain") => parsed.set_output(OutputMode::Plain)?,
            Some("--json") => parsed.set_output(OutputMode::Json)?,
            Some("--csv") => parsed.set_output(OutputMode::Csv)?,
            Some("--gui") => parsed.set_output(OutputMode::Window)?,
            Some("--choose-folder") => {
                parsed.set_output(OutputMode::Window)?;
                parsed.start = Start::AfterChoosing;
            }
            Some("-n" | "--count") => parsed.folder_count = values::count(value())?,
            Some("--show") => parsed.topic = Some(values::topic(value())?),
            Some("--min-size") => parsed.filter.min_size = values::size(value())?,
            Some(name @ "--older-than") => {
                parsed.set_age(AgeLimit::OlderThan(values::days(name, value())?))?;
            }
            Some(name @ "--newer-than") => {
                parsed.set_age(AgeLimit::NewerThan(values::days(name, value())?))?;
            }
            Some("--type") => parsed.filter.file_type = Some(values::file_type(value())?),
            Some(name @ "--save") => parsed.files.save = Some(file(name, value())?),
            Some(name @ "--open") => parsed.files.open = Some(file(name, value())?),
            Some(name @ "--compare") => parsed.files.compare = Some(file(name, value())?),
            Some("--all-filesystems") => parsed.filesystems = Filesystems::All,
            Some("--") => {
                for path in arguments.by_ref() {
                    parsed.set_root(path)?;
                }
            }
            _ if looks_like_option(&argument) => {
                return Err(format!("unknown option '{}'", argument.to_string_lossy()));
            }
            _ => parsed.set_root(argument)?,
        }
    }
    parsed.finish().map(Command::Scan)
}

impl Parsed {
    fn new() -> Self {
        Self {
            root: None,
            start: Start::AtOnce,
            filesystems: Filesystems::RootOnly,
            output: OutputMode::Automatic,
            folder_count: DEFAULT_FOLDER_COUNT,
            topic: None,
            filter: Filter::default(),
            files: ScanFiles::default(),
        }
    }

    fn set_output(&mut self, requested: OutputMode) -> Result<(), String> {
        if self.output != OutputMode::Automatic && self.output != requested {
            return Err("only one of --plain, --json, --csv and --gui can be used".to_string());
        }
        self.output = requested;
        Ok(())
    }

    fn set_age(&mut self, limit: AgeLimit) -> Result<(), String> {
        if self.filter.age.is_some() {
            return Err("only one of --older-than and --newer-than can be used".to_string());
        }
        self.filter.age = Some(limit);
        Ok(())
    }

    fn set_root(&mut self, path: OsString) -> Result<(), String> {
        if path.is_empty() {
            return Err("the path is empty".to_string());
        }
        if self.root.is_some() {
            return Err("only one path can be scanned".to_string());
        }
        self.root = Some(PathBuf::from(path));
        Ok(())
    }

    /// Checks the options that do not go together.
    fn finish(self) -> Result<ScanRequest, String> {
        let names_the_scan =
            self.files.open.is_some() || self.root.is_some() || self.filesystems == Filesystems::All;
        if self.start == Start::AfterChoosing && names_the_scan {
            return Err("--choose-folder takes no path, no --open and no --all-filesystems".to_string());
        }
        if self.files.open.is_some() && (self.root.is_some() || self.filesystems == Filesystems::All) {
            return Err("--open shows a saved scan, so it takes no path and no --all-filesystems".to_string());
        }
        if self.files.open.is_some() && self.files.save.is_some() {
            return Err("--open and --save cannot be used together".to_string());
        }
        if self.topic.is_some() && self.files.compare.is_some() {
            return Err("only one of --show and --compare can be used".to_string());
        }
        if self.files.save.is_some() && self.output == OutputMode::Window {
            return Err("--save does not go with --gui, the window has a button for it".to_string());
        }
        let is_plain = matches!(self.output, OutputMode::Automatic | OutputMode::Plain);
        let is_window = self.output == OutputMode::Window;
        if self.topic.is_some() && !is_plain {
            return Err("--show only changes the plain output".to_string());
        }
        if self.files.compare.is_some() && !is_plain && !is_window {
            return Err("--compare only works with the plain output and the window".to_string());
        }
        let asks_for_text = self.topic.is_some() || self.files.compare.is_some() || self.files.save.is_some();
        let is_automatic = self.output == OutputMode::Automatic;
        Ok(ScanRequest {
            start: self.start,
            target: Target {
                root: self.root.unwrap_or_else(|| PathBuf::from(".")),
                filesystems: self.filesystems,
            },
            output: if is_automatic && asks_for_text { OutputMode::Plain } else { self.output },
            folder_count: self.folder_count,
            topic: self.topic.unwrap_or_default(),
            filter: self.filter,
            files: self.files,
        })
    }
}

fn file(option: &str, value: Option<OsString>) -> Result<PathBuf, String> {
    let path = value.filter(|value| !value.is_empty());
    path.map(PathBuf::from).ok_or_else(|| format!("{option} needs a file"))
}

/// Splits `--name=value`. Anything else is returned whole; text that is not UTF-8 is no option.
fn split_attached_value(argument: &OsStr) -> (Option<&str>, Option<&str>) {
    let text = argument.to_str();
    match text.and_then(|text| text.split_once('=')) {
        Some((name, value)) if name.len() > 2 && name.starts_with("--") => (Some(name), Some(value)),
        _ => (text, None),
    }
}

fn looks_like_option(argument: &OsStr) -> bool {
    argument.len() > 1 && argument.as_encoded_bytes().starts_with(b"-")
}

#[cfg(test)]
mod tests;
