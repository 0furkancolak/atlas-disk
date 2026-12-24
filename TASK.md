# atlas-disk

Diskte yer kaplayanları görsel gösterir (küçük GrandPerspective).

## Requirements

- Scan a directory in parallel and show a `ratatui` treemap with a sorted list, and move into and out of folders.
- Use allocated size rather than apparent size, count hard links once, do not follow symlinks, and stay on one file system by default.
- Show progress during the scan; count and report unreadable folders instead of failing.
- A plain mode prints the largest folders. The program is read-only: it never deletes anything.
- Test the treemap layout separately: areas are proportional, nothing overlaps, and tiny terminals do not panic.
- An optional GPUI window (`--gui`, Cargo feature `gui`, off by default) that shares its logic with the terminal:
  - a nested treemap with path and size under the mouse, click to open, a way back up, a path bar and a sorted list;
  - scan progress and cancelling, scanning again, search by name and choosing a folder;
  - "Show in Finder" (the file manager on Linux), light and dark appearance, keyboard use;
  - the look of a modern desktop application: toolbar, cards, icons, tooltips, and designed empty, loading and error states.
- `--json` prints the result for other programs, and `r` scans again in the terminal.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
