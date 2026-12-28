//! `gio` belongs to GLib and is there on every common desktop.

use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::{Command, Stdio};

pub fn move_to_trash(path: &Path) -> io::Result<()> {
    let output = Command::new("gio").arg("trash").arg("--").arg(path).stdin(Stdio::null()).output();
    let output = output.map_err(|error| match error.kind() {
        ErrorKind::NotFound => io::Error::new(error.kind(), "the command 'gio' is needed for the Trash"),
        _ => error,
    })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()))
    }
}

/// A running program keeps its files here even after they were moved.
pub fn is_running(_path: &Path) -> bool {
    false
}
