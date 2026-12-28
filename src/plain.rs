//! Plain text output: one topic of the scan, and what the scan had to leave out.

mod topics;

use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::time::Duration;

use crate::duplicates::Duplicates;
use crate::format;
use crate::scan::{Progress, Scan, ScanReport};
use crate::snapshot::Snapshot;
use crate::source::Source;
use crate::tree::ROOT;

const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);
/// Unreadable folders beyond this number are only counted.
const MAX_LISTED_UNREADABLE: usize = 10;
/// Moves to the start of the line and erases it.
const CLEAR_LINE: &str = "\r\x1b[2K";

/// What to print.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Topic {
    #[default]
    Folders,
    Files,
    OldFiles,
    Types,
    Cleanup,
    Duplicates,
}

pub fn run(report: &ScanReport, topic: Topic, count: usize) -> io::Result<()> {
    write(report, topic, count, &mut io::stdout().lock())?;
    write_omissions(report, &mut io::stderr())
}

fn write(report: &ScanReport, topic: Topic, count: usize, output: &mut impl Write) -> io::Result<()> {
    match topic {
        Topic::Folders => write_largest_folders(report, count, output),
        _ => topics::write(report, topic, count, output),
    }
}

/// The same with everything in one text.
pub fn text(report: &ScanReport, topic: Topic, count: usize) -> io::Result<String> {
    let mut output = Vec::new();
    write(report, topic, count, &mut output)?;
    finish_text(report, output)
}

pub fn duplicates_text(report: &ScanReport, found: &Duplicates, count: usize) -> io::Result<String> {
    let mut output = Vec::new();
    topics::write_duplicates(&report.tree, found, count, &mut output)?;
    finish_text(report, output)
}

fn finish_text(report: &ScanReport, mut output: Vec<u8>) -> io::Result<String> {
    writeln!(output)?;
    write_omissions(report, &mut output)?;
    Ok(String::from_utf8_lossy(&output).into_owned())
}

/// Prints what changed since an earlier scan of the same folder.
pub fn run_comparison(earlier: &Snapshot, report: &ScanReport, count: usize) -> io::Result<()> {
    topics::write_changes(earlier, report, count, &mut io::stdout().lock())?;
    write_omissions(report, &mut io::stderr())
}

/// Shows the progress of a scan on stderr if that is a terminal.
pub fn wait_for_report(source: Source) -> io::Result<ScanReport> {
    let scan = match source {
        Source::Running(scan) => scan,
        Source::Saved(saved) => return Ok(saved.report),
    };
    let mut stderr = io::stderr();
    if stderr.is_terminal() {
        show_progress(&scan, &mut stderr)?;
    }
    Ok(scan.finish())
}

fn show_progress(scan: &Scan, output: &mut impl Write) -> io::Result<()> {
    while !scan.wait(PROGRESS_INTERVAL) {
        write!(output, "{CLEAR_LINE}Scanning: {}", progress_text(&scan.progress()))?;
        output.flush()?;
    }
    write!(output, "{CLEAR_LINE}")
}

fn progress_text(progress: &Progress) -> String {
    let files = format::count(progress.files, "file");
    let folders = format::count(progress.folders, "folder");
    format!("{files}, {folders}, {}, {} unreadable", format::size(progress.bytes), progress.unreadable)
}

fn write_largest_folders(report: &ScanReport, count: usize, output: &mut impl Write) -> io::Result<()> {
    let tree = &report.tree;
    let root = tree.node(ROOT);
    let root_path = tree.path(ROOT);
    writeln!(output, "{}", shown_path(&root_path))?;
    let files = format::count(report.files, "file");
    let folders = format::count(report.folders, "folder");
    writeln!(output, "{} in {files} and {folders}\n", format::size(root.size))?;

    for folder in tree.largest_folders(count) {
        let size = tree.node(folder).size;
        let path = tree.path(folder);
        let shown = path.strip_prefix(&root_path).unwrap_or(&path);
        let (size, share) = (format::size(size), format::percent(size, root.size));
        writeln!(output, "{size:>11} {share:>6}  {}", shown_path(shown))?;
    }
    output.flush()
}

/// Says what is missing from the totals. Writes nothing when the scan was complete.
pub fn write_omissions(report: &ScanReport, output: &mut impl Write) -> io::Result<()> {
    if report.skipped_mounts > 0 {
        let mounts = format::count(report.skipped_mounts, "mount point");
        writeln!(output, "Skipped {mounts} on other file systems (see --all-filesystems).")?;
    }
    if report.unreadable.is_empty() {
        return Ok(());
    }
    writeln!(output, "Could not fully read {}:", format::count(report.unreadable.len(), "folder"))?;
    for folder in report.unreadable.iter().take(MAX_LISTED_UNREADABLE) {
        writeln!(output, "  {}: {}", shown_path(&folder.path), folder.error)?;
    }
    let hidden = report.unreadable.len().saturating_sub(MAX_LISTED_UNREADABLE);
    if hidden > 0 {
        writeln!(output, "  and {hidden} more")?;
    }
    Ok(())
}

fn shown_path(path: &Path) -> String {
    format::clean_name(path.as_os_str())
}

#[cfg(test)]
mod tests;
