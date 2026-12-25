//! Finds files with the same contents. Reads files, but only those that share their size with others.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::{self, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::tree::{Node, NodeId, NodeKind, Tree};

/// Smaller files are left out: they are many and free little space.
pub const MIN_SIZE: u64 = 1024 * 1024;
/// Most files of equal size already differ in this part.
const START_LENGTH: u64 = 16 * 1024;
const BUFFER_SIZE: usize = 256 * 1024;

/// Files with the same contents.
#[derive(Debug, PartialEq, Eq)]
pub struct Group {
    pub files: Vec<NodeId>,
    /// Space that would be free if only the largest copy existed.
    pub extra_bytes: u64,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Duplicates {
    /// Most extra space first.
    pub groups: Vec<Group>,
    pub unreadable: usize,
}

/// Lets another thread watch and stop the search.
#[derive(Debug, Default)]
pub struct Control {
    cancelled: AtomicBool,
    bytes_read: AtomicU64,
}

impl Control {
    #[cfg(any(test, feature = "gui"))]
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    #[cfg(any(test, feature = "gui"))]
    pub fn bytes_read(&self) -> u64 {
        self.bytes_read.load(Ordering::Relaxed)
    }
}

/// Two hashes with 64 bits each, so that different files do not meet by chance.
type Fingerprint = (u64, u64);

struct Finder<'a> {
    tree: &'a Tree,
    control: &'a Control,
    unreadable: usize,
}

/// Compares sizes first, then the start of the files, and only then everything.
/// The result is incomplete if the search is cancelled.
pub fn find(tree: &Tree, control: &Control) -> Duplicates {
    let mut finder = Finder { tree, control, unreadable: 0 };
    let is_candidate = |node: &Node| node.kind == NodeKind::File && node.size >= MIN_SIZE;
    let candidates: Vec<NodeId> =
        tree.nodes().filter(|(_, node)| is_candidate(node)).map(|(id, _)| id).collect();

    let mut groups = Vec::new();
    for (length, same_length) in finder.split_by(candidates, regular_file_length) {
        for (_, same_start) in finder.split_by(same_length, |path| fingerprint(path, START_LENGTH, control)) {
            if length <= START_LENGTH {
                groups.push(group(tree, same_start));
                continue;
            }
            let same = finder.split_by(same_start, |path| fingerprint(path, length, control));
            groups.extend(same.into_iter().map(|(_, files)| group(tree, files)));
        }
    }
    groups.sort_by_key(|group| (Reverse(group.extra_bytes), group.files[0]));
    Duplicates { groups, unreadable: finder.unreadable }
}

impl Finder<'_> {
    /// Groups files by a value and drops those that are alone with theirs.
    fn split_by<K: Eq + Hash>(
        &mut self,
        files: Vec<NodeId>,
        value_of: impl Fn(&Path) -> io::Result<Option<K>>,
    ) -> Vec<(K, Vec<NodeId>)> {
        let mut groups: HashMap<K, Vec<NodeId>> = HashMap::new();
        for file in files {
            if self.control.is_cancelled() {
                return Vec::new();
            }
            match value_of(&self.tree.path(file)) {
                Ok(Some(value)) => groups.entry(value).or_default().push(file),
                Ok(None) => {}
                Err(_) => self.unreadable += 1,
            }
        }
        groups.into_iter().filter(|(_, files)| files.len() > 1).collect()
    }
}

fn group(tree: &Tree, mut files: Vec<NodeId>) -> Group {
    files.sort_unstable();
    let sizes = files.iter().map(|&file| tree.node(file).size);
    let largest = sizes.clone().max().unwrap_or(0);
    let extra_bytes = sizes.fold(0_u64, u64::saturating_add).saturating_sub(largest);
    Group { files, extra_bytes }
}

/// Nothing for symbolic links and for pipes and devices, which could block or never end.
fn regular_file_length(path: &Path) -> io::Result<Option<u64>> {
    let metadata = fs::symlink_metadata(path)?;
    Ok(metadata.is_file().then_some(metadata.len()))
}

fn fingerprint(path: &Path, length: u64, control: &Control) -> io::Result<Option<Fingerprint>> {
    // The file may have been replaced since its size was read.
    if regular_file_length(path)?.is_none() {
        return Ok(None);
    }
    let mut reader = File::open(path)?.take(length);
    let (mut first, mut second) = (DefaultHasher::new(), DefaultHasher::new());
    second.write_u8(1);
    let mut buffer = vec![0; BUFFER_SIZE];
    loop {
        let count = match reader.read(&mut buffer) {
            Ok(0) => return Ok(Some((first.finish(), second.finish()))),
            Ok(count) => count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if control.is_cancelled() {
            return Ok(None);
        }
        first.write(&buffer[..count]);
        second.write(&buffer[..count]);
        control.bytes_read.fetch_add(count as u64, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests;
