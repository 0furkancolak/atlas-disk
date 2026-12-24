//! Command line arguments.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use crate::scan::Filesystems;

pub const DEFAULT_FOLDER_COUNT: usize = 20;
const MAX_FOLDER_COUNT: usize = 100_000;

pub const HELP: &str = "\
atlas-disk: shows what takes up disk space. It only reads, it never deletes.

Usage: atlas-disk [OPTIONS] [PATH]

Arguments:
  [PATH]                 Folder to scan (default: current folder)

Options:
  -p, --plain            Print the largest folders instead of the treemap
                         (automatic when the output is not a terminal)
  -n, --count <N>        Number of folders printed in plain mode (default: 20)
      --all-filesystems  Also scan other file systems mounted below PATH
  -h, --help             Show this help
  -V, --version          Show the version

Treemap keys:
  up/down or k/j         Select an entry
  PgUp/PgDn, Home/End    Move faster
  Enter, right or l      Open the selected folder
  Backspace, left or h   Go back to the parent folder
  q, Esc or Ctrl-C       Quit
";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Scan(ScanRequest),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ScanRequest {
    pub root: PathBuf,
    pub output: OutputMode,
    pub folder_count: usize,
    pub filesystems: Filesystems,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    /// The treemap when the output is a terminal, plain text otherwise.
    Automatic,
    Plain,
}

pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut arguments = arguments.into_iter();
    let mut root = None;
    let mut output = OutputMode::Automatic;
    let mut folder_count = DEFAULT_FOLDER_COUNT;
    let mut filesystems = Filesystems::RootOnly;

    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("-h" | "--help") => return Ok(Command::Help),
            Some("-V" | "--version") => return Ok(Command::Version),
            Some("-p" | "--plain") => output = OutputMode::Plain,
            Some("-n" | "--count") => folder_count = parse_count(arguments.next())?,
            Some("--all-filesystems") => filesystems = Filesystems::All,
            Some("--") => {
                for path in arguments.by_ref() {
                    set_root(&mut root, path)?;
                }
            }
            _ if looks_like_option(&argument) => {
                return Err(format!("unknown option '{}'", argument.to_string_lossy()));
            }
            _ => set_root(&mut root, argument)?,
        }
    }

    let root = root.unwrap_or_else(|| PathBuf::from("."));
    Ok(Command::Scan(ScanRequest { root, output, folder_count, filesystems }))
}

fn looks_like_option(argument: &OsStr) -> bool {
    argument.len() > 1 && argument.as_encoded_bytes().starts_with(b"-")
}

fn set_root(root: &mut Option<PathBuf>, path: OsString) -> Result<(), String> {
    if path.is_empty() {
        return Err("the path is empty".to_string());
    }
    if root.is_some() {
        return Err("only one path can be scanned".to_string());
    }
    *root = Some(PathBuf::from(path));
    Ok(())
}

fn parse_count(value: Option<OsString>) -> Result<usize, String> {
    let value = value.ok_or("--count needs a number")?;
    value
        .to_str()
        .and_then(|text| text.parse().ok())
        .filter(|count| (1..=MAX_FOLDER_COUNT).contains(count))
        .ok_or_else(|| format!("--count must be a number from 1 to {MAX_FOLDER_COUNT}"))
}

#[cfg(test)]
mod tests;
