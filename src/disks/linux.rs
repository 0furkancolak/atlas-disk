//! Reads the list of the kernel.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use super::{Disk, capacity};

const MOUNTS: &str = "/proc/self/mounts";
/// Where desktops and people put other disks.
const DISK_FOLDERS: [&str; 3] = ["/media", "/run/media", "/mnt"];
/// Parts of the system that are often on a partition of their own.
const SYSTEM_PARTS: [&str; 6] = ["/boot", "/efi", "/nix", "/snap", "/usr", "/var"];

pub fn list() -> Vec<Disk> {
    let mounts = std::fs::read(MOUNTS).unwrap_or_default();
    mount_points(&mounts).into_iter().filter_map(disk).collect()
}

fn disk(path: PathBuf) -> Option<Disk> {
    let capacity = capacity::of(&path)?;
    let name = path.file_name().map_or("System".into(), |name| name.to_string_lossy().into_owned());
    (!capacity.is_read_only).then_some(Disk { name, path, free: capacity.free, total: capacity.total })
}

/// The first two fields of each line are the device and the folder where it is mounted.
pub(super) fn mount_points(mounts: &[u8]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for line in mounts.split(|&byte| byte == b'\n') {
        let mut fields = line.split(|&byte| byte == b' ');
        let (Some(device), Some(folder)) = (fields.next(), fields.next()) else { continue };
        let is_disk = device.starts_with(b"/dev/") && !device.starts_with(b"/dev/loop");
        let folder = PathBuf::from(OsString::from_vec(unescape(folder)));
        if is_disk && is_for_people(&folder) && !found.contains(&folder) {
            found.push(folder);
        }
    }
    found
}

fn is_for_people(folder: &Path) -> bool {
    let is_at_the_top = folder.parent().is_none_or(|parent| parent == Path::new("/"));
    let is_system = SYSTEM_PARTS.iter().any(|part| folder.starts_with(part));
    DISK_FOLDERS.iter().any(|disks| folder.starts_with(disks)) || (is_at_the_top && !is_system)
}

/// The kernel writes a space as `\040`.
fn unescape(field: &[u8]) -> Vec<u8> {
    let mut text = Vec::with_capacity(field.len());
    let mut rest = field;
    while let Some((&first, after)) = rest.split_first() {
        let code = after.get(..3).and_then(|digits| std::str::from_utf8(digits).ok());
        let code = code.and_then(|digits| u8::from_str_radix(digits, 8).ok());
        let (byte, left) = match code.filter(|_| first == b'\\') {
            Some(code) => (code, &after[3..]),
            None => (first, after),
        };
        text.push(byte);
        rest = left;
    }
    text
}
