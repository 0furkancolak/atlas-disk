//! Creates the files that the user asks for.

use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::Path;

/// Never replaces a file that exists already.
pub fn create(path: &Path) -> io::Result<File> {
    File::create_new(path).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => {
            io::Error::new(error.kind(), "this file already exists, choose another name")
        }
        _ => error,
    })
}

#[cfg(test)]
mod tests;
