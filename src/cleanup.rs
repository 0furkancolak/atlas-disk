//! Sorts what takes up space into what can go, what needs a look first, and what must stay.

mod protection;

use std::cmp::Reverse;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::tree::{NodeId, NodeKind, Tree};

pub use protection::protection;

/// Smaller entries would only make the list long.
const MIN_LISTED: u64 = 1024 * 1024;
/// Entries that must stay are only listed when somebody could wonder about their size.
const MIN_LISTED_PROTECTED: u64 = 100 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Safety {
    /// Programs create it again.
    Safe,
    /// Only the user knows whether it is still needed.
    LookFirst,
    /// Deleting it here would lose data or break something.
    Keep,
}

impl Safety {
    pub fn title(self) -> &'static str {
        match self {
            Self::Safe => "Safe to delete",
            Self::LookFirst => "Look first",
            Self::Keep => "Do not delete here",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suggestion {
    pub entry: NodeId,
    pub safety: Safety,
    pub reason: &'static str,
}

/// How the name of an entry has to look.
enum Name {
    Is(&'static str),
    StartsWith(&'static str),
    EndsWith(&'static str),
    Any,
}

struct Rule {
    kind: NodeKind,
    name: Name,
    /// The folder that the entry has to be in.
    inside: Option<&'static str>,
    /// An entry beside it that proves what it is, for names that could mean anything.
    beside: Option<&'static str>,
    place: Place,
    safety: Safety,
    reason: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Belongs to a project. The same name inside the folder of a program may be a part of it.
    Project,
    Anywhere,
}

const PART_OF_A_PROGRAM: &str = "In the folder of a program, which may need it";

/// The first rule that fits decides.
const RULES: &[Rule] = &[
    project("node_modules", Some("package.json"), "npm install brings it back"),
    project("target", Some("Cargo.toml"), "cargo build creates it again"),
    project("target", Some("pom.xml"), "mvn package creates it again"),
    project("build", Some("build.gradle"), "gradle build creates it again"),
    project("build", Some("build.gradle.kts"), "gradle build creates it again"),
    project(".gradle", Some("build.gradle"), "gradle build creates it again"),
    project(".gradle", Some("build.gradle.kts"), "gradle build creates it again"),
    project(".next", Some("package.json"), "next build creates it again"),
    project("__pycache__", None, "Python creates it again"),
    safe("DerivedData", "Xcode", "Xcode builds it again"),
    safe("iOS DeviceSupport", "Xcode", "Xcode copies it from the device again"),
    safe("caches", ".gradle", "Downloaded again when needed"),
    safe("_cacache", ".npm", "Downloaded again when needed"),
    safe("registry", ".cargo", "Downloaded again when needed"),
    look(Name::Is("node_modules"), None, "No package.json beside it, may hold programs"),
    look(Name::Is(".venv"), None, "Python packages, installed by hand"),
    look(Name::Is("repository"), Some(".m2"), "Maven packages, some may exist only here"),
    look(Name::Is("Devices"), Some("CoreSimulator"), "Simulators with their apps and data"),
    look(Name::Is("Archives"), Some("Xcode"), "Builds that you sent to the App Store"),
    look(Name::EndsWith(".app"), None, "Application, its settings stay behind"),
    look(Name::EndsWith(".utm"), None, "Virtual machine with everything in it"),
    look(Name::EndsWith(".vmwarevm"), None, "Virtual machine with everything in it"),
    look(Name::EndsWith(".pvm"), None, "Virtual machine with everything in it"),
    look(Name::Is("Temp"), Some("Local"), "Running programs may use it"),
    installer(".dmg"),
    installer(".pkg"),
    installer(".iso"),
    installer(".msi"),
    installer(".exe"),
    installer(".deb"),
    look(Name::StartsWith("com.apple."), Some("Caches"), "Cache of macOS itself"),
    // One line for each program, because one of them may be running.
    cache("Caches"),
    cache(".cache"),
];

const fn project(name: &'static str, beside: Option<&'static str>, reason: &'static str) -> Rule {
    Rule {
        kind: NodeKind::Folder,
        name: Name::Is(name),
        inside: None,
        beside,
        place: Place::Project,
        safety: Safety::Safe,
        reason,
    }
}

const fn safe(name: &'static str, inside: &'static str, reason: &'static str) -> Rule {
    Rule { inside: Some(inside), place: Place::Anywhere, ..project(name, None, reason) }
}

const fn look(name: Name, inside: Option<&'static str>, reason: &'static str) -> Rule {
    Rule {
        kind: NodeKind::Folder,
        name,
        inside,
        beside: None,
        place: Place::Anywhere,
        safety: Safety::LookFirst,
        reason,
    }
}

const fn installer(ending: &'static str) -> Rule {
    let reason = "Installer, not needed after installing";
    Rule { kind: NodeKind::File, ..look(Name::EndsWith(ending), Some("Downloads"), reason) }
}

const fn cache(folder: &'static str) -> Rule {
    Rule { name: Name::Any, ..safe("", folder, "Cache, the program fills it again") }
}

impl Rule {
    fn fits(&self, tree: &Tree, parent: NodeId, kind: NodeKind, name: &OsStr) -> bool {
        let is_beside = |wanted| tree.node(parent).children.iter().any(|&id| tree.node(id).name == wanted);
        kind == self.kind
            && self.name.fits(name)
            && self.inside.is_none_or(|folder| folder_name(tree, parent) == Some(OsStr::new(folder)))
            && self.beside.is_none_or(is_beside)
    }

    fn judge(&self, path: &Path) -> (Safety, &'static str) {
        if self.place == Place::Project && is_in_program_folder(path) {
            (Safety::LookFirst, PART_OF_A_PROGRAM)
        } else {
            (self.safety, self.reason)
        }
    }
}

impl Name {
    fn fits(&self, name: &OsStr) -> bool {
        match self {
            Self::Is(wanted) => name == *wanted,
            Self::StartsWith(start) => name.as_encoded_bytes().starts_with(start.as_bytes()),
            Self::EndsWith(ending) => {
                let name = name.as_encoded_bytes();
                let start = name.len().saturating_sub(ending.len());
                start > 0 && name[start..].eq_ignore_ascii_case(ending.as_bytes())
            }
            Self::Any => true,
        }
    }
}

/// The scanned folder itself is named by its full path.
fn folder_name(tree: &Tree, folder: NodeId) -> Option<&OsStr> {
    Path::new(&tree.node(folder).name).file_name()
}

/// Programs keep themselves in hidden folders and in the folders for settings.
fn is_in_program_folder(path: &Path) -> bool {
    let mut folders = path.parent().into_iter().flat_map(Path::iter);
    folders.any(|name| name.as_encoded_bytes().starts_with(b".") || name == "Library" || name == "AppData")
}

/// The home folder of the user, written like the paths of a scan.
pub fn home() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    // On Windows this would add a prefix that the paths of a scan do not have.
    if cfg!(windows) { Some(home) } else { Some(home.canonicalize().unwrap_or(home)) }
}

/// What could be cleaned up and what must stay, in the order of `Safety` and then by size.
/// Nothing inside a listed entry is listed again, except for caches among data that must stay.
pub fn find(tree: &Tree, home: Option<&Path>) -> Vec<Suggestion> {
    let mut found = Vec::new();
    let mut is_inside = vec![false; tree.len()];
    let mut is_inside_protected = vec![false; tree.len()];
    // Parents come before their children.
    for (entry, node) in tree.nodes() {
        let Some(parent) = node.parent else { continue };
        is_inside[entry.index()] = is_inside[parent.index()];
        is_inside_protected[entry.index()] = is_inside_protected[parent.index()];
        if is_inside[entry.index()] || node.size < MIN_LISTED {
            continue;
        }
        let rule = RULES.iter().find(|rule| rule.fits(tree, parent, node.kind, &node.name));
        let may_be_protected = node.size >= MIN_LISTED_PROTECTED && !is_inside_protected[entry.index()];
        if rule.is_none() && !may_be_protected {
            continue;
        }
        // Paths are only built for the few entries that need one.
        let path = tree.path(entry);
        match (protection(&path, home), rule) {
            (None, Some(rule)) => {
                let (safety, reason) = rule.judge(&path);
                is_inside[entry.index()] = true;
                found.push(Suggestion { entry, safety, reason });
            }
            (Some(protection), _) if may_be_protected && protection.covers_contents => {
                is_inside_protected[entry.index()] = true;
                found.push(Suggestion { entry, safety: Safety::Keep, reason: protection.reason });
            }
            _ => {}
        }
    }
    found.sort_by_key(|suggestion| (suggestion.safety, Reverse(tree.node(suggestion.entry).size)));
    found
}

/// How many entries a group has and how much they take up.
pub fn total(tree: &Tree, found: &[Suggestion], safety: Safety) -> (usize, u64) {
    let sizes = found.iter().filter(|suggestion| suggestion.safety == safety);
    sizes.fold((0, 0), |(count, bytes), suggestion| {
        (count + 1, bytes.saturating_add(tree.node(suggestion.entry).size))
    })
}

#[cfg(test)]
mod tests;
