//! Asks for the disks that Finder shows.

use std::path::{Path, PathBuf};

use objc2_foundation::{NSFileManager, NSVolumeEnumerationOptions};

use super::{Disk, capacity};

const STARTUP_DISK: &str = "/";
/// Programs mount their own folders elsewhere.
const OTHER_DISKS: &str = "/Volumes";

pub fn list() -> Vec<Disk> {
    let manager = NSFileManager::defaultManager();
    let options = NSVolumeEnumerationOptions::SkipHiddenVolumes;
    let Some(urls) = manager.mountedVolumeURLsIncludingResourceValuesForKeys_options(None, options) else {
        return Vec::new();
    };
    let disks = urls.iter().filter_map(|url| {
        let path = url.path()?;
        disk(manager.displayNameAtPath(&path).to_string(), PathBuf::from(path.to_string()))
    });
    disks.collect()
}

fn disk(name: String, path: PathBuf) -> Option<Disk> {
    let is_startup_disk = path == Path::new(STARTUP_DISK);
    if !is_startup_disk && path.parent() != Some(Path::new(OTHER_DISKS)) {
        return None;
    }
    let capacity = capacity::of(&path)?;
    // The system part of the startup disk is sealed, the rest of it is not.
    (is_startup_disk || !capacity.is_read_only).then_some(Disk {
        name,
        path,
        free: capacity.free,
        total: capacity.total,
    })
}
