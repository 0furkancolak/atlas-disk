# Changelog

## 0.4.0

- The window tells when a new version is out, and installs it when you click. The daily look can be turned off in the menu

## 0.3.0

- Cleaning up in the window: what is safe to delete, what needs a look first and what must stay
- Moving ticked or selected entries to the Trash, after a confirmation
- The connected disks with their free space on the first screen and in the menu, external ones too. A click scans one
- After a scan the window says how much is safe to delete
- Backups and systems on other disks are protected
- A scan of `/` on macOS shows every file at its usual path
- `atlas-disk --mcp` lets Claude Desktop, Claude Code and other assistants ask for reports and suggest what to clean up. It only reads
- `--show cleanup` prints the same three groups

## 0.2.0

- The licence is Apache-2.0 instead of MIT
- A disk image (`.dmg`) for Mac, setup program for Windows and a `.deb` package for Debian and Ubuntu
- The macOS package also runs on Macs with an Intel processor.
- A package for Windows (x86_64), with the window.
- Installation with Homebrew and Scoop.

## 0.1.0

First version.

- Parallel scan with allocated sizes; hard links count once
- Treemap in the terminal with search and mouse
- Plain text, JSON and CSV output
- Optional window with a nested treemap or rings, coloured by type, age or depth
- Filter by size, age and type
- Largest files, large old files, totals by type, folders that can be created again, equal files
- Saved scans and comparison with an earlier one
