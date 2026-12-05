# 05 — Interaction Specification

## Selection

- Click: select one book.
- Ctrl+Click: toggle one book.
- Shift+Click: select a range from the anchor.
- Ctrl+A: select all visible books.
- Esc: clear selection if the library has focus; otherwise close the active
  popover/dialog.
- Selection is stored by `ComicId`, not row index.
- Sorting and filtering preserve selection. Hidden selected books remain
  selected and are counted in the status bar.

## Library list

- Up/Down: move active row.
- Home/End: first/last.
- Shift+Up/Down: extend selection.
- Type-ahead: jump to the first title matching the typed prefix.
- Double-click: open Reader.
- Right-click: context menu with Open reader, Reveal in Explorer, Convert to
  CBZ, Copy path.
- Drag reorder is available in either list. Dropping before a row inserts the
  dragged set there; the footer drop zone appends it. Reordering switches the
  sort to Manual and persists that choice.
- Dropping files onto the window imports them as a library scan source only
  after a confirmation.

## Editing

- Selecting a book loads its metadata into the form.
- Editing a field creates a draft; nothing is written automatically.
- Multi-selection: fields start in `Keep`; different values show `Mixed`.
- Clear and Keep are explicit actions.
- `Ctrl+Z` undoes the most recent draft change while the form has focus.
- Validation runs on blur and before review; errors focus the first invalid
  field.
- Closing the library window with dirty drafts asks: `放棄未儲存的變更？`.

## Search and sort

- Search is debounced 120ms and filters title, series, path, and tags.
- Search does not clear selection.
- Esc in the search field clears the query, then returns focus to the list.
- Sort menu is a popover, not a cycle button.
- Manual sort is the only mode where drag reorder is enabled.

## Write flow

1. `Ctrl+S` or `檢視變更` builds a `WritePlan`.
2. No file is touched until the user confirms.
3. Review dialog shows affected books, field diff, warnings, and mode.
4. Default mode: metadata only.
5. Conversion mode: explicit, red warning, acknowledgement required.
6. Write runs in the background with status-bar progress and Cancel.
7. Result panel shows success/failure per book; failures can be retried.
8. Metadata-only writes can be undone from the result panel.

## Calibre

- Query fields are prefilled from Title and Writer when a single book is
  selected.
- Search is explicit; no keystroke-triggered network calls.
- Results are shown as cards with per-field checkboxes.
- `套用選取欄位` applies only checked fields.
- v3.0.0 ships metadata search and native Calibre launch. The plugin-manager
  dialog (list, enable/disable, import, remove) is deferred; see ADR-0012.
- No result, no runtime, no plugins, and search error have distinct states.

## Reader

- Separate window.
- Single/double/scroll modes.
- Zoom: Fit width, Fit page, 100%, +/-, reset.
- Page navigation: Left/Right, Up/Down, PageUp/PageDown, Home/End.
- Esc closes the reader.
- Lazy page loading: current page + adjacent prefetch; no whole-archive
  extraction in scroll mode.

## Settings

- In-window modal over the library; `F2` or `Ctrl+,` opens it.
- Appearance changes apply immediately; path-like fields use Apply/Cancel.
- Invalid paths are normalized where safe (leading `.` on extensions) and saved
  only when Apply is pressed.
- Esc or Close returns focus to the library.

## Status and errors

- Under 200ms: no indicator.
- 200ms–2s: status-bar spinner.
- Over 2s: determinate progress and Cancel.
- Errors appear inline when attached to a field, in the status bar when
  recoverable, and in a blocking dialog only when the next action requires a
  decision.
- Error copy: what happened, why, next action. No vague "發生錯誤".
