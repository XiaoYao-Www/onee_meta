# 04 — Component Specification

Every component must be implemented in `src-rust/ui/components/` and must use
`theme.rs` tokens. States are part of the component, not added per screen.

## Button

- Variants: primary, secondary, ghost, danger.
- Height 32; primary 36 when it is the screen's main action.
- Hit area at least 40×40 via padding or an extended hit region.
- States: default, hover, focus-visible, pressed, disabled, loading.
- Loading keeps the label width stable and shows a small spinner.
- Destructive buttons are never the default focus.

## IconButton

- 32×32 paint, 40×40 hit area.
- One SVG family, 1.5px stroke, tinted by text color.
- Tooltip after 500ms; accessible label required.
- No emoji as an icon.

## TextField

- Height 32, radius 4, 1px border.
- States: default, hover, focus, disabled, error, read-only.
- Label above the field, not a placeholder-only label.
- Inline error text below, one line, `danger` color plus icon.
- Supports IME, selection, clipboard, and tab traversal.

## TextArea

- Height 96 minimum, 3–8 lines.
- Same border/focus/error rules as TextField.
- Scrolls internally only when content exceeds the maximum height.

## MixedField

- Used for multi-selection.
- Shows `Mixed` badge when underlying values differ.
- Explicit actions: `Keep`, `Clear`, `Set value`.
- Never displays `{keep}` or `{保留}` as text.
- Typing switches the draft to `Value`; `Clear` is a separate button.

## LibraryRow

- Height 52, padding 8×12, 1px bottom divider.
- Cover 40×56, radius 4, 1px image outline.
- Primary line: title. Secondary line: series + issue.
- Right side: page count and status marker.
- Selection: 2px accent rail at left plus subtle surface tint; not full blue.
- States: default, hover, selected, focused, dirty, error, missing metadata.
- No hand cursor.

## SectionRail

- Width 168.
- Groups: 書籍資訊, 替代版本, 內容摘要, 角色與劇情, 內容屬性, 創作團隊,
  出版資訊, Calibre, Activity.
- Active item has a 2px accent rail and raised surface; focus ring visible.
- Keyboard: Up/Down moves, Enter activates.

## MetadataForm

- Two columns at workspace width ≥ 1100, one column below.
- Label width 112, field flex.
- Row gap 8, section gap 24.
- Dirty marker is a 6px accent dot plus "未儲存" tooltip, not color alone.
- Validation messages inline, under the field.
- Multiline fields (Summary, Notes, Review) use a true multi-row editor, minimum
  104px high, grow with content, preserve line breaks, and bind Enter to a
  newline instead of the Reader.

## ReviewChangesDialog

- 720×640, modal only because it is a destructive confirmation.
- Header: `檢視變更`.
- Summary: N books, X fields changed, Y warnings.
- Mode selector: `只更新中繼資料` (default), `轉換為 CBZ` (explicit).
- Per-book diff list with before/after.
- Footer: Cancel, `寫入 N 本` primary.
- Conversion selected turns the primary button danger and requires a checkbox
  acknowledging deletion of source folders/archives.

## CommandPalette

- 560×420 anchored dialog.
- Fuzzy search over command labels and shortcuts.
- Keyboard: Up/Down, Enter, Esc.
- Disabled commands are shown but not selectable.

## StatusBar

- 32px height.
- Shows selection count, dirty status, task progress, last error summary.
- Progress has Cancel for long tasks.
- No permanent wall of keyboard shortcuts.

## Dialog / Popover

- Dialog only for confirmations and reviews.
- Popover for menus, sort, filters, field actions.
- Scrim only for modal dialogs; popovers have no scrim.
- Esc closes; focus returns to the trigger.

## EmptyState

- One small icon, one sentence, one action.
- No decorative illustration.
- Examples: no library, no results, no book selected, no Calibre results.
