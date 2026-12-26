//! Saves a scan to a file and opens it again.
//!
//! The file starts with `MAGIC`. Numbers are eight bytes, little endian; texts are preceded by
//! their length. Entries follow each other with parents first, so a parent is always known.

mod text;

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};

use crate::new_file;
use crate::scan::{Filesystems, ScanReport, Target, UnreadableFolder};
use crate::tree::{NodeId, NodeKind, ROOT, Tree};

const MAGIC: &[u8; 16] = b"atlas-disk scan1";
const MAX_FILE_SIZE: u64 = 4 << 30;
/// Longer than any path that a system accepts.
const MAX_TEXT_LENGTH: u64 = 64 * 1024;

#[derive(Debug)]
pub struct Snapshot {
    pub target: Target,
    /// When the scan was saved, in seconds since 1970.
    pub saved_at: i64,
    pub report: ScanReport,
}

/// Never replaces a file that exists already.
pub fn save(path: &Path, target: &Target, report: &ScanReport, saved_at: i64) -> io::Result<()> {
    // Prepared in memory, so that a failure is unlikely to leave half a file.
    let contents = encode(target, report, saved_at);
    let mut file = new_file::create(path)?;
    file.write_all(&contents)?;
    file.sync_all()
}

pub fn open(path: &Path) -> io::Result<Snapshot> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > MAX_FILE_SIZE {
        return Err(invalid("not a saved scan"));
    }
    let mut contents = Vec::new();
    File::open(path)?.take(MAX_FILE_SIZE).read_to_end(&mut contents)?;
    decode(&contents)
}

fn encode(target: &Target, report: &ScanReport, saved_at: i64) -> Vec<u8> {
    let mut output = MAGIC.to_vec();
    write_signed(&mut output, saved_at);
    write_number(&mut output, filesystems_code(target.filesystems));
    write_number(&mut output, report.skipped_mounts as u64);

    write_number(&mut output, report.unreadable.len() as u64);
    for folder in &report.unreadable {
        write_text(&mut output, folder.path.as_os_str());
        write_text(&mut output, OsStr::new(&folder.error.to_string()));
    }

    write_number(&mut output, report.tree.len() as u64);
    for (id, node) in report.tree.nodes() {
        write_number(&mut output, node.parent.map_or(0, NodeId::index) as u64);
        write_number(&mut output, kind_code(node.kind));
        write_number(&mut output, report.tree.own_size(id));
        write_signed(&mut output, node.modified);
        write_text(&mut output, &node.name);
    }
    output
}

fn decode(contents: &[u8]) -> io::Result<Snapshot> {
    let mut input = contents.strip_prefix(MAGIC).ok_or_else(|| invalid("not a saved scan"))?;
    let saved_at = read_signed(&mut input)?;
    let filesystems = filesystems_from_code(read_number(&mut input)?)?;
    let mut report = ScanReport { skipped_mounts: read_count(&mut input)?, ..ScanReport::default() };

    for _ in 0..read_count(&mut input)? {
        let path = PathBuf::from(read_text(&mut input)?);
        let error = io::Error::other(read_text(&mut input)?.to_string_lossy().into_owned());
        report.unreadable.push(UnreadableFolder { path, error });
    }

    let count = read_count(&mut input)?;
    report.tree = read_root(&mut input)?;
    report.folders = 1;
    for _ in 1..count {
        read_entry(&mut input, &mut report)?;
    }
    if !input.is_empty() {
        return Err(invalid("there is something after the end of the scan"));
    }
    report.tree.add_up_sizes();
    let root = PathBuf::from(&report.tree.node(ROOT).name);
    Ok(Snapshot { target: Target { root, filesystems }, saved_at, report })
}

struct Entry {
    parent: usize,
    kind: NodeKind,
    size: u64,
    modified: i64,
    name: OsString,
}

impl Entry {
    fn read(input: &mut &[u8]) -> io::Result<Self> {
        Ok(Self {
            parent: read_count(input)?,
            kind: kind_from_code(read_number(input)?)?,
            size: read_number(input)?,
            modified: read_signed(input)?,
            name: read_text(input)?,
        })
    }
}

fn read_root(input: &mut &[u8]) -> io::Result<Tree> {
    let root = Entry::read(input)?;
    if root.kind != NodeKind::Folder || !Path::new(&root.name).is_absolute() {
        return Err(invalid("the scanned folder is damaged or belongs to another system"));
    }
    let mut tree = Tree::new(root.name, root.size);
    tree.set_modified(ROOT, root.modified);
    Ok(tree)
}

fn read_entry(input: &mut &[u8], report: &mut ScanReport) -> io::Result<()> {
    let entry = Entry::read(input)?;
    let tree = &mut report.tree;
    let parent = tree.id_at(entry.parent).filter(|&id| tree.node(id).kind == NodeKind::Folder);
    let parent = parent.ok_or_else(|| invalid("an entry has no folder"))?;
    if !is_file_name(&entry.name) {
        return Err(invalid("an entry has no valid name"));
    }
    let id = tree.add(parent, entry.name, entry.kind, entry.size);
    tree.set_modified(id, entry.modified);
    match entry.kind {
        NodeKind::Folder => report.folders += 1,
        NodeKind::File | NodeKind::ExtraHardLink => report.files += 1,
    }
    Ok(())
}

/// Anything else could make a path lead outside the scanned folder.
fn is_file_name(name: &OsStr) -> bool {
    let mut components = Path::new(name).components();
    let only = (components.next(), components.next());
    matches!(only, (Some(Component::Normal(component)), None) if component == name)
}

fn kind_code(kind: NodeKind) -> u64 {
    match kind {
        NodeKind::Folder => 0,
        NodeKind::File => 1,
        NodeKind::ExtraHardLink => 2,
    }
}

fn kind_from_code(code: u64) -> io::Result<NodeKind> {
    let kinds = [NodeKind::Folder, NodeKind::File, NodeKind::ExtraHardLink];
    kinds.into_iter().find(|&kind| kind_code(kind) == code).ok_or_else(|| invalid("unknown kind of entry"))
}

fn filesystems_code(filesystems: Filesystems) -> u64 {
    match filesystems {
        Filesystems::RootOnly => 0,
        Filesystems::All => 1,
    }
}

fn filesystems_from_code(code: u64) -> io::Result<Filesystems> {
    let all = [Filesystems::RootOnly, Filesystems::All];
    all.into_iter().find(|&choice| filesystems_code(choice) == code).ok_or_else(|| invalid("unknown option"))
}

fn write_number(output: &mut Vec<u8>, number: u64) {
    output.extend(number.to_le_bytes());
}

fn write_signed(output: &mut Vec<u8>, number: i64) {
    output.extend(number.to_le_bytes());
}

fn write_text(output: &mut Vec<u8>, text: &OsStr) {
    let bytes = text::to_bytes(text);
    write_number(output, bytes.len() as u64);
    output.extend(bytes);
}

fn read_bytes<const LENGTH: usize>(input: &mut &[u8]) -> io::Result<[u8; LENGTH]> {
    let (bytes, rest) = input.split_first_chunk().ok_or_else(|| invalid("the file is incomplete"))?;
    *input = rest;
    Ok(*bytes)
}

fn read_number(input: &mut &[u8]) -> io::Result<u64> {
    read_bytes(input).map(u64::from_le_bytes)
}

fn read_signed(input: &mut &[u8]) -> io::Result<i64> {
    read_bytes(input).map(i64::from_le_bytes)
}

fn read_count(input: &mut &[u8]) -> io::Result<usize> {
    usize::try_from(read_number(input)?).map_err(|_| invalid("a number is too large"))
}

fn read_text(input: &mut &[u8]) -> io::Result<OsString> {
    let length = read_number(input)?;
    let available = input.len() as u64;
    if length > MAX_TEXT_LENGTH || length > available {
        return Err(invalid("a text is too long"));
    }
    let (text, rest) = input.split_at(length as usize);
    *input = rest;
    text::from_bytes(text).ok_or_else(|| invalid("a name is not valid on this system"))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests;
