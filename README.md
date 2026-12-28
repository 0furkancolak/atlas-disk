<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Atlas Disk logo">

<h1>Atlas Disk</h1>

Shows what takes up space on your disk, as a map in a window or in the terminal.

[Website](https://atlas-disk.nafru.com/en/) | [Download](https://github.com/0furkancolak/atlas-disk/releases/latest) | [Sponsor](https://github.com/sponsors/nafrucom)

English | [Türkçe](README.tr.md) | [Deutsch](README.de.md)

[![Release](https://img.shields.io/github/v/release/0furkancolak/atlas-disk)](https://github.com/0furkancolak/atlas-disk/releases/latest)
[![CI](https://github.com/0furkancolak/atlas-disk/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/atlas-disk/actions/workflows/ci.yml)
[![Licence: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="The Atlas Disk window: the folders by size at the left, a map of nested boxes in the middle, and the details of the selected folder below it. The folder is invented.">
</picture>

## The problem it solves

Your disk is almost full, and opening folders one by one to see their size takes hours. The space usually hides where you do not expect it: `node_modules` of old projects, a video that was downloaded twice, a virtual machine nobody opened for a year.

Atlas Disk scans a folder and draws everything in proportion to its size, so the large parts stand out. Then it helps you to clean up: it tells what is safe to delete, what needs a look first and what must stay. Nothing goes without your confirmation. File names and sizes stay on your computer unless you connect an assistant yourself.

## Features

- **Map or rings.** Folders appear as nested boxes or as rings, coloured by file type, age or depth.
- **Real sizes.** It counts the space allocated on disk, like `du`. Hard links count once.
- **Files with the same contents.** It compares the size first and then a hash of the contents.
- **Large files nobody touched.** The largest files that did not change for a year get a list of their own.
- **Clean up.** Caches, build folders, old installers and applications are listed in three groups: safe to delete, look first, do not delete. What you tick moves to the Trash, so you can put it back.
- **External disks.** Connected disks are listed with their free space, and a click scans one. Cleaning up works on them too, and backups on them stay protected.
- **Works with Claude.** Claude Desktop and Claude Code can ask Atlas Disk for a report and suggest what to clean up. This connection only reads.
- **Protected data.** System folders, passwords, mail, photo libraries and the history of projects cannot be deleted from the window, whatever you select.
- **Updates.** The window tells when a new version is out and installs it when you click. On Linux it opens the download page. The daily look at GitHub can be turned off in the menu.
- **Comparison with an earlier scan.** You can save a scan and see later what grew since then.
- **Filter and search.** Narrow the result down by size, age and type, or search by name.
- **Terminal and scripts.** The map also works in a terminal, for example on a server where no window can open. The output can be text, JSON or CSV.

## Install

**macOS** (13 or later, Apple Silicon and Intel), with [Homebrew](https://brew.sh). The command for the terminal comes with the app:

```sh
brew install --cask 0furkancolak/tap/atlas-disk
```

**Windows** (x86_64), with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install atlas-disk
```

**Installers** are on the [page of the latest release](https://github.com/0furkancolak/atlas-disk/releases/latest): `.dmg` for macOS, `setup.exe` for Windows and `.deb` for Debian and Ubuntu (x86_64). A `.tar.gz` for other Linux distributions and `SHA256SUMS` are there as well. The Mac package is signed and approved by Apple. The Windows files are not signed, so Windows warns when you open a copy that you downloaded yourself.

**From source**, with a current stable Rust:

```sh
git clone https://github.com/0furkancolak/atlas-disk
cd atlas-disk
cargo install --path . --locked                  # terminal only
cargo install --path . --locked --features gui   # with the window
```

On Linux, building the window needs `libfontconfig-dev`, `libxkbcommon-x11-dev` and `libwayland-dev`.

## Quick start

```sh
atlas-disk ~/Projects                       # the map in the terminal
atlas-disk --gui ~/Projects                 # the same folder in the window
atlas-disk --show duplicates ~              # files with the same contents
atlas-disk --show files --older-than 365 ~  # the largest files unchanged for a year
atlas-disk --save january.atlas ~           # save a scan
atlas-disk --compare january.atlas ~        # what grew since that scan
```

When you open the app, it shows your disks and lets you choose a folder. After the scan, the line at the bottom says how much is safe to delete. A click on a folder in the map zooms into it, and the buttons above the list switch to the largest files, old files, duplicates and the other lists. These keys help most:

| Key | What it does |
| --- | --- |
| Arrow keys, `Enter`, `Backspace` | Select, open a folder, go back to its parent |
| `Cmd+O`, `Cmd+R` | Choose a folder, scan again |
| `Cmd+F` | Search by name |
| `1` to `8` | Open one of the lists |
| `V`, `C` | Switch between map and rings, change what the colours mean |
| `Space`, `Cmd+Backspace` | Tick an entry in the list for cleaning up, move it to the Trash |
| `Cmd+S`, `Cmd+D` | Save the scan, compare with a saved one |

On Linux and Windows it is `Ctrl` instead of `Cmd`. In the terminal, `/` searches and `q` quits.

## Connect Claude

With Claude Code, one command is enough:

```sh
claude mcp add --scope user atlas-disk -- atlas-disk --mcp
```

For Claude Desktop, open Settings, Developer, Edit Config, add this and start Claude again. On Windows and Linux, `command` is the path that `where atlas-disk` or `which atlas-disk` prints:

```json
{
  "mcpServers": {
    "atlas-disk": {
      "command": "/Applications/Atlas Disk.app/Contents/MacOS/atlas-disk",
      "args": ["--mcp"]
    }
  }
}
```

Then you can ask, for example, "What can I clean up on my external disk?" Claude sees names, sizes and dates of files, not their contents. It cannot delete anything through this connection. You move entries to the Trash yourself in the window. The same connection works with other assistants that support the Model Context Protocol (MCP).

## Limits

- The groups for cleaning up are a hint, based on names and places. The space is free only after you empty the Trash. In the terminal the list is shown, but nothing can be deleted.
- A saved scan holds all file names and is not encrypted.
- Copies that share blocks (APFS, Btrfs) count in full, so deleting one of them may free no space. The search for equal files skips files below 1 MiB.
- The whole tree is kept in memory.

The [full list](docs/usage.md#limits) is in the reference.

## Documentation

- [Full reference](docs/usage.md): every option and key, how it works and all limits
- [Changelog](CHANGELOG.md)
- `atlas-disk --help` shows the options in the terminal

## Contributing

Bug reports and ideas are welcome as an [issue](https://github.com/0furkancolak/atlas-disk/issues). Before a pull request, please run `cargo test --locked`. The tests of the window also need `--features gui`. Please report security problems privately, as described in [SECURITY.md](SECURITY.md). For everything else there is the [Nafru contact page](https://nafru.com/en/contact).

## Support

If Atlas Disk saves you time, you can support its development through [GitHub Sponsors](https://github.com/sponsors/nafrucom). Every feature stays free either way.

## Licence

[Apache-2.0](LICENSE). The licences of third party software are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Made by [Nafru](https://nafru.com/en).
