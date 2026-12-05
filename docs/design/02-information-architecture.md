# 02 — Information Architecture

## Window model

- **Library window**: primary window, 1280×840 default, 1040×680 minimum.
- **Settings**: in-window modal (600px wide) opened from the top bar or `F2`.
  ADR-0005 records why this is not a separate GPUI window.
- **Reader window**: 1100×800, separate GPUI window.
- Window size, position, and maximized state are stored in settings; restoration
  across monitors is deferred until the GPUI Windows DPI path is stable.

## Library window

```text
┌ TopBar 56 ────────────────────────────────────────────────┐
│ [資料夾 ▾] [搜尋…………………] [排序 ▾]       [檢視變更 (N)]  │
├──────────────────┬────────────────────────────────────────┤
│ Library 368      │ Detail workspace                       │
│ 篩選 chips       │ Header: cover 96×136, title, path,     │
│ 漫畫列 52h       │         reader / more actions          │
│                  │ ┌ Section rail 168 ┬ Form flex ──────┐ │
│                  │ │ 書籍資訊          │ fields          │ │
│                  │ │ 替代版本          │                 │ │
│                  │ │ 內容摘要          │                 │ │
│                  │ │ 角色與劇情        │                 │ │
│                  │ │ 內容屬性          │                 │ │
│                  │ │ 創作團隊          │                 │ │
│                  │ │ 出版資訊          │                 │ │
│                  │ │ Calibre           │                 │ │
│                  │ │ Activity          │                 │ │
│                  │ └───────────────────┴─────────────────┘ │
├──────────────────┴────────────────────────────────────────┤
│ StatusBar 32: N selected · M hidden · dirty · task · hints │
└───────────────────────────────────────────────────────────┘
```

### Top bar

- Library path button: opens native folder picker.
- Search field: filters title, series, path, tags; `Ctrl+F`.
- Sort menu: Manual, Filename, Issue, Date added.
- Review changes: primary action; disabled when no dirty edits.
- Command palette button: `Ctrl+K`.

### Library pane

- Header: library label, count, optional filter chips.
- Rows: cover 40×56, title, series + issue, page count, status marker.
- Selection rail on the left edge, not a full blue fill.
- Footer: `N selected · M hidden` and a rescan button.
- Dual-list mode: off, left/right, or top/bottom. Both lists render the same
  stable-ID order with independent scroll positions; selection is shared.
- Drag a row before another row, in either list, to reorder. A footer drop zone
  moves the dragged set to the end. Manual order is updated immediately.

### Detail workspace

- Empty state when no selection.
- Multi-selection: batch header `N books selected`, mixed-field controls.
- Header: cover, title, path breadcrumb, reader, reveal, overflow menu.
- Section rail: metadata groups plus Calibre and Activity.
- Form: two columns when width ≥ 1100; one column below.

### Status bar

- Selection count.
- Dirty state.
- Current task with cancel when applicable.
- Last error summary with "Details" action.
- Keyboard hint for the focused control, not a permanent shortcut dump.

## Settings window

Categories: General, Appearance, Files, Calibre, About.

- General: language, library defaults, image extensions, allowed files.
- Appearance: system/dark/light, density, reduced motion.
- Files: backup policy, conversion default, confirmation policy.
- Calibre: runtime path, status, plugin manager entry.
- About: version, licences, project links.

## Reader window

Toolbar: mode (single/double/scroll), zoom, page navigation, close.
Content is the only focusable canvas; keyboard shortcuts are documented in a
help popover.
