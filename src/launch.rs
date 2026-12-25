//! Tells a start by double click on the macOS app from a start on the command line.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// What the program does when it is started from `atlas-disk.app`. Without it, the current folder
/// would be scanned, and for an app that is the whole disk.
const APP_ARGUMENT: &str = "--choose-folder";

/// The arguments as given, or the ones of the app if there are none.
pub fn arguments(program: Option<&Path>, given: impl Iterator<Item = OsString>) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = given.collect();
    if arguments.is_empty() && program.is_some_and(is_in_app) {
        arguments.push(APP_ARGUMENT.into());
    }
    arguments
}

/// Apps have their program in `Name.app/Contents/MacOS/`.
fn is_in_app(program: &Path) -> bool {
    let mut folders = program.ancestors().skip(1);
    let mut next_is = |name: &str| folders.next().and_then(Path::file_name) == Some(OsStr::new(name));
    next_is("MacOS")
        && next_is("Contents")
        && folders.next().and_then(Path::extension) == Some(OsStr::new("app"))
}

#[cfg(test)]
mod tests;
