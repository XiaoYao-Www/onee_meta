# Changelog

## 3.0.3 — Restore dual-list drag sorting

- Restored the original dual-list workflow: Off, Left/Right, and Top/Bottom.
  Both lists render the same stable-ID order with independent scrolling.
- Dragging a row onto another row in either list moves the dragged selection
  before the target; the footer drop zone moves it to the end.
- Reordering switches to Manual sort, updates the manual order immediately, and
  highlights the drop target.
- Multi-row drag uses the current selection, matching the original workflow.
- Added a reorder unit test covering move-before, move-to-end, and Manual sort
  persistence.

## 3.0.2 — Multiline summaries and correct Review diffs

- Summary, Notes and Review fields are now true multiline editors: Enter inserts
  a line break, Up/Down move between lines, Home/End work per line, and paste
  preserves line breaks.
- **Fixed Review over-reporting**: single-book editing used to send all 40
  schema fields to Review even when only one field changed. Review now shows and
  writes only fields whose value differs from the selected book.
- Enter in a single-line field is consumed instead of opening the Reader;
  Up/Down in a focused field no longer changes the library selection.
- Multi-select choice labels no longer expose the raw `{保留}` token.
- Added a unit test for multiline line ranges.

## 3.0.1 — Fix DPI content/viewport mismatch

- Fixed the root layout dividing GPUI's already-logical viewport by the monitor scale factor again, which painted a 1280×840 window at 853×560 and left empty space at the right and bottom at 150% DPI.
- The library, top bar, status bar, dialogs, and reader now use the viewport reported by GPUI without a second scaling step.
- Added keyboard Up/Down selection and `Ctrl+1…8` section switching on the branch.
- Updated accessibility documentation to disclose partial Tab traversal and missing custom focus ring.

## 3.0.0 — Redesigned Windows desktop experience

- Replaced the tabbed dual-list shell with a single library pane, a stable-ID selection model, and a detail workspace with a section rail.
- Added Review before write. The default mode updates `ComicInfo.xml` in place; folder/archive to CBZ conversion is explicit, warned, and separately acknowledged.
- Added atomic archive/folder writes, in-memory undo, and optional `.onee-meta/backups` metadata snapshots.
- Added a strict distinction between single-value editing, multi-book “keep original value”, and clear; untouched fields are never written.
- Rebuilt the reader as a separate window with single, double, and scroll modes and lazy page extraction.
- Added the v3 settings schema and migration: theme, density, last library, window state, sort, backup/confirm/conversion defaults, reader preferences, and unknown-key retention.
- Added an in-window Settings modal (`F2` / `Ctrl+,`) covering appearance, language, write policy, file extensions, and Calibre path. A separate Settings child window is deferred because GPUI 0.2.2 rendered an empty surface.
- Added canonical design documentation under `docs/design/` and six reviewed design skills under `.dsh/skills/`.
- Removed coordinate-based hit testing and the old `windows.rs` monolith.

### Known limitations

- GPUI 0.2.2 does not expose a complete Windows accessibility tree; keyboard/focus support and limitations are documented in `docs/design/09-accessibility.md`.
- The Calibre plugin manager UI from v2 is not yet restored; metadata search and native Calibre launch remain available.
- Calibre portable runtime is not bundled in the release ZIP by default; `scripts/fetch-calibre.ps1` prepares it when needed.

## 2.0.0 — Rust / GPUI feature-equivalent Windows release

- Rebuilt the Windows desktop application with Rust and GPUI while retaining the original PySide6 sources as the behavioural reference.
- Ported the full ComicInfo field set, collapsible editor sections, batch selection, placeholders, sorting, dual-list layout, settings, translations, About page and status bar.
- Ported folder and `.zip`/`.cbz` scanning, first-page previews, ComicInfo.xml read/write, and the original folder/archive-to-CBZ write flow.
- Added the single-page, double-page and continuous-scroll comic reader.
- Replaced the old Calibre sidecar with a Calibre integration layer: bundled portable runtime discovery, metadata-plugin listing, enable/disable, ZIP import, removal, multi-plugin metadata search, and native Calibre settings launch.
- Preserved `assets/app_setting.json` compatibility and added translation-source loading so existing language selections continue to work.
- Added Windows x64 portable ZIP packaging with an optional bundled Calibre runtime.
- Kept the domain, XML, scanning, placeholder and Calibre code independent of GPUI for future Linux and Android shells.

### Migration status

The Python/PySide6 implementation remains in the repository as a reference. The Rust implementation is the release application.

## 0.2.0 — Rust / GPUI Windows foundation

- Rebuilt the Windows desktop shell with Rust and GPUI.
- Moved the ComicInfo model, XML serialization, library scanning, and batch-write boundary into a portable Rust core.
- Added a platform-service boundary for future Linux and Android native integrations.
- Added reproducible Cargo builds, tests, and a tag-triggered Windows release workflow.
