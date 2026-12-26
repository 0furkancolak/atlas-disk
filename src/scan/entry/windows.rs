//! Listing a folder on Windows does not tell the size on the disk or the hard links, so every
//! entry is opened, but only to ask about it and never to read its contents.

use std::ffi::OsString;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf, Prefix};

use windows_sys::Win32::Storage::FileSystem::{
    FILE_COMPRESSION_INFO, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO,
    FILE_INFO_BY_HANDLE_CLASS, FILE_READ_ATTRIBUTES, FILE_STANDARD_INFO, FileCompressionInfo, FileIdInfo,
    FileStandardInfo, GetFileInformationByHandleEx,
};

use super::{Entry, EntryKind, FileId};

pub type FileNumber = u128;

/// File times count in units of 100 nanoseconds from the year 1601.
const FILE_TIMES_PER_SECOND: u64 = 10_000_000;
const SECONDS_FROM_1601_TO_1970: i64 = 11_644_473_600;

pub fn describe(path: &Path, metadata: &Metadata, name: OsString) -> io::Result<Entry> {
    // A drive that is mounted in a folder looks like a junction, but it is another file system.
    let is_folder = metadata.is_dir() || is_mounted_volume(path, metadata);
    let links = if is_folder { 0 } else { FILE_FLAG_OPEN_REPARSE_POINT };
    let file = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        // Without the first flag, folders cannot be opened.
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | links)
        .open(path)?;
    let standard: FILE_STANDARD_INFO = ask(&file, FileStandardInfo)?;
    let kind = match standard.NumberOfLinks {
        _ if is_folder => EntryKind::Folder,
        0 | 1 => EntryKind::File,
        _ => EntryKind::HardLinkedFile,
    };
    Ok(Entry {
        name,
        kind,
        id: file_id(&file)?,
        allocated: allocated_size(&file, &standard, is_folder),
        modified: seconds_since_1970(metadata.last_write_time()),
    })
}

fn is_mounted_volume(path: &Path, metadata: &Metadata) -> bool {
    metadata.is_symlink() && fs::read_link(path).is_ok_and(|target| names_volume(&target))
}

/// Volumes are mounted by a name like `\\?\Volume{0c5f...}\`, junctions lead to a path.
pub(super) fn names_volume(target: &Path) -> bool {
    let mut components = target.components();
    let Some(Component::Prefix(prefix)) = components.next() else { return false };
    let is_volume = matches!(prefix.kind(), Prefix::Verbatim(name)
        if name.to_string_lossy().to_ascii_lowercase().starts_with("volume{"));
    is_volume && !components.any(|component| matches!(component, Component::Normal(_)))
}

/// Compressed and sparse files take up less than their length. For all others the system answers
/// with the length itself, and the size of their blocks is what they really take up.
fn allocated_size(file: &File, standard: &FILE_STANDARD_INFO, is_folder: bool) -> u64 {
    let blocks = non_negative(standard.AllocationSize);
    if is_folder {
        return blocks;
    }
    match ask::<FILE_COMPRESSION_INFO>(file, FileCompressionInfo) {
        Ok(stored) if stored.CompressedFileSize < standard.EndOfFile => {
            non_negative(stored.CompressedFileSize)
        }
        // Some file systems, such as FAT, know no compression.
        _ => blocks,
    }
}

fn non_negative(size: i64) -> u64 {
    u64::try_from(size).unwrap_or(0)
}

fn file_id(file: &File) -> io::Result<FileId> {
    if let Ok(id) = ask::<FILE_ID_INFO>(file, FileIdInfo) {
        let number = u128::from_le_bytes(id.FileId.Identifier);
        return Ok(FileId { device: id.VolumeSerialNumber, number });
    }
    // FAT and many network drives only know the older and shorter form.
    let information = winapi_util::file::information(file)?;
    Ok(FileId { device: information.volume_serial_number(), number: information.file_index().into() })
}

/// The structures that the system may fill for `ask`. They hold numbers only.
trait Answer: Default {}
impl Answer for FILE_COMPRESSION_INFO {}
impl Answer for FILE_ID_INFO {}
impl Answer for FILE_STANDARD_INFO {}

/// `class` must be the one that belongs to the type of the answer.
fn ask<T: Answer>(file: &File, class: FILE_INFO_BY_HANDLE_CLASS) -> io::Result<T> {
    let mut answer = T::default();
    // SAFETY: the handle is open, and the system writes at most the given size into `answer`.
    let succeeded = unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            class,
            (&raw mut answer).cast(),
            size_of::<T>() as u32,
        )
    };
    if succeeded == 0 { Err(io::Error::last_os_error()) } else { Ok(answer) }
}

fn seconds_since_1970(file_time: u64) -> i64 {
    (file_time / FILE_TIMES_PER_SECOND) as i64 - SECONDS_FROM_1601_TO_1970
}

/// Turns `\\?\C:\data` into `C:\data` and `\\?\UNC\server\share` into `\\server\share`.
/// The scan needs the long form for deep folders, but people do not know it.
pub fn readable_path(path: &Path) -> PathBuf {
    let Some(Component::Prefix(prefix)) = path.components().next() else { return path.to_path_buf() };
    let (long_start, short_start) = match prefix.kind() {
        Prefix::VerbatimDisk(_) => (r"\\?\", ""),
        Prefix::VerbatimUNC(..) => (r"\\?\UNC\", r"\\"),
        _ => return path.to_path_buf(),
    };
    let rest = path.as_os_str().encode_wide().skip(long_start.len());
    let mut readable = OsString::from(short_start);
    readable.push(OsString::from_wide(&rest.collect::<Vec<_>>()));
    readable.into()
}
