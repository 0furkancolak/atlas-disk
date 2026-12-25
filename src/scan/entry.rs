//! What the scan needs to know about one file. The same on macOS and Linux.

use std::ffi::OsString;
use std::fs::{DirEntry, Metadata};
use std::io;
use std::os::unix::fs::MetadataExt;

/// `st_blocks` counts in this unit, whatever the block size of the file system is.
const BLOCK_SIZE: u64 = 512;

/// Identifies a file or folder: all its hard links share the same value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId {
    pub device: u64,
    pub inode: u64,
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
        let metadata = item.metadata()?;
        Ok(Self {
            name: item.file_name(),
            kind: kind(&metadata),
            id: file_id(&metadata),
            allocated: allocated_size(&metadata),
            modified: metadata.mtime(),
        })
    }
}

fn kind(metadata: &Metadata) -> EntryKind {
    if metadata.is_dir() {
        EntryKind::Folder
    } else if metadata.nlink() > 1 {
        EntryKind::HardLinkedFile
    } else {
        EntryKind::File
    }
}

pub fn file_id(metadata: &Metadata) -> FileId {
    FileId { device: metadata.dev(), inode: metadata.ino() }
}

pub fn allocated_size(metadata: &Metadata) -> u64 {
    metadata.blocks().saturating_mul(BLOCK_SIZE)
}
