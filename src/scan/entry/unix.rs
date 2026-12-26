//! The same on macOS and Linux.

use std::ffi::OsString;
use std::fs::Metadata;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::{Entry, EntryKind, FileId};

pub type FileNumber = u64;

/// `st_blocks` counts in this unit, whatever the block size of the file system is.
const BLOCK_SIZE: u64 = 512;

pub fn describe(_path: &Path, metadata: &Metadata, name: OsString) -> io::Result<Entry> {
    Ok(Entry {
        name,
        kind: kind(metadata),
        id: FileId { device: metadata.dev(), number: metadata.ino() },
        allocated: metadata.blocks().saturating_mul(BLOCK_SIZE),
        modified: metadata.mtime(),
    })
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

/// Paths look the same to the system and to people.
pub fn readable_path(path: &Path) -> PathBuf {
    path.to_path_buf()
}
