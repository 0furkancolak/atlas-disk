//! What the scan needs to know about one file.

use std::ffi::OsString;
use std::fs::DirEntry;
use std::io;
use std::path::Path;

#[cfg(unix)]
#[path = "entry/unix.rs"]
mod system;
#[cfg(windows)]
#[path = "entry/windows.rs"]
mod system;

/// Identifies a file or folder: all its hard links share the same value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId {
    pub device: u64,
    pub number: system::FileNumber,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Folder,
    File,
    HardLinkedFile,
}

#[derive(Debug)]
pub struct Entry {
    pub name: OsString,
    pub kind: EntryKind,
    pub id: FileId,
    pub allocated: u64,
    /// Last change of the contents, in seconds since 1970.
    pub modified: i64,
}

impl Entry {
    /// Describes the entry itself; symbolic links are not followed.
    pub fn read(item: &DirEntry) -> io::Result<Self> {
        system::describe(&item.path(), &item.metadata()?, item.file_name())
    }

    /// Describes the folder that is scanned. It carries its full path as its name.
    pub fn read_root(path: &Path) -> io::Result<Self> {
        system::describe(path, &path.symlink_metadata()?, readable_path(path).into_os_string())
    }
}

pub use system::readable_path;

#[cfg(all(test, windows))]
mod tests;
