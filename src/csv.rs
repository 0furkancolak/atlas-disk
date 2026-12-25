//! Writes every scanned entry as a table for spreadsheets.

use std::io::{self, Write};
use std::path::Path;

use crate::date;
use crate::filetype::FileType;
use crate::format;
use crate::scan::ScanReport;
use crate::tree::{Node, NodeKind};

/// Control characters and bytes that are not UTF-8 are replaced in the paths.
pub fn write_report(report: &ScanReport, output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "path,kind,type,bytes,modified")?;
    for (id, node) in report.tree.nodes() {
        let (kind, file_type) = describe(node);
        let path = quoted(&report.tree.path(id));
        writeln!(output, "{path},{kind},{file_type},{},{}", node.size, date::day(node.modified))?;
    }
    output.flush()
}

fn describe(node: &Node) -> (&'static str, &'static str) {
    let file_type = FileType::of(&node.name).label();
    match node.kind {
        NodeKind::Folder => ("folder", ""),
        NodeKind::File => ("file", file_type),
        NodeKind::ExtraHardLink => ("hard link", file_type),
    }
}

fn quoted(path: &Path) -> String {
    format!("\"{}\"", format::clean_name(path.as_os_str()).replace('"', "\"\""))
}

#[cfg(test)]
mod tests;
