# 06 — Keyboard and Commands

## Global

| Shortcut | Command |
|---|---|
| `Ctrl+O` | Open library folder |
| `Ctrl+R` | Rescan library |
| `Ctrl+F` | Focus search |
| `Ctrl+K` | Command palette |
| `Ctrl+S` | Review changes |
| `Ctrl+Shift+C` | Convert selected to CBZ |
| `Ctrl+Z` | Undo last draft change / last metadata write |
| `Ctrl+,` | Settings |
| `F1` | Keyboard help |
| `Esc` | Close popover/dialog; clear search; clear selection |

## Library

| Shortcut | Command |
|---|---|
| `Up` / `Down` | Move active row |
| `Home` / `End` | First / last row |
| `Shift+Up` / `Shift+Down` | Extend selection |
| `Ctrl+A` | Select all visible |
| `Enter` | Open reader |
| `Space` | Toggle selection |
| `Delete` | Remove from current view (never deletes files) |

## Metadata form

| Shortcut | Command |
|---|---|
| `Tab` / `Shift+Tab` | Next / previous field |
| `Ctrl+Enter` | Review changes |
| `Ctrl+Z` | Undo draft field change |
| `Esc` | Leave field, return to section rail |
| `Alt+Up/Down` | Previous / next section |

## Review dialog

| Shortcut | Command |
|---|---|
| `Enter` | Confirm (unless conversion acknowledgement missing) |
| `Esc` | Cancel |
| `Tab` | Cycle mode selector, backup, acknowledgement, actions |

## Reader

| Shortcut | Command |
|---|---|
| `Left` / `Right` | Previous / next page |
| `Up` / `Down` | Previous / next page (single/double), scroll (scroll mode) |
| `PageUp` / `PageDown` | Previous / next page |
| `Home` / `End` | First / last page |
| `+` / `-` | Zoom in / out |
| `0` | Reset zoom |
| `F` | Toggle fit width / fit page |
| `Esc` | Close reader |

## Command enablement

- `Review changes`: requires ≥1 selected book and ≥1 dirty field or pending
  mode.
- `Convert to CBZ`: requires ≥1 selected book and explicit confirmation.
- `Undo write`: only after a successful metadata-only write.
- `Open reader`: exactly one selected book.
- `Calibre search`: requires a configured runtime and a query.
- Disabled commands stay visible in the palette with the reason in the
  description.

## Rules

- No command exists only as a button; every primary action has a shortcut.
- Shortcuts are defined once in `ui/keymap.rs`.
- Text fields never swallow global shortcuts.
- No coordinate-based hit testing for tabs or commands.
