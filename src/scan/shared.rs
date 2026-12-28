//! The state that the scan threads share: folders still to read and everything found so far.

use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::entry::FileId;
use super::{Entry, EntryKind, Filesystems, Progress, ScanReport, UnreadableFolder};
use crate::tree::{NodeId, NodeKind, ROOT, Tree};

/// A folder that is waiting to be read.
pub struct FolderJob {
    pub path: PathBuf,
    pub node: NodeId,
}

pub struct Shared {
    root_device: u64,
    filesystems: Filesystems,
    cancelled: AtomicBool,
    state: Mutex<State>,
    /// Signalled when there are new jobs and when the scan is over.
    changed: Condvar,
}

struct State {
    waiting: Vec<FolderJob>,
    /// Folders that are waiting or being read. The scan is complete when it reaches zero.
    unfinished: usize,
    /// Folders seen so far: bind mounts and macOS firmlinks show the same folder twice.
    seen_folders: HashSet<FileId>,
    /// The node that carries the size of each hard linked file.
    hard_links: HashMap<FileId, NodeId>,
    bytes: u64,
    /// The last numbers, once the report was taken out.
    final_progress: Option<Progress>,
    report: ScanReport,
}

impl Shared {
    /// `root` describes the folder at `path`.
    pub fn new(path: PathBuf, root: Entry, filesystems: Filesystems) -> Self {
        let mut tree = Tree::new(root.name, root.allocated);
        tree.set_modified(ROOT, root.modified);
        let state = State {
            waiting: vec![FolderJob { path, node: ROOT }],
            unfinished: 1,
            seen_folders: HashSet::from([root.id]),
            hard_links: HashMap::new(),
            bytes: root.allocated,
            final_progress: None,
            report: ScanReport { tree, folders: 1, ..ScanReport::default() },
        };
        Self {
            root_device: root.id.device,
            filesystems,
            cancelled: AtomicBool::new(false),
            state: Mutex::new(state),
            changed: Condvar::new(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_over(&self, state: &State) -> bool {
        self.is_cancelled() || state.unfinished == 0
    }

    /// Waits for a folder to read. Returns `None` when the scan is over.
    pub fn next_job(&self) -> Option<FolderJob> {
        let must_wait = |state: &mut State| state.waiting.is_empty() && !self.is_over(state);
        let mut state =
            self.changed.wait_while(self.lock(), must_wait).unwrap_or_else(PoisonError::into_inner);
        if self.is_over(&state) { None } else { state.waiting.pop() }
    }

    /// Must be called once for every job that `next_job` returned.
    pub fn finish_job(&self) {
        let mut state = self.lock();
        state.unfinished -= 1;
        if state.unfinished == 0 {
            self.changed.notify_all();
        }
    }

    pub fn add_entries(&self, job: &FolderJob, entries: Vec<Entry>) {
        let mut state = self.lock();
        for entry in entries {
            if self.filesystems == Filesystems::RootOnly && entry.id.device != self.root_device {
                state.report.skipped_mounts += 1;
            } else {
                state.add_entry(job, entry);
            }
        }
        if !state.waiting.is_empty() {
            self.changed.notify_all();
        }
    }

    pub fn report_unreadable(&self, folder: UnreadableFolder) {
        self.lock().report.unreadable.push(folder);
    }

    pub fn progress(&self) -> Progress {
        self.lock().progress()
    }

    pub fn wait_until_over(&self, timeout: Duration) -> bool {
        let running = |state: &mut State| !self.is_over(state);
        let waited = self.changed.wait_timeout_while(self.lock(), timeout, running);
        let (state, _) = waited.unwrap_or_else(PoisonError::into_inner);
        self.is_over(&state)
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub fn cancel(&self) {
        // Set under the lock, otherwise a thread about to wait could miss the signal.
        let _state = self.lock();
        self.cancelled.store(true, Ordering::Relaxed);
        self.changed.notify_all();
    }

    pub fn take_report(&self) -> ScanReport {
        let mut state = self.lock();
        state.final_progress = Some(state.progress());
        std::mem::take(&mut state.report)
    }
}

/// macOS shows the files of the startup disk twice, below `/` and in this folder.
/// People know them by the first path, so the whole disk is scanned without the second one.
fn is_second_view(root: &OsStr, path: &Path) -> bool {
    cfg!(target_os = "macos") && root == "/" && path == Path::new("/System/Volumes/Data")
}

impl State {
    fn progress(&self) -> Progress {
        self.final_progress.unwrap_or(Progress {
            files: self.report.files,
            folders: self.report.folders,
            bytes: self.bytes,
            unreadable: self.report.unreadable.len(),
        })
    }

    fn add_entry(&mut self, job: &FolderJob, entry: Entry) {
        match entry.kind {
            EntryKind::Folder => self.add_folder(job, entry),
            EntryKind::File => {
                self.add_file(job, entry);
            }
            EntryKind::HardLinkedFile => self.add_hard_link(job, entry),
        }
    }

    fn add_folder(&mut self, job: &FolderJob, entry: Entry) {
        if !self.seen_folders.insert(entry.id) {
            return;
        }
        let path = job.path.join(&entry.name);
        if is_second_view(&self.report.tree.node(ROOT).name, &path) {
            return;
        }
        let node = self.report.tree.add(job.node, entry.name, NodeKind::Folder, entry.allocated);
        self.report.tree.set_modified(node, entry.modified);
        self.report.folders += 1;
        self.bytes = self.bytes.saturating_add(entry.allocated);
        self.waiting.push(FolderJob { path, node });
        self.unfinished += 1;
    }

    fn add_file(&mut self, job: &FolderJob, entry: Entry) -> NodeId {
        self.report.files += 1;
        self.bytes = self.bytes.saturating_add(entry.allocated);
        let node = self.report.tree.add(job.node, entry.name, NodeKind::File, entry.allocated);
        self.report.tree.set_modified(node, entry.modified);
        node
    }

    /// The link with the smallest path carries the size, so that every scan gives the same result.
    fn add_hard_link(&mut self, job: &FolderJob, entry: Entry) {
        let (id, allocated) = (entry.id, entry.allocated);
        let new = self.add_file(job, entry);
        let Some(&counted) = self.hard_links.get(&id) else {
            self.hard_links.insert(id, new);
            return;
        };
        self.bytes = self.bytes.saturating_sub(allocated);
        let tree = &mut self.report.tree;
        if tree.path(new) < tree.path(counted) {
            tree.mark_as_extra_hard_link(counted);
            self.hard_links.insert(id, new);
        } else {
            tree.mark_as_extra_hard_link(new);
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
