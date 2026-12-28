//! The disks that are connected now, inside and outside the computer.

use std::path::PathBuf;

#[cfg(unix)]
#[path = "disks/capacity.rs"]
mod capacity;
#[cfg(target_os = "macos")]
#[path = "disks/macos.rs"]
mod system;
#[cfg(windows)]
#[path = "disks/windows.rs"]
mod system;
#[cfg(not(any(target_os = "macos", windows)))]
#[path = "disks/linux.rs"]
mod system;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disk {
    pub name: String,
    pub path: PathBuf,
    /// What the user can still fill, in bytes.
    pub free: u64,
    pub total: u64,
}

/// Disks that nothing can be deleted from are left out, such as an open disk image.
/// A network disk may answer late, so this must not run on the thread of the window.
pub fn list() -> Vec<Disk> {
    system::list()
}

#[cfg(test)]
mod tests;
