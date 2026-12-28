//! The topics other than the largest folders.

use std::io::{self, Write};

use super::{Topic, shown_path};
use crate::cleanup::{self, Safety, Suggestion};
use crate::compare::{self, Change};
use crate::date;
use crate::duplicates::{self, Control, Duplicates};
use crate::format;
use crate::insight;
use crate::scan::ScanReport;
use crate::snapshot::Snapshot;
use crate::tree::{NodeId, ROOT, Tree};

pub fn write(report: &ScanReport, topic: Topic, count: usize, output: &mut impl Write) -> io::Result<()> {
    let tree = &report.tree;
    match topic {
        Topic::Folders => write_nodes(tree, &tree.largest_folders(count), output)?,
        Topic::Files => write_nodes(tree, &insight::largest_files(tree, count), output)?,
        Topic::OldFiles => write_nodes(tree, &insight::largest_old_files(tree, count, date::now()), output)?,
        Topic::Types => write_types(tree, output)?,
        Topic::Cleanup => {
            write_cleanup(tree, &cleanup::find(tree, cleanup::home().as_deref()), count, output)?
        }
        Topic::Duplicates => {
            write_duplicates(tree, &duplicates::find(tree, &Control::default()), count, output)?;
        }
    }
    output.flush()
}

fn write_nodes(tree: &Tree, nodes: &[NodeId], output: &mut impl Write) -> io::Result<()> {
    for &id in nodes {
        let node = tree.node(id);
        let day = date::day(node.modified);
        writeln!(output, "{:>11}  {day}  {}", format::size(node.size), shown_path(&tree.path(id)))?;
    }
    Ok(())
}

fn write_types(tree: &Tree, output: &mut impl Write) -> io::Result<()> {
    let whole = tree.node(ROOT).size;
    for total in insight::type_totals(tree) {
        let (size, share) = (format::size(total.bytes), format::percent(total.bytes, whole));
        let files = format::count(total.files, "file");
        writeln!(output, "{size:>11} {share:>6}  {:<8}  {files}", total.file_type.label())?;
    }
    Ok(())
}

/// The largest entries of each group, `count` of them.
fn write_cleanup(tree: &Tree, found: &[Suggestion], count: usize, output: &mut impl Write) -> io::Result<()> {
    writeln!(output, "Nothing was deleted. This list is a hint, by name and place.")?;
    for safety in [Safety::Safe, Safety::LookFirst, Safety::Keep] {
        let (entries, bytes) = cleanup::total(tree, found, safety);
        writeln!(output, "\n{}: {} in {}", safety.title(), format::size(bytes), format::entries(entries))?;
        for suggestion in found.iter().filter(|suggestion| suggestion.safety == safety).take(count) {
            let size = format::size(tree.node(suggestion.entry).size);
            writeln!(output, "{size:>11}  {}", shown_path(&tree.path(suggestion.entry)))?;
            writeln!(output, "{:>11}  {}", "", suggestion.reason)?;
        }
    }
    Ok(())
}

pub fn write_duplicates(
    tree: &Tree,
    found: &Duplicates,
    count: usize,
    output: &mut impl Write,
) -> io::Result<()> {
    let extra = found.groups.iter().fold(0_u64, |sum, group| sum.saturating_add(group.extra_bytes));
    let groups = format::count(found.groups.len(), "group");
    let smallest = format::size(duplicates::MIN_SIZE);
    writeln!(output, "{} in extra copies, {groups} (files from {smallest}).", format::size(extra))?;
    if found.unreadable > 0 {
        writeln!(output, "{} could not be read.", format::count(found.unreadable, "file"))?;
    }
    for group in found.groups.iter().take(count) {
        writeln!(output, "\n{:>11}  extra", format::size(group.extra_bytes))?;
        for &file in &group.files {
            writeln!(output, "{:>11}  {}", "", shown_path(&tree.path(file)))?;
        }
    }
    Ok(())
}

pub fn write_changes(
    earlier: &Snapshot,
    report: &ScanReport,
    count: usize,
    output: &mut impl Write,
) -> io::Result<()> {
    let (old, new) = (&earlier.report.tree, &report.tree);
    if old.path(ROOT) != new.path(ROOT) {
        let message = format!("the saved scan is of {}", shown_path(&old.path(ROOT)));
        return Err(io::Error::other(message));
    }
    let changes = compare::changes(old, new);
    let difference = i128::from(new.node(ROOT).size) - i128::from(old.node(ROOT).size);
    let day = date::day(earlier.saved_at);
    writeln!(output, "{} since {day}, {}\n", format::difference(difference), summary(&changes))?;
    for change in most_important(&changes, count) {
        writeln!(output, "{:>12}  {}", format::difference(change.grown_by()), shown_path(&change.path))?;
    }
    output.flush()
}

fn summary(changes: &[Change]) -> String {
    let grown = changes.iter().filter(|change| change.grown_by() > 0).count();
    format!("{grown} grew or are new, {} shrank or are gone", changes.len() - grown)
}

/// Growth from the start of the list and losses from its end, whichever are larger.
fn most_important(changes: &[Change], count: usize) -> Vec<&Change> {
    let mut chosen: Vec<&Change> = changes.iter().collect();
    chosen.sort_by_key(|change| std::cmp::Reverse(change.grown_by().unsigned_abs()));
    chosen.truncate(count);
    chosen.sort_by_key(|change| std::cmp::Reverse(change.grown_by()));
    chosen
}

#[cfg(test)]
mod tests;
