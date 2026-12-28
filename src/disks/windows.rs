//! Goes through the drive letters.

use std::path::PathBuf;
use std::ptr::null_mut;

use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};

use super::Disk;

/// The numbers of `GetDriveTypeW`. Network and optical drives are left out.
const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
/// One of the flags of `GetVolumeInformationW`.
const FILE_READ_ONLY_VOLUME: u32 = 0x0008_0000;
/// The longest name of a disk, and the zero at its end.
const MAX_NAME: usize = 261;

pub fn list() -> Vec<Disk> {
    // SAFETY: takes nothing and only reads.
    let letters = unsafe { GetLogicalDrives() };
    (b'A'..=b'Z')
        .enumerate()
        .filter(|(bit, _)| letters & (1 << bit) != 0)
        .filter_map(|(_, letter)| disk(letter))
        .collect()
}

fn disk(letter: u8) -> Option<Disk> {
    let root = format!(r"{}:\", char::from(letter));
    let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
    // SAFETY: `wide` ends with a zero.
    let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
    if !matches!(kind, DRIVE_REMOVABLE | DRIVE_FIXED) {
        return None;
    }
    let (mut free, mut total) = (0, 0);
    // SAFETY: `wide` ends with a zero, and both numbers live until the call returns.
    let has_disk = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, null_mut()) };
    let (name, is_read_only) = name_and_state(&wide)?;
    let name = if name.is_empty() { root.clone() } else { format!("{name} ({}:)", char::from(letter)) };
    (has_disk != 0 && !is_read_only).then_some(Disk { name, path: PathBuf::from(root), free, total })
}

fn name_and_state(root: &[u16]) -> Option<(String, bool)> {
    let mut name = [0; MAX_NAME];
    let mut flags = 0;
    // SAFETY: `root` ends with a zero, and the length of `name` is passed along.
    let is_known = unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            name.as_mut_ptr(),
            name.len() as u32,
            null_mut(),
            null_mut(),
            &mut flags,
            null_mut(),
            0,
        )
    };
    let length = name.iter().position(|&unit| unit == 0).unwrap_or(name.len());
    let is_read_only = flags & FILE_READ_ONLY_VOLUME != 0;
    (is_known != 0).then(|| (String::from_utf16_lossy(&name[..length]), is_read_only))
}
