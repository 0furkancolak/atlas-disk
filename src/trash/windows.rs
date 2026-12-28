//! Asks the shell, which also shows a warning when something does not fit into the Recycle Bin.

use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::UI::Shell::{
    FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING,
    SHFILEOPSTRUCTW, SHFileOperationW,
};

/// The number of `GetDriveTypeW` for disks that stay connected. Only these have a Recycle Bin.
const DRIVE_FIXED: u32 = 3;

pub fn move_to_trash(path: &Path) -> io::Result<()> {
    if !has_recycle_bin(path) {
        return Err(io::Error::other("this disk has no Recycle Bin, so it would be gone for good"));
    }
    // The list of paths ends with a second zero.
    let from: Vec<u16> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let flags = FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_WANTNUKEWARNING | FOF_NOERRORUI | FOF_SILENT;
    let mut operation = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        fFlags: flags as u16,
        ..Default::default()
    };
    // SAFETY: `operation` is complete, and `from` lives until the call returns.
    let code = unsafe { SHFileOperationW(&mut operation) };
    if code != 0 {
        return Err(io::Error::other(format!("Windows could not move it (code {code}), it may be in use")));
    }
    if operation.fAnyOperationsAborted != 0 {
        return Err(io::Error::other("cancelled"));
    }
    Ok(())
}

fn has_recycle_bin(path: &Path) -> bool {
    let Some(disk) = path.ancestors().last() else { return false };
    let disk: Vec<u16> = disk.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: `disk` ends with a zero.
    unsafe { GetDriveTypeW(disk.as_ptr()) == DRIVE_FIXED }
}

/// Windows itself refuses to move programs that are running.
pub fn is_running(_path: &Path) -> bool {
    false
}
