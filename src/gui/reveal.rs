//! Shows a file in the file manager of the system.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(target_os = "macos")]
pub const LABEL: &str = "Show in Finder";
#[cfg(not(target_os = "macos"))]
pub const LABEL: &str = "Open in file manager";

/// Waits for the command, so this must not run on the thread of the window.
pub fn reveal(path: &Path) -> io::Result<()> {
    let status =
        command_for(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("the file manager failed: {status}")))
    }
}

/// Finder opens the parent folder and selects the entry.
#[cfg(target_os = "macos")]
fn command_for(path: &Path) -> Command {
    let mut command = Command::new("open");
    command.arg("-R").arg(path);
    command
}

/// There is no common way to select a file on Linux, so its folder is opened.
#[cfg(not(target_os = "macos"))]
fn command_for(path: &Path) -> Command {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let mut command = Command::new("xdg-open");
    command.arg(folder);
    command
}

#[cfg(test)]
mod tests;
