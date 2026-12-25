//! Machine readable output of a scan.

use std::io::{self, Write};
use std::path::Path;

use crate::scan::ScanReport;
use crate::tree::ROOT;

/// Writes one JSON object. Bytes of names that are not UTF-8 are replaced.
pub fn write_report(report: &ScanReport, folder_count: usize, output: &mut impl Write) -> io::Result<()> {
    let tree = &report.tree;
    writeln!(output, "{{")?;
    writeln!(output, "  \"root\": {},", quoted(&tree.path(ROOT).to_string_lossy()))?;
    writeln!(output, "  \"bytes\": {},", tree.node(ROOT).size)?;
    writeln!(output, "  \"files\": {},", report.files)?;
    writeln!(output, "  \"folders\": {},", report.folders)?;
    writeln!(output, "  \"skipped_mounts\": {},", report.skipped_mounts)?;

    let largest = tree.largest_folders(folder_count).into_iter().map(|folder| {
        let path = quoted_path(&tree.path(folder));
        format!("{{\"path\": {path}, \"bytes\": {}}}", tree.node(folder).size)
    });
    write_list("largest_folders", largest, output)?;
    writeln!(output, ",")?;

    let unreadable = report.unreadable.iter().map(|folder| {
        let error = quoted(&folder.error.to_string());
        format!("{{\"path\": {}, \"error\": {error}}}", quoted_path(&folder.path))
    });
    write_list("unreadable", unreadable, output)?;
    writeln!(output, "\n}}")?;
    output.flush()
}

fn write_list(name: &str, items: impl Iterator<Item = String>, output: &mut impl Write) -> io::Result<()> {
    write!(output, "  \"{name}\": [")?;
    let mut separator = "\n";
    for item in items {
        write!(output, "{separator}    {item}")?;
        separator = ",\n";
    }
    write!(output, "]")
}

fn quoted_path(path: &Path) -> String {
    quoted(&path.to_string_lossy())
}

fn quoted(text: &str) -> String {
    let mut result = String::from('"');
    for character in text.chars() {
        match character {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            // Escapes more than JSON asks for, so that no name can disturb a terminal.
            _ if character.is_control() => result.push_str(&format!("\\u{:04x}", u32::from(character))),
            _ => result.push(character),
        }
    }
    result.push('"');
    result
}

#[cfg(test)]
mod tests;
