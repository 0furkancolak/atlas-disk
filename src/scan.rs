//! Reads a directory tree with several threads.

mod entry;
mod shared;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::tree::Tree;
use entry::{Entry, EntryKind};
use shared::{FolderJob, Shared};

const MIN_THREADS: usize = 4;
const MAX_THREADS: usize = 16;
/// Entries are handed over in batches so that huge folders still show progress.
const BATCH_SIZE: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filesystems {
    /// Skip everything that is mounted below the scanned folder.
    RootOnly,
    All,
}

/// What to scan. Kept so that the same scan can be repeated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub root: PathBuf,
    pub filesystems: Filesystems,
}

impl Target {
    pub fn scan(&self) -> io::Result<Scan> {
        start(&self.root, self.filesystems)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Progress {
    pub files: usize,
    pub folders: usize,
    pub bytes: u64,
    pub unreadable: usize,
}

/// A folder that could not be read, or only in part.
#[derive(Debug)]
pub struct UnreadableFolder {
    pub path: PathBuf,
    pub error: io::Error,
}

impl Clone for UnreadableFolder {
    fn clone(&self) -> Self {
        let error = io::Error::new(self.error.kind(), self.error.to_string());
        Self { path: self.path.clone(), error }
    }
}

#[derive(Debug, Default)]
pub struct ScanReport {
    pub tree: Tree,
    pub files: usize,
    pub folders: usize,
    pub unreadable: Vec<UnreadableFolder>,
    /// Entries left out because they are on another file system.
    pub skipped_mounts: usize,
}

/// A scan that is running in the background.
pub struct Scan {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

/// Starts to scan `root`. Only a root that is not a readable folder is an error;
/// everything below it that cannot be read is listed in the report.
fn start(root: &Path, filesystems: Filesystems) -> io::Result<Scan> {
    // The folder the user names is followed even if it is a link, like /tmp on macOS.
    let root = fs::canonicalize(root)?;
    if !root.symlink_metadata()?.is_dir() {
        return Err(io::Error::new(io::ErrorKind::NotADirectory, "not a folder"));
    }
    // Without a readable root there is nothing to show.
    fs::read_dir(&root)?;

    let entry = Entry::read_root(&root)?;
    let shared = Arc::new(Shared::new(root, entry, filesystems));
    let mut scan = Scan { shared, threads: Vec::new() };
    for _ in 0..thread_count() {
        scan.add_thread().inspect_err(|_| scan.cancel())?;
    }
    Ok(scan)
}

/// Threads mostly wait for the disk, so a few more than the processor count do not hurt.
fn thread_count() -> usize {
    thread::available_parallelism().map_or(MIN_THREADS, |count| count.get().clamp(MIN_THREADS, MAX_THREADS))
}

/// Watches and stops a scan that another thread waits for.
#[cfg(feature = "gui")]
#[derive(Clone)]
pub struct ScanControl {
    shared: Arc<Shared>,
}

#[cfg(feature = "gui")]
impl ScanControl {
    pub fn progress(&self) -> Progress {
        self.shared.progress()
    }

    pub fn cancel(&self) {
        self.shared.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.shared.is_cancelled()
    }
}

impl Scan {
    #[cfg(feature = "gui")]
    pub fn control(&self) -> ScanControl {
        ScanControl { shared: Arc::clone(&self.shared) }
    }

    fn add_thread(&mut self) -> io::Result<()> {
        let shared = Arc::clone(&self.shared);
        let thread = thread::Builder::new().name("scan".to_string()).spawn(move || {
            while let Some(job) = shared.next_job() {
                scan_folder(&shared, &job);
                shared.finish_job();
            }
        })?;
        self.threads.push(thread);
        Ok(())
    }

    pub fn progress(&self) -> Progress {
        self.shared.progress()
    }

    /// Waits until the scan is over, but not longer than `timeout`. Returns whether it is over.
    pub fn wait(&self, timeout: Duration) -> bool {
        self.shared.wait_until_over(timeout)
    }

    /// Asks the threads to stop. Does not wait, because a thread may hang on a dead network disk.
    pub fn cancel(&self) {
        self.shared.cancel();
    }

    /// Waits for the scan and returns what it found.
    pub fn finish(self) -> ScanReport {
        for thread in self.threads {
            // A panic has already ended the whole program, see the profiles in Cargo.toml.
            let _ = thread.join();
        }
        let mut report = self.shared.take_report();
        report.tree.add_up_sizes();
        report.unreadable.sort_by(|a, b| a.path.cmp(&b.path));
        report
    }
}

fn scan_folder(shared: &Shared, job: &FolderJob) {
    if let Err(error) = read_entries(shared, job)
        // The folder was deleted while the scan was running.
        && error.kind() != io::ErrorKind::NotFound
    {
        shared.report_unreadable(UnreadableFolder { path: entry::readable_path(&job.path), error });
    }
}

/// Reads as much as possible and returns the first error at the end.
fn read_entries(shared: &Shared, job: &FolderJob) -> io::Result<()> {
    let mut batch = Vec::new();
    let mut result = Ok(());
    for item in fs::read_dir(&job.path)? {
        if shared.is_cancelled() {
            return Ok(());
        }
        match item.and_then(|item| Entry::read(&item)) {
            Ok(entry) => batch.push(entry),
            // The file was deleted while the scan was running.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => result = result.and(Err(error)),
        }
        if batch.len() == BATCH_SIZE {
            shared.add_entries(job, std::mem::take(&mut batch));
        }
    }
    shared.add_entries(job, batch);
    result
}

#[cfg(test)]
mod tests;
