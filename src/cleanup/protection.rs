//! Paths that this program never deletes, whatever the user selects.

use std::path::{Component, Path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Protection {
    pub reason: &'static str,
    /// Everything inside is protected for the same reason.
    pub covers_contents: bool,
}

const SYSTEM: &str = "Belongs to the system or to installed programs";
const MAIN_FOLDER: &str = "One of the main folders of your account";
const PROGRAM_DATA: &str = "Data of programs, delete it in the program itself";
const SECRETS: &str = "Holds keys and passwords";
const BACKUP: &str = "A backup, delete it in the program that made it";

/// Folders at the top of a disk.
#[cfg(target_os = "macos")]
const SYSTEM_FOLDERS: &[&str] = &[
    "System", "Library", "Users", "usr", "bin", "sbin", "private", "etc", "var", "tmp", "opt", "cores",
    "dev", "nix",
];
#[cfg(windows)]
const SYSTEM_FOLDERS: &[&str] = &[
    "Windows",
    "Program Files",
    "Program Files (x86)",
    "ProgramData",
    "Users",
    "Recovery",
    "Boot",
    "EFI",
    "$Recycle.Bin",
    "System Volume Information",
    "pagefile.sys",
    "hiberfil.sys",
    "swapfile.sys",
];
#[cfg(not(any(target_os = "macos", windows)))]
const SYSTEM_FOLDERS: &[&str] = &[
    "bin", "boot", "dev", "etc", "home", "lib", "lib32", "lib64", "nix", "opt", "proc", "root", "sbin",
    "snap", "sys", "tmp", "usr", "var",
];

/// Folders whose contents are other disks.
const MOUNT_FOLDERS: &[&[&str]] = &[&["Volumes"], &["mnt"], &["media"], &["run", "media"]];

/// Folders at the top of any disk that belong to a system on it or to its backups.
const FOLDERS_OF_OTHER_DISKS: &[(&str, &str)] = &[
    ("System", SYSTEM),
    ("Windows", SYSTEM),
    ("Program Files", SYSTEM),
    ("Program Files (x86)", SYSTEM),
    ("System Volume Information", SYSTEM),
    ("lost+found", SYSTEM),
    (".Spotlight-V100", SYSTEM),
    (".fseventsd", SYSTEM),
    (".DocumentRevisions-V100", SYSTEM),
    ("Backups.backupdb", BACKUP),
];
/// Time Machine names its backups by their date and one of these.
const BACKUP_ENDINGS: &[&str] = &[".backup", ".previous", ".inprogress", ".backupbundle"];
/// Where a system keeps the accounts.
const ACCOUNT_FOLDERS: &[&str] = &["Users", "home"];

/// Folders below the home folder that are protected with everything in them.
const PRIVATE_FOLDERS: &[(&[&str], &str)] = &[
    (&[".ssh"], SECRETS),
    (&[".gnupg"], SECRETS),
    (&[".aws"], SECRETS),
    (&[".kube"], SECRETS),
    (&[".password-store"], SECRETS),
    (&[".local", "share", "keyrings"], SECRETS),
    (&["Library", "Keychains"], SECRETS),
    (&["Library", "Accounts"], SECRETS),
    (&["Library", "Mail"], "Your mail, delete messages in Mail"),
    (&["Library", "Messages"], "Your messages, delete them in Messages"),
    (&["Library", "Photos"], "Belongs to your photo library"),
    (&["Library", "Calendars"], PROGRAM_DATA),
    (&["Library", "Safari"], PROGRAM_DATA),
    (&["Library", "Preferences"], "Settings of your programs"),
    (&["Library", "Mobile Documents"], "iCloud Drive, deleting here deletes on every device"),
    (&["Library", "CloudStorage"], "Cloud files, deleting here deletes on every device"),
    (&["Library", "Application Support", "AddressBook"], PROGRAM_DATA),
    (
        &["Library", "Application Support", "MobileSync"],
        "Backups of an iPhone or iPad, delete them in Finder",
    ),
];

/// Every program has a folder with its data in one of these.
const DATA_FOLDERS: &[&[&str]] =
    &[&["Library", "Containers"], &["Library", "Group Containers"], &["AppData", "Local", "Packages"]];

/// Protected themselves, but not with their contents.
const MAIN_FOLDERS: &[&[&str]] = &[
    &["Applications"],
    &["Desktop"],
    &["Documents"],
    &["Downloads"],
    &["Movies"],
    &["Music"],
    &["Pictures"],
    &["Public"],
    &["Videos"],
    &["OneDrive"],
    &[".config"],
    &[".local", "share"],
    &["AppData", "Local"],
    &["AppData", "LocalLow"],
    &["AppData", "Roaming"],
    &["Library", "Application Support"],
];

/// Why a path must stay. Only looks at the path, never at the disk.
pub fn protection(path: &Path, home: Option<&Path>) -> Option<Protection> {
    // A path like `/a/../b` is somewhere else than it seems.
    if !path.is_absolute() || path.components().any(|part| part == Component::ParentDir) {
        return Some(all("Not a complete path"));
    }
    let names: Vec<&str> = names(path);
    if names.is_empty() {
        return Some(only("A whole disk"));
    }
    if home.is_some_and(|home| home.starts_with(path)) {
        return Some(only("Holds your home folder"));
    }
    known_anywhere(&names).or_else(|| match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(below_home) => in_home(&self::names(below_home)),
        None => outside_home(&names),
    })
}

const fn all(reason: &'static str) -> Protection {
    Protection { reason, covers_contents: true }
}

const fn only(reason: &'static str) -> Protection {
    Protection { reason, covers_contents: false }
}

/// A name that is not valid text is none of the known ones.
fn names(path: &Path) -> Vec<&str> {
    let names = path.components().filter_map(|part| match part {
        Component::Normal(name) => Some(name.to_str().unwrap_or("\u{fffd}")),
        _ => None,
    });
    names.collect()
}

fn known_anywhere(names: &[&str]) -> Option<Protection> {
    let (_, folders) = names.split_last()?;
    let has_ending = |name: &str, ending: &str| {
        let name = name.to_ascii_lowercase();
        name.len() > ending.len() && name.ends_with(ending)
    };
    if folders.iter().any(|name| has_ending(name, ".app")) {
        return Some(all("Part of an application, delete the whole application"));
    }
    if names.iter().any(|name| has_ending(name, ".photoslibrary")) {
        return Some(all("Your photo library, delete pictures in Photos"));
    }
    if names.iter().any(|name| is(name, ".git")) {
        return Some(all("The whole history of a project"));
    }
    if names.iter().any(|name| is(name, ".Trash") || is(name, ".Trashes") || is(name, "$Recycle.Bin")) {
        return Some(all("Deleted already, empty the trash to free the space"));
    }
    None
}

fn in_home(names: &[&str]) -> Option<Protection> {
    let private = PRIVATE_FOLDERS.iter().find(|(folder, _)| starts_with(names, folder));
    if let Some((_, reason)) = private {
        return Some(all(reason));
    }
    if starts_with(names, &[".local", "share", "Trash"]) {
        return Some(all("Deleted already, empty the trash to free the space"));
    }
    if let Some(folder) = DATA_FOLDERS.iter().find(|folder| starts_with(names, folder)) {
        let is_folder_itself = names.len() == folder.len();
        // Programs keep their caches there too.
        let is_in_cache = names[..names.len() - 1].iter().any(|name| is(name, "Caches"));
        return (!is_in_cache).then_some(if is_folder_itself {
            only(PROGRAM_DATA)
        } else {
            all(PROGRAM_DATA)
        });
    }
    // The folders on the way to a protected one would take it along.
    let private = PRIVATE_FOLDERS.iter().map(|(folder, _)| folder);
    let mut known = private.chain(MAIN_FOLDERS).chain(DATA_FOLDERS);
    if known.any(|folder| starts_with(folder, names)) {
        return Some(only(MAIN_FOLDER));
    }
    // The other folders of the library belong to the system. Only their contents may go.
    (names.len() <= 2 && is(names[0], "Library")).then_some(only(MAIN_FOLDER))
}

fn outside_home(names: &[&str]) -> Option<Protection> {
    for mounts in MOUNT_FOLDERS {
        if starts_with(names, mounts) {
            // `/media/user/disk` has the name of the user in between, so the disk is one deeper there.
            let depth = if is(names[names.len().min(mounts.len()) - 1], "media") { 2 } else { 1 };
            return match names.get(mounts.len() + depth..) {
                None | Some([]) => Some(only("A whole disk")),
                Some(names) => on_other_disk(names),
            };
        }
    }
    if starts_with(&["Applications", "Utilities"], names) {
        return Some(only(SYSTEM));
    }
    SYSTEM_FOLDERS.iter().any(|folder| is(names[0], folder)).then_some(all(SYSTEM))
}

/// `names` starts at the top of the disk.
fn on_other_disk(names: &[&str]) -> Option<Protection> {
    if let Some((_, reason)) = FOLDERS_OF_OTHER_DISKS.iter().find(|(folder, _)| is(names[0], folder)) {
        return Some(all(reason));
    }
    if BACKUP_ENDINGS.iter().any(|ending| names[0].to_ascii_lowercase().ends_with(ending)) {
        return Some(all(BACKUP));
    }
    if ACCOUNT_FOLDERS.iter().any(|folder| is(names[0], folder)) {
        return if names.len() <= 2 {
            Some(only("Holds the files of an account"))
        } else {
            in_home(&names[2..])
        };
    }
    None
}

fn starts_with(names: &[&str], folder: &[&str]) -> bool {
    names.len() >= folder.len() && names.iter().zip(folder).all(|(name, wanted)| is(name, wanted))
}

/// Most disks of macOS and Windows do not tell upper from lower case.
fn is(name: &str, wanted: &str) -> bool {
    name.eq_ignore_ascii_case(wanted)
}

#[cfg(test)]
mod tests;
