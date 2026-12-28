//! Moves entries to the trash of the system. Nothing is ever deleted for good here.

use std::io;
use std::path::{Path, PathBuf};

use crate::cleanup;
use crate::format;

#[cfg(target_os = "macos")]
#[path = "trash/macos.rs"]
mod system;
#[cfg(windows)]
#[path = "trash/windows.rs"]
mod system;
#[cfg(not(any(target_os = "macos", windows)))]
#[path = "trash/linux.rs"]
mod system;

pub const NAME: &str = if cfg!(windows) { "Recycle Bin" } else { "Trash" };

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub moved: usize,
    pub bytes: u64,
    /// One sentence for each entry that is still there.
    pub problems: Vec<String>,
}

/// Goes on after a problem, because the other entries do not depend on it.
/// Waits for the system, so this must not run on the thread of the window.
pub fn move_all(items: &[Item], home: Option<&Path>) -> Outcome {
    move_all_with(items, home, system::move_to_trash)
}

fn move_all_with(
    items: &[Item],
    home: Option<&Path>,
    move_to_trash: impl Fn(&Path) -> io::Result<()>,
) -> Outcome {
    let mut outcome = Outcome::default();
    for item in items {
        match check(&item.path, home).and_then(|()| move_to_trash(&item.path)) {
            Ok(()) => {
                outcome.moved += 1;
                outcome.bytes = outcome.bytes.saturating_add(item.bytes);
            }
            Err(error) => {
                let name = item.path.file_name().unwrap_or(item.path.as_os_str());
                outcome.problems.push(format!("{}: {error}", format::clean_name(name)));
            }
        }
    }
    outcome
}

/// The disk may have changed since the scan, so everything is checked again right before the move.
fn check(path: &Path, home: Option<&Path>) -> io::Result<()> {
    if let Some(protection) = cleanup::protection(path, home) {
        return Err(io::Error::other(protection.reason));
    }
    path.symlink_metadata().map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => io::Error::new(error.kind(), "it is not there any more"),
        _ => error,
    })?;
    // A folder on the way that became a link would lead to another place.
    #[cfg(unix)]
    if path.parent().is_some_and(|parent| parent.canonicalize().is_ok_and(|real| real != parent)) {
        return Err(io::Error::other("its folder is a link now, scan again"));
    }
    if system::is_running(path) {
        return Err(io::Error::other("a program in it is running, quit it first"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
