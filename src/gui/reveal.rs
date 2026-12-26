//! Shows a file in the file manager of the system.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

#[cfg(target_os = "macos")]
pub const LABEL: &str = "Show in Finder";
#[cfg(windows)]
pub const LABEL: &str = "Show in Explorer";
#[cfg(target_os = "linux")]
pub const LABEL: &str = "Show in folder";

/// Waits for the command, so this must not run on the thread of the window.
pub fn reveal(path: &Path) -> io::Result<()> {
    // Explorer would open another folder instead of reporting an error.
    #[cfg(windows)]
    path.symlink_metadata()?;
    let status =
        command_for(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()?;
    // Explorer ends with an error status even after it showed the entry.
    if status.success() || cfg!(windows) {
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

/// Explorer opens the parent folder and selects the entry.
#[cfg(windows)]
fn command_for(path: &Path) -> Command {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Explorer has its own rules for quotes, and a file name cannot contain any.
    let mut argument = std::ffi::OsString::from("/select,\"");
    argument.push(path);
    argument.push("\"");
    let mut command = Command::new("explorer.exe");
    command.raw_arg(argument).creation_flags(CREATE_NO_WINDOW);
    command
}

/// There is no common way to select a file on Linux, so its folder is opened.
#[cfg(target_os = "linux")]
fn command_for(path: &Path) -> Command {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let mut command = Command::new("xdg-open");
    command.arg(folder);
    command
}

#[cfg(test)]
mod tests;
