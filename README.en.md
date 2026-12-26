<p align="center"><img src="assets/logo/logo.svg" width="128" alt="The atlas-disk logo"></p>

# atlas-disk

[Türkçe](README.md)

atlas-disk shows what takes up disk space. It scans a folder with several threads and shows the result as a treemap in the terminal, as text, JSON or CSV, or as a map in a window.

It never changes or deletes what it scans. It writes a file only when you ask for one, only to the name that you give, and never over an existing file. It does not use the network.

![The atlas-disk window: the open folder as a list at the left, a map of nested boxes in the middle, details of the selected entry below it](docs/ekran.png)

## Features

- A nested treemap or rings, coloured by file type, age or depth
- Largest files, large files that nobody changed for a year, totals by file type
- Files with the same contents, compared by size first and then by hash
- Folders that programs can create again, such as `node_modules`, `target` and caches
- Saved scans, and what grew since then
- A filter by size, age and type, and search by name

## Install

**macOS**, with [Homebrew](https://brew.sh). The package runs on Apple Silicon and Intel:

```sh
brew install --cask 0furkancolak/tap/atlas-disk
```

The package for **Linux** is on the Releases page.

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install atlas-disk
```

Installers are on [the page of the latest release](https://github.com/0furkancolak/atlas-disk/releases/latest): `.dmg` for Mac, `-setup.exe` for Windows, `.deb` for Debian and Ubuntu. The Windows file is not signed, so Windows warns when it is opened.

The packages can also be downloaded by hand from the [Releases](https://github.com/0furkancolak/atlas-disk/releases) page.

- macOS: move `atlas-disk.app` to Applications and double-click it. The package runs on Apple Silicon and Intel, and is signed and approved by Apple.
- Windows (x86_64): copy `atlas-disk.exe` to a folder on your `PATH`. `atlas-disk --gui` opens the window. The package is not signed, so Windows warns when a copy downloaded by hand is opened.
- Linux: copy `atlas-disk` to `~/.local/bin` and the contents of `share` to `~/.local/share`. The window needs `libfontconfig1`, `libxkbcommon-x11-0` and a Vulkan driver such as `mesa-vulkan-drivers`.

From source, with a current stable Rust:

```sh
cargo install --path .                  # terminal only
cargo install --path . --features gui   # with the window
```

To build the window on Linux, install `libfontconfig-dev`, `libxkbcommon-x11-dev` and `libwayland-dev` first.

## Examples

```sh
atlas-disk ~/Projects                       # treemap in the terminal
atlas-disk --gui ~/Projects                 # window
atlas-disk --plain -n 5 ~                   # the 5 largest folders
atlas-disk --show duplicates ~              # files with the same contents
atlas-disk --show files --older-than 365 ~  # largest files unchanged for a year
atlas-disk --save january.atlas ~           # save a scan
atlas-disk --compare january.atlas ~        # what grew since then
```

`atlas-disk --help` lists all options and keys.

## Limits

- Tried on macOS 27.3, Apple M4: text, JSON and CSV output, saved scans, comparison, the terminal screen, and the window with its menus, shortcuts and dialogs. Totals were the same as those of `du`. Not tried there: "Show in Finder", full screen, protected and iCloud folders, and a scan of `/`. The Intel version was tried with Rosetta and not on a real Intel Mac.
- The window in its present look, and its message when no display can be reached, have not been run on Linux yet. The terminal part was developed and used on Linux.
- On Windows the tests run on a Windows Server 2022 machine of GitHub, on NTFS: hard links, junctions, compressed and sparse files, deep paths and folders without access. The window was opened there without a graphics card and a picture of it was checked, but nobody has used the program by hand. Not tried there: "Show in Explorer", the dialogs, network drives, ReFS, drives that are mounted in a folder, and OneDrive folders.
- On Windows a junction is not followed, like a symbolic link, and a drive that is mounted in a folder counts as another file system. Only the main contents of a file are counted, not its alternate data streams. A window that was started from a terminal closes together with that terminal.
- A saved scan can only be opened on the kind of system that wrote it: Windows, or macOS and Linux.
- Sizes are allocated blocks, like `du`. Hard links count once. Copies that share blocks (APFS, Btrfs) count in full.
- File types come from the ending of the name. The list of folders that can be created again is only a hint, based on names. Look before you delete.
- The search for equal files skips files below 1 MiB.
- While the window is open, the graphics driver may write its own cache, such as `~/.cache/mesa_shader_cache` on Linux. In the terminal nothing is written.
- Saved scans hold all file names and are not encrypted.
- The whole tree is kept in memory.

The Turkish [README](README.md) has the complete list of options, keys and limits.

## Licence

[Apache-2.0](LICENSE). The licences of the libraries and icons are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). See [SECURITY.md](SECURITY.md) for reporting a security problem.
