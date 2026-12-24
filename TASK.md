# atlas-disk

Diskte yer kaplayanları görsel gösterir (küçük GrandPerspective).

## Requirements

- Scan a directory in parallel and show a `ratatui` treemap with a sorted list, and move into and out of folders.
- Use allocated size rather than apparent size, count hard links once, do not follow symlinks, and stay on one file system by default.
- Show progress during the scan; count and report unreadable folders instead of failing.
- A plain mode prints the largest folders. The program is read-only: it never deletes anything.
- Test the treemap layout separately: areas are proportional, nothing overlaps, and tiny terminals do not panic.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
