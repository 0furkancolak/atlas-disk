//! The same function that Finder uses, so an entry can be put back from the Trash.

use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, Stdio};

use objc2_foundation::{NSFileManager, NSURL};

pub fn move_to_trash(path: &Path) -> io::Result<()> {
    let url = NSURL::from_file_path(path).ok_or_else(|| io::Error::other("the system refuses this path"))?;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, None)
        .map_err(|error| io::Error::other(error.localizedDescription().to_string()))
}

/// Whether the program of a running process is inside `path`.
pub fn is_running(path: &Path) -> bool {
    let listed = Command::new("/bin/ps").args(["-axo", "comm="]).stdin(Stdio::null()).output();
    let Ok(listed) = listed else { return false };
    let folder = [path.as_os_str().as_bytes(), b"/"].concat();
    listed.stdout.split(|&byte| byte == b'\n').any(|program| program.starts_with(&folder))
}
