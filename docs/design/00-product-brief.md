# 00 — Product Brief

## Product

Onee Meta is a Windows desktop editor for a local manga library. It reads and
writes `ComicInfo.xml`, can search Calibre metadata plugins, and includes a
reader. The primary user is an individual managing hundreds to thousands of
files, often with inconsistent naming and metadata.

## Job to be done

> Help me find the books that need attention, make consistent metadata changes
> across many books, and write those changes without losing or corrupting files.

## Success

- First-time path: choose library → select a book → edit → review → write.
- A user can tell what is selected, what is mixed, what is dirty, and what will
  change before writing.
- No destructive conversion happens implicitly.
- Keyboard and mouse are both first-class.
- The interface feels like a native Windows application, not a web dashboard.

## Non-goals for v3

- Reworking the portable Calibre integration itself.
- Bundling third-party Calibre plugins.
- Auto-updating the application.
- Linux/Android shells (platform boundary remains).
- Changing the ComicInfo schema or the on-disk settings location.

## Design constraints

- Rust + GPUI, Windows first.
- Preserve v2 settings and ComicInfo compatibility.
- Design documentation is the source of truth.
- No data-loss path without explicit review and backup policy.
