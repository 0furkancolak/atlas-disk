//! Which key does what in the window.

use std::path::PathBuf;

use gpui::{Action, Keystroke};

use super::panel::Panel;
use super::reveal;
use crate::browser::Movement;
use crate::filter::Filter;

/// A shortcut with the main modifier: Command on macOS, Control elsewhere.
#[cfg(target_os = "macos")]
macro_rules! with_main {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! with_main {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

pub const QUIT_KEYS: [&str; 2] = [with_main!("q"), with_main!("w")];

pub const TRASH_LABEL: &str = if cfg!(windows) { "Move to the Recycle Bin" } else { "Move to the Trash" };

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Select(Movement),
    Open,
    Leave,
    Rescan,
    ChooseFolder,
    ScanHome,
    ScanDisk(PathBuf),
    OpenScan,
    SaveScan,
    CompareWithScan,
    StopComparing,
    ExportCsv,
    TogglePanel(Panel),
    ToggleShape,
    NextColorMode,
    SetFilter(Filter),
    FindDuplicates,
    StopFindingDuplicates,
    DismissNotice,
    Reveal,
    /// Ticks the selected entry in the list for cleaning up.
    ToggleMark,
    MarkAllSafe,
    MoveToTrash,
    ChangeTheme,
    LookForUpdate,
    ChangeUpdateChecks,
    /// Goes on with the update that the window offers.
    ContinueUpdate,
    DismissUpdate,
    ToggleMenu,
    StartSearch,
    /// Closes the menu, ends the search, cancels the scan or closes the panel,
    /// whichever comes first.
    Cancel,
    CancelScan,
    Type(String),
    DeleteCharacter,
    Paste,
}

impl Command {
    /// Does nothing before there is a result.
    pub fn needs_result(&self) -> bool {
        matches!(
            self,
            Self::SaveScan
                | Self::ExportCsv
                | Self::CompareWithScan
                | Self::Reveal
                | Self::MoveToTrash
                | Self::StartSearch
                | Self::Paste
        )
    }
}

/// Lets menus and shortcuts run a command.
#[derive(Debug, Clone, PartialEq, Action)]
#[action(namespace = atlas_disk, no_json)]
pub struct Run(pub Command);

/// A command as menus show it.
pub struct MenuEntry {
    pub label: &'static str,
    /// In the notation of the library.
    pub shortcut: &'static str,
    pub command: Command,
}

pub fn file_menu() -> Vec<MenuEntry> {
    vec![
        entry("Choose folder", with_main!("o"), Command::ChooseFolder),
        entry("Scan again", with_main!("r"), Command::Rescan),
        entry("Save this scan", with_main!("s"), Command::SaveScan),
        entry("Open a saved scan", with_main!("shift-o"), Command::OpenScan),
        entry("Compare with a saved scan", with_main!("d"), Command::CompareWithScan),
        entry("Export as CSV", with_main!("e"), Command::ExportCsv),
        entry(reveal::LABEL, with_main!("shift-r"), Command::Reveal),
        entry(TRASH_LABEL, with_main!("backspace"), Command::MoveToTrash),
    ]
}

pub fn view_menu() -> Vec<MenuEntry> {
    vec![
        entry("Search by name", with_main!("f"), Command::StartSearch),
        entry("Open the selected folder", with_main!("down"), Command::Open),
        entry("Go to the parent folder", with_main!("up"), Command::Leave),
        entry("Change the appearance", with_main!("t"), Command::ChangeTheme),
    ]
}

/// These have no shortcut, because they are rarely needed.
pub fn update_menu() -> Vec<MenuEntry> {
    vec![
        entry("Check for updates", "", Command::LookForUpdate),
        entry("Check automatically", "", Command::ChangeUpdateChecks),
    ]
}

fn entry(label: &'static str, shortcut: &'static str, command: Command) -> MenuEntry {
    MenuEntry { label, shortcut, command }
}

/// Everything that works together with the main modifier, whatever has the focus.
pub fn shortcuts() -> Vec<(&'static str, Command)> {
    let paste = entry("Paste", with_main!("v"), Command::Paste);
    let entries = file_menu().into_iter().chain(view_menu()).chain([paste]);
    entries.map(|entry| (entry.shortcut, entry.command)).collect()
}

/// How the shortcut of a command is written on this system. Empty without a shortcut.
pub fn shortcut_label(command: &Command) -> String {
    let mut shortcuts = shortcuts().into_iter();
    let shortcut = shortcuts.find(|(_, other)| other == command).map_or("", |(shortcut, _)| shortcut);
    if shortcut.is_empty() {
        return String::new();
    }
    let (is_shifted, key) = match shortcut.strip_prefix(with_main!("shift-")) {
        Some(key) => (true, key),
        None => (false, shortcut.trim_start_matches(with_main!(""))),
    };
    let key = key.to_uppercase().replace("UP", "↑").replace("DOWN", "↓").replace("BACKSPACE", "⌫");
    match (cfg!(target_os = "macos"), is_shifted) {
        (true, true) => format!("⇧⌘{key}"),
        (true, false) => format!("⌘{key}"),
        (false, true) => format!("Ctrl+Shift+{key}"),
        (false, false) => format!("Ctrl+{key}"),
    }
}

/// Where typed letters go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Browse,
    Search,
}

/// Keys without the main modifier.
pub fn command_for(key: &Keystroke, mode: InputMode) -> Option<Command> {
    if key.modifiers.control || key.modifiers.platform {
        return None;
    }
    movement(key).map(Command::Select).or_else(|| match mode {
        InputMode::Browse => browse_command(key),
        InputMode::Search => search_command(key),
    })
}

fn movement(key: &Keystroke) -> Option<Movement> {
    match key.key.as_str() {
        "up" => Some(Movement::Previous),
        "down" => Some(Movement::Next),
        "pageup" => Some(Movement::PageUp),
        "pagedown" => Some(Movement::PageDown),
        "home" => Some(Movement::First),
        "end" => Some(Movement::Last),
        _ => None,
    }
}

/// The number keys open the panels in the order of their buttons.
fn panel_for(key: &str) -> Option<Panel> {
    let number: usize = key.parse().ok()?;
    Panel::ALL.get(number.checked_sub(1)?).copied()
}

fn browse_command(key: &Keystroke) -> Option<Command> {
    if let Some(panel) = panel_for(&key.key) {
        return Some(Command::TogglePanel(panel));
    }
    match key.key.as_str() {
        "v" => Some(Command::ToggleShape),
        "c" => Some(Command::NextColorMode),
        "enter" | "right" | "l" => Some(Command::Open),
        "backspace" | "left" | "h" => Some(Command::Leave),
        "k" => Some(Command::Select(Movement::Previous)),
        "j" => Some(Command::Select(Movement::Next)),
        "space" => Some(Command::ToggleMark),
        "r" => Some(Command::Rescan),
        "/" => Some(Command::StartSearch),
        "escape" => Some(Command::Cancel),
        _ => None,
    }
}

fn search_command(key: &Keystroke) -> Option<Command> {
    match key.key.as_str() {
        "enter" => Some(Command::Open),
        "backspace" => Some(Command::DeleteCharacter),
        "escape" => Some(Command::Cancel),
        _ => {
            let typed = key.key_char.as_ref().filter(|text| !text.contains(char::is_control))?;
            Some(Command::Type(typed.clone()))
        }
    }
}

#[cfg(test)]
mod tests;
