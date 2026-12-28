//! How large a disk is and whether it can be written to.

use std::path::Path;

use rustix::fs::{StatVfsMountFlags, statvfs};

pub struct Capacity {
    pub free: u64,
    pub total: u64,
    pub is_read_only: bool,
}

/// Nothing for a disk that was just removed.
pub fn of(path: &Path) -> Option<Capacity> {
    let answer = statvfs(path).ok()?;
    Some(Capacity {
        free: answer.f_bavail.saturating_mul(answer.f_frsize),
        total: answer.f_blocks.saturating_mul(answer.f_frsize),
        is_read_only: answer.f_flag.contains(StatVfsMountFlags::RDONLY),
    })
}
