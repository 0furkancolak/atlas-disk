//! Answers about a whole scan: which types, which files, and what could be cleaned up.

use std::cmp::Reverse;
use std::ffi::OsStr;

use crate::date;
use crate::filetype::FileType;
use crate::tree::{Node, NodeId, NodeKind, Tree};

/// Files that nobody changed for this many days are old.
pub const OLD_AFTER_DAYS: u32 = 365;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeTotal {
    pub file_type: FileType,
    pub files: usize,
    pub bytes: u64,
}

/// A folder that programs can create again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suggestion {
    pub folder: NodeId,
    pub reason: &'static str,
}

struct CleanupRule {
    folder: &'static str,
    /// A file beside the folder that proves what the folder is, for names that could mean anything.
    needs_beside: Option<&'static str>,
    reason: &'static str,
}

const CLEANUP_RULES: [CleanupRule; 12] = [
    rule("node_modules", None, "Installed packages, npm install brings them back"),
    rule("target", Some("Cargo.toml"), "Rust build output, cargo build creates it again"),
    rule("target", Some("pom.xml"), "Maven build output, mvn package creates it again"),
    rule("build", Some("build.gradle"), "Gradle build output, gradle build creates it again"),
    rule(".venv", None, "Python environment, can be created again"),
    rule("__pycache__", None, "Compiled Python, created again when needed"),
    rule(".next", None, "Next.js build output, next build creates it again"),
    rule(".gradle", None, "Gradle cache, downloaded again when needed"),
    rule("DerivedData", None, "Xcode build output, created again when needed"),
    rule(".cache", None, "Caches of programs, created again when needed"),
    rule("Caches", None, "Caches of programs, created again when needed"),
    rule(".Trash", None, "The trash, empty it in the file manager"),
];

const fn rule(folder: &'static str, needs_beside: Option<&'static str>, reason: &'static str) -> CleanupRule {
    CleanupRule { folder, needs_beside, reason }
}

/// How much each type takes up, largest first. Types without files are left out.
pub fn type_totals(tree: &Tree) -> Vec<TypeTotal> {
    let mut totals = FileType::ALL.map(|file_type| TypeTotal { file_type, files: 0, bytes: 0 });
    for (_, node) in files(tree) {
        let total = &mut totals[FileType::of(&node.name) as usize];
        total.files += 1;
        total.bytes = total.bytes.saturating_add(node.size);
    }
    let mut found: Vec<TypeTotal> = totals.into_iter().filter(|total| total.files > 0).collect();
    found.sort_by_key(|total| Reverse(total.bytes));
    found
}

/// The largest files, whatever folder they are in.
pub fn largest_files(tree: &Tree, count: usize) -> Vec<NodeId> {
    largest(files(tree), count)
}

/// The largest among the files that nobody changed for a long time.
pub fn largest_old_files(tree: &Tree, count: usize, now: i64) -> Vec<NodeId> {
    largest(files(tree).filter(|(_, node)| date::days_between(node.modified, now) >= OLD_AFTER_DAYS), count)
}

fn files(tree: &Tree) -> impl Iterator<Item = (NodeId, &Node)> {
    tree.nodes().filter(|(_, node)| node.kind == NodeKind::File)
}

fn largest<'a>(files: impl Iterator<Item = (NodeId, &'a Node)>, count: usize) -> Vec<NodeId> {
    let mut found: Vec<(u64, NodeId)> = files.map(|(id, node)| (node.size, id)).collect();
    found.sort_by_key(|&(size, _)| Reverse(size));
    found.truncate(count);
    found.into_iter().map(|(_, id)| id).collect()
}

/// Folders that can be created again, largest first. Nothing inside a listed folder is listed too.
/// The names only make this likely, so the user has to decide.
pub fn cleanup_suggestions(tree: &Tree) -> Vec<Suggestion> {
    let mut found = Vec::new();
    let mut is_inside = vec![false; tree.len()];
    // Parents come before their children.
    for (folder, node) in tree.nodes().filter(|(_, node)| node.kind == NodeKind::Folder) {
        let Some(parent) = node.parent else { continue };
        if is_inside[parent.index()] {
            is_inside[folder.index()] = true;
        } else if let Some(rule) = CLEANUP_RULES.iter().find(|rule| rule.fits(tree, parent, &node.name)) {
            is_inside[folder.index()] = true;
            found.push(Suggestion { folder, reason: rule.reason });
        }
    }
    found.sort_by_key(|suggestion| Reverse(tree.node(suggestion.folder).size));
    found
}

impl CleanupRule {
    fn fits(&self, tree: &Tree, parent: NodeId, name: &OsStr) -> bool {
        let is_beside = |wanted| tree.node(parent).children.iter().any(|&id| tree.node(id).name == wanted);
        name == self.folder && self.needs_beside.is_none_or(is_beside)
    }
}

#[cfg(test)]
mod tests;
