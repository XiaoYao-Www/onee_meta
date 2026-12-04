# 09 — Accessibility

## Minimum standard

- WCAG AA contrast for text and essential UI.
- Every primary flow works with keyboard only.
- Focus is always visible and never trapped.
- Errors are associated with their field and announced by focus movement.
- No action is conveyed by color alone.

## Keyboard path

Required manual walkthrough:

1. `Ctrl+O` choose library.
2. Arrow to a comic.
3. Tab into metadata fields.
4. Edit a field.
5. `Ctrl+S` review.
6. Tab through mode, backup, confirm.
7. Esc cancel; repeat and confirm.
8. Open settings with `Ctrl+,`, change theme, close.
9. Open reader, navigate, close.

## Focus

- 2px focus ring using system accent.
- Focus returns to the trigger after popover/dialog close.
- Closing a dialog must not leave focus on a hidden element.
- Section rail, library rows, and fields are tab stops.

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
