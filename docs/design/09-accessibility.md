# 09 — Accessibility

## Minimum standard

- WCAG AA contrast for text and essential UI.
- Primary flows are reachable by keyboard: `Ctrl+O`, arrow selection,
  `Ctrl+1…8` sections, `Ctrl+S`, `F2`, `Enter` reader, `Esc`.
- GPUI's default focus indication is used; a custom 2px ring is not yet drawn.
- Full Tab traversal of every custom row/rail control is partial in v3.0.0 and
  is disclosed rather than claimed complete.
- Errors are associated with their field; screen-reader announcement is limited
  by the GPUI accessibility tree.
- No action is conveyed by color alone.

## Keyboard path

Required manual walkthrough:

1. `Ctrl+O` choose library.
2. `Down` / `Up` move selection.
3. Click or Tab into a metadata field (Tab traversal is partial).
4. Edit a field.
5. `Ctrl+S` review.
6. Mouse or Tab through mode, backup, confirm.
7. Esc cancel; repeat and confirm.
8. Open settings with `F2` or `Ctrl+,`, change theme, close.
9. Open reader with `Enter`, navigate with arrows, close with Esc.

## Focus

- GPUI default focus indication; custom ring is deferred.
- Focus returns to the library root after the settings modal closes.
- Closing a dialog must not leave focus on a hidden element.
- Fields and the search input are focusable; list rows and the section rail are
  pointer targets with keyboard equivalents (`Up/Down`, `Ctrl+1…8`).

## Contrast

- Primary text on canvas: target ≥ 7:1.
- Muted text: ≥ 4.5:1.
- Disabled text may be lower but must remain readable.
- Accent is not used for body text.
- Error/success/warning always include icon or label.

## Screen reader

GPUI 0.2.2 does not expose a complete Windows accessibility tree. Document this
limitation in the About/diagnostics screen and in the decision log. Provide
accessible names and keyboard equivalents for controls we can expose.

## Hit areas

- Minimum 40×40 logical pixels.
- No overlapping hit areas.
- No coordinate arithmetic for routing clicks.

## Motion

- Respect reduced motion; use 0ms transitions.
- No flashing, no auto-playing animation.
- Reader page changes do not animate by default.

## Verification

- Keyboard-only run on Windows at 100% and 150% DPI.
- Contrast check with a color picker for the token pairs.
- Focus walkthrough with mouse disconnected.
- Manual review using `interaction-polish` and `usability-psychologist`.
