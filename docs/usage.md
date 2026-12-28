# Atlas Disk: full reference

[Back to the README](../README.md) | English | [Türkçe](usage.tr.md)

## Installing a package by hand

The [Releases](https://github.com/0furkancolak/atlas-disk/releases) page has a `.dmg` for macOS, a `-setup.exe` for Windows, and a `.deb` and a `.tar.gz` for Linux.

- macOS: open the `.dmg`, drag `Atlas Disk.app` to the Applications folder and double-click it. The program asks which folder to scan. The package runs on Apple Silicon and Intel, and is signed and approved by Apple. `brew install --cask 0furkancolak/tap/atlas-disk` installs the same app and also puts the command `atlas-disk` on your `PATH`.
- Windows (x86_64): install with the `-setup.exe` or with Scoop. `atlas-disk --gui` opens the window. The package is not signed, so Windows warns when a copy that was downloaded by hand is opened for the first time.
- Linux: install the `.deb`, or unpack the `.tar.gz` and copy `atlas-disk` to `~/.local/bin` and the contents of `share` to `~/.local/share`. The program then appears in the application menu as well. It needs `libfontconfig1`, `libxkbcommon-x11-0` and a Vulkan driver such as `mesa-vulkan-drivers`.

A build from source has no window unless you ask for it with `--features gui`, because the window adds hundreds of dependencies.

## Running it

```sh
atlas-disk ~/Projects         # opens the treemap screen
atlas-disk --plain -n 5 ~     # prints the 5 largest folders
atlas-disk --json ~           # prints the result as JSON

atlas-disk --show duplicates ~              # finds files with the same contents
atlas-disk --show files --older-than 365 ~  # the largest files unchanged for a year
atlas-disk --save january.atlas ~           # saves the scan
atlas-disk --compare january.atlas ~        # prints what grew since that day
```

You can also try it without installing it: `cargo run --release -- ~/Projects`.

Output of the plain mode:

```text
/home/user/project
112.9 MiB in 6 files and 5 folders

   60.0 MiB  53.1%  video
   34.0 MiB  30.1%  photo
   25.0 MiB  22.1%  photo/holiday
    4.0 MiB   3.5%  code
```

The treemap screen (each box has its own colour in the terminal):

```text
/home/user/project
112.9 MiB in 5 entries
video/                      photo/                       60.0 MiB  53.2% video/
60.0 MiB                    34.0 MiB                     34.0 MiB  30.1% photo/
                                                         14.0 MiB  12.4% backup.zip
                                                          4.0 MiB   3.5% code/
                                                        900.0 KiB   0.8% notes.txt




                            backup.zip         code/
                            14.0 MiB


                                               notes…
video/
q quit  up/down select  enter open  backspace back  r rescan  / search
```

Names that do not fit are shortened with `…`, and sizes that do not fit are left out of the box. The full name of the selected entry stands above the line with the keys.

### Keys

| Key | What it does |
| --- | --- |
| Up and Down, `k` and `j` | Moves in the list |
| `PgUp` and `PgDn`, `Home` and `End` | Moves faster in the list |
| `Enter`, Right, `l` | Opens the selected folder |
| `Backspace`, Left, `h` | Goes back to the parent folder |
| `/` | Searches the whole scan by name. `Enter` shows the match in its folder, `Esc` ends the search |
| `r` | Scans again and stays in the present folder |
| Mouse | A click selects, a click on the selected entry opens it, the wheel moves, a right click goes back to the parent folder |
| `q`, `Esc`, `Ctrl-C` | Quits, and cancels a running scan |

### Options

| Option | What it does |
| --- | --- |
| `--show WHAT` | Prints another list instead of the folders: `folders`, `files` (the largest files), `old` (the largest files unchanged for a year), `types` (totals by type), `cleanup` (what is safe to delete, what needs a look first and what must stay), `duplicates` (files with the same contents) |
| `--csv` | Prints every file and folder as a table: path, kind, type, bytes, last change |
| `--min-size SIZE` | Only files of at least this size (`500K`, `10M`, `2G`) |
| `--older-than DAYS`, `--newer-than DAYS` | Only files that did not change for this many days, or that changed within them. Only one of the two can be used |
| `--type TYPE` | Only `video`, `image`, `audio`, `document`, `archive`, `code`, `program` or `other` files |
| `--save FILE` | Saves the scan to a new file |
| `--open FILE` | Shows a saved scan instead of scanning |
| `--compare FILE` | Prints what grew and shrank since a saved scan. With `--gui` the window shows it |
| `-p`, `--plain` | Prints the largest folders instead of the treemap. Chosen by itself when the output is not a terminal |
| `-n N`, `--count N`, `--count=N` | Number of lines in plain mode and in JSON, from 1 to 100000 (default 20). `--csv` is not affected |
| `--json` | Prints the result as JSON |
| `--gui` | Opens the window, if the program was built with the `gui` feature |
| `--choose-folder` | Opens the window and lets you choose the folder there |
| `--all-filesystems` | Also scans other file systems that are mounted below the folder |
| `--mcp` | Answers an AI assistant over the Model Context Protocol, see [Connect Claude](../README.md#connect-claude) |

The filter applies to the treemap, the window and every output. `--save` always saves the whole scan.

Exit codes: `0` for success, `1` when the folder or file does not exist or cannot be read or written, `2` for a wrong argument, `130` when the scan was cancelled on the treemap screen. When a signal stops the program, the shell shows 128 plus the number of the signal in both modes: HUP 129, INT 130, QUIT 131, TERM 143. On Windows a program that was stopped with `Ctrl+Break` ends with the code `0xC000013A`.

## Window

```sh
atlas-disk --gui ~/Projects   # scans the folder and shows it
atlas-disk --choose-folder    # lets you choose the folder in the window
```

The toolbar is at the top, the list at the left, the drawing in the middle and the details of the selected entry below it. The last line shows the total of the scan, the running job and the folders that could not be read.

- **Map and rings:** The window opens with the map. Each box is a file or a folder, and its area follows the space it takes on disk. The contents of a folder are drawn inside its frame. In the ring view each ring is one level deeper, and the size of the open folder stands in the centre. A click on a folder zooms into it, and a click on the centre of the rings goes back to the parent folder. A click on a file opens the folder that holds it and selects the file.
- **Colours:** They show the file type, the age of the last change or the depth. Their meaning stands below the drawing. In the map only files are coloured, and folders that are too small to draw their contents. Folders take the colour of the type that needs the most space and of the newest change.
- **Lists** (the buttons above the list, or `1` to `8`): contents of the folder, largest files, large old files, totals by type, cleaning up, equal files, comparison and filter. A click on a line shows the entry in the drawing, and a click on a type leaves only the files of that type. The first button of the toolbar hides and shows the list.
- **Clean up:** The list has three groups. *Safe to delete* are caches and build folders that programs create again. *Look first* are applications, installers in the Downloads folder, virtual machines and similar things that only you can judge. *Do not delete here* are large entries that must stay, with the reason. Tick entries with a click or `Space`, or tick the whole first group with one button. Before anything moves to the Trash, a dialog names the entries and their size. Afterwards the folder is scanned again. The Trash button below the drawing does the same with any selected entry.
- **Disks:** The first screen and the menu list the connected disks with their free space, external ones too. A click scans one. A disk appears about two seconds after it was connected. Network disks, optical drives and read-only disk images are left out, but **Choose folder** can still open them.
- **Updates:** The window asks GitHub for the newest version at the start and then once a day. A bar at the bottom shows a new version. **Download** fetches it, and **Install and restart** puts it in place, so running work is not interrupted before you say so. On macOS the signature of the developer is checked first, on Windows the checksum of the release. Copies from an archive or Scoop, and packages on Linux, get a button to the download page instead. **Turn automatic update checks on or off** in the menu changes the daily look, and **Check for updates** looks at once. The question to GitHub holds nothing about you or your files. The terminal never looks for updates.
- **Menu:** The button with three dots at the top right saves the scan, opens a saved one, compares, writes CSV and changes the colours. On macOS the File and View menus of the menu bar have the same commands.
- **Search:** It covers the whole scan by name. Upper and lower case and accents make no difference ("sarki" finds "Şarkı").
- A new scan keeps the folder that you are in. If you cancel it, the previous result stays on screen.
- In a window narrower than 760 points the list takes the place of the drawing. In a low window the details and the meaning of the colours are hidden.
- The colours follow the light or dark theme of the system. You can also choose them in the menu.

![The Atlas Disk window in dark colours: the map view](ekran-koyu.png)

| Key | What it does |
| --- | --- |
| Arrow keys, `h` `j` `k` `l`, `Enter`, `Backspace` | Move as in the terminal |
| `Cmd+Down`, `Cmd+Up` | Opens the selected folder, goes to the parent folder |
| `Cmd+F` or `/` | Searches, `Esc` closes the search |
| `Cmd+R` or `r` | Scans again, `Esc` cancels the scan |
| `1` to `8` | Opens and closes the lists, `Esc` closes them too |
| `v`, `c` | Changes the view (map, rings) and the meaning of the colours |
| `Cmd+O` | Lets you choose a folder to scan |
| `Cmd+S`, `Cmd+Shift+O` | Saves the scan, opens a saved scan |
| `Cmd+D` | Lets you choose a saved scan to compare with |
| `Cmd+E` | Writes what is shown as CSV |
| `Cmd+Shift+R` | Shows the selected entry in Finder, on Windows in Explorer. On Linux it opens the folder |
| `Space` | Ticks the selected entry in the list for cleaning up |
| `Cmd+Backspace` | Asks, and then moves the ticked entries or the selected one to the Trash |
| `Cmd+T` | Changes the colours: system, light, dark |
| `Tab`, `Shift+Tab` | Moves between the buttons, `Enter` presses one |
| `Cmd+Q`, `Cmd+W` | Closes the window |

On Linux and Windows it is `Ctrl` instead of `Cmd`. The tooltips of the buttons show the shortcuts too.

The icons come from [Lucide](https://lucide.dev) (ISC licence, `assets/icons/LICENSE`) and are part of the program. On Linux the window uses Inter if it is installed, otherwise Noto Sans, Cantarell or DejaVu Sans, and on Windows Segoe UI. The pictures were taken on macOS, and the folder in them is invented.

## JSON output

`--json` prints the fields `root`, `bytes`, `files`, `folders`, `skipped_mounts`, `largest_folders` (`path`, `bytes`) and `unreadable` (`path`, `error`). Sizes are in bytes, and `-n` sets the length of `largest_folders`. Invalid bytes in names that are not UTF-8 are replaced by `�`.

## How it works

1. **Scan** (`src/scan.rs`): 4 to 16 threads, depending on the number of processors, take folders from a shared queue, read them and add the subfolders they find.
2. **Size**: It counts the space allocated on disk (`st_blocks × 512`) and not the apparent size of a file. The entries of the folders themselves count too, so the result is the same as that of `du -s`. On Windows it takes the allocated blocks of the file, and for compressed and sparse files the number of bytes that are really stored. Alternate data streams of a file are not counted.
3. **Repetitions**: A file with several hard links counts once, at the path that comes first in alphabetical order. The others appear with 0 bytes and the label `(hard link)`. A folder that is visible in two places, such as a bind mount, is scanned once.
4. **Outside the borders**: Symbolic links are not followed. Only the folder that you name on the command line may be a link itself. Other file systems are skipped, and their number is reported. On Windows junctions are not followed either, and a drive that is mounted in a folder counts as another file system.
5. **Errors**: Folders that cannot be read do not stop the scan. When you enter one, the reason is shown. Their number is on screen, and the paths and reasons of the first 10 are printed at the end of the program.
6. **Layout** (`src/treemap.rs`, `src/sunburst.rs`): The squarified treemap algorithm divides the area into boxes in proportion to the sizes. Neighbouring boxes share the value of their edge, so they do not overlap after rounding to cells.
7. **Shared logic**: Scan, navigation (`src/browser.rs`) and layout are the same in the terminal and in the window. The state of the window (`src/gui/model.rs`) is separate from the drawing and is tested without a window. Scanning, searching, filtering and reading files run in the background.
8. **File type** (`src/filetype.rs`): Only the ending of the name counts. The contents are not read.
9. **Files with the same contents** (`src/duplicates.rs`): This runs only when you ask for it. Among files of 1 MiB and more, those of equal size are read, first their first 16 KiB and then in full, and their 128 bit hashes are compared.
10. **Saved scan** (`src/snapshot.rs`): The scan is written to a binary file with paths, sizes and dates, without the contents of files. Every field is checked when it is opened, and a damaged file gives an error.
11. **Cleaning up** (`src/cleanup.rs`, `src/cleanup/protection.rs`, `src/trash.rs`): Rules look at the name of an entry, its folder and what is beside it, such as `Cargo.toml` beside `target`. A separate list of paths can never be moved: the system, the main folders of the account, keys and passwords, mail, messages, iCloud Drive, photo libraries, the data of programs and `.git`. The path is checked again right before the move. Entries go to the Trash through the system itself: the function that Finder uses on macOS, the shell on Windows and `gio trash` on Linux.
12. **AI assistants** (`src/mcp.rs`, `src/mcp/reports.rs`): The assistant starts `atlas-disk --mcp` itself and talks to it over standard input and output, no port is opened. There are two tools: `list_disks` and `disk_report` with the topics of `--show`. The last scan is kept in memory until the assistant closes the connection. After 45 seconds a long scan answers that it is still running, and the next call goes on. What the assistant reads, it sends to its own provider.

`packaging/package.sh` creates the package below `dist/`.

Checks during development: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`. For the window, `--features gui` is added to the last two.

## Limits

- On Windows a window that was started from a terminal closes together with that terminal.
- On macOS protected folders such as `~/Library` can appear among the unreadable ones if the terminal has no "Full Disk Access".
- A scan of the whole startup disk also meets folders that only the system may read. They are counted as unreadable.
- Other systems, accounts and Time Machine backups on external disks are recognised by the names of their folders.
- USB sticks have no Recycle Bin on Windows, so entries on them cannot be moved there. The program says so and leaves them where they are.
- Listing folders that are in iCloud and not on this computer can make macOS download these listings.
- Each copy (clone) on APFS or Btrfs counts in full, even if it shares blocks. Snapshots and files that were deleted but are still open are not visible, so the total can differ from `df`.
- The treemap in the terminal draws only one level of the open folder. Nesting, rings, colour modes and zooming exist only in the window. Small entries that do not fit into a cell have no box, but they are in the list.
- The area of the boxes is rounded to character cells, so the proportions are approximate. The list has the exact values.
- The whole tree is kept in memory. On Linux a scan of about 190 thousand files used 53 MiB, and millions of files need more in the same proportion.
- Folders whose path is longer than the system allows (4096 bytes on Linux, 1024 on macOS) count as unreadable.
- A key that is pressed at the moment the window size changes may only take effect with the next key, because of the `crossterm` library.
- A colour that you choose by hand is not saved, and the theme of the system applies again after a restart.
- While the window is open, the graphics driver may write its own cache (`~/.cache/mesa_shader_cache` on Linux). The program does not control this. In the terminal nothing is written.
- The dialogs for folders and files need a desktop portal on Linux.
- The search field is simple: the cursor is always at the end, text cannot be selected, and input methods for languages such as Chinese are not supported. At most 1000 matches are listed, the largest first.
- Entries smaller than 24 square pixels in the map, or about a thousandth of a full turn in the rings, are not drawn and their place stays empty. The rings show at most 5 levels, and a click goes deeper.
- Zooming works only between folders that are visible in the open drawing. A jump to a distant folder changes the view at once.
- The groups for cleaning up are a hint, based on names and places. Entries below 1 MiB are not listed, and entries that must stay only from 100 MiB.
- The space is free only after the Trash was emptied. The program does not empty it.
- An application goes without its settings and data in `~/Library`. On macOS an application that is running is refused, and some folders need "Full Disk Access" or belong to the system, so the move fails with a message.
- Moving is not possible in a saved scan, during a scan or with an active filter, because the list would not show everything that goes. The terminal only shows the list.
- On Linux the command `gio` is needed for the Trash. It comes with most desktops.
- The search for equal files skips files below 1 MiB. If APFS copies really share blocks, deleting one may free no space. Reading files that are still in the cloud can download them. After a change of the filter or a new scan the result is dropped and the search has to be started again.
- Only scans of the same folder can be compared. A file that was moved or renamed appears as deleted in one place and new in the other.
- A saved scan opens only on the kind of system that wrote it: Windows, or macOS and Linux.
- A saved scan is not encrypted and holds all file names. The age comes from the time of the last change (mtime), and dates are in UTC.
- The program uses the mouse in the terminal, so most terminals select text while `Shift` is held (`Fn` in Terminal of macOS, `Option` in iTerm2). Sizes are based on 1024 (KiB, MiB). Finder uses 1000, so its numbers look different.
- On a network drive that does not answer, the plain mode waits. `Ctrl-C` stops it.
