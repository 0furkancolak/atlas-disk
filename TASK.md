# atlas-disk

Diskte yer kaplayanları görsel gösterir (küçük GrandPerspective).

## Requirements

- Scan a directory in parallel and show a `ratatui` treemap with a sorted list, and move into and out of folders.
- Use allocated size rather than apparent size, count hard links once, do not follow symlinks, and stay on one file system by default.
- Show progress during the scan; count and report unreadable folders instead of failing.
- A plain mode prints the largest folders. The program is read-only: it never deletes anything.
- Test the treemap layout separately: areas are proportional, nothing overlaps, and tiny terminals do not panic.
- An optional GPUI window (`--gui`, Cargo feature `gui`, off by default) that shares its logic with the terminal:
  - a sunburst and a nested treemap, with a smooth zoom from folder to folder, with path and size under the mouse, click to open, a way back up, a path bar and a sorted list;
  - scan progress and cancelling, scanning again, search by name and choosing a folder;
  - "Show in Finder" (the file manager on Linux), light and dark appearance, keyboard use;
  - the look of a sea chart: the drawing fills the window, translucent panels float above it, and empty, loading and error states are designed;
  - colours by file type, by age or by depth, with an explanation.
- `--json` prints the result for other programs, and `r` scans again in the terminal.
- Totals by file type, the largest files of the whole scan, and the largest files that nobody changed for a year.
- A filter by size, age and type that applies to every view and output.
- Save a scan to a file, open it again, and compare a scan with a saved one to see what grew.
- Find files with the same contents on request: compare sizes first, then hashes.
- List folders that programs can create again, such as `node_modules`, `target` and caches. This is only a hint.
- `--csv` prints every entry as a table.
- Search and mouse use in the terminal.
- Ready to publish: licence, logo, packages for macOS and Linux, an English README and a changelog. The app from the macOS package lets the user choose a folder instead of scanning the disk at once.
- Files are written only on request, only to the path that the user names, and never over an existing file.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
