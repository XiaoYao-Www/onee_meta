---
name: desktop-native
description: Use when designing or reviewing native-feeling Windows desktop behavior in Onee Meta — windowing, focus, keyboard navigation, menus, scrolling, drag-and-drop, file dialogs, single-instance behavior, and "this feels like a web page" symptoms. Do not use its Electron/WebView architecture advice; this project is native GPUI.
---

# Desktop Native Conventions

Adapted from `yetone/native-feel-skill` (MIT), specifically
`references/06-native-conventions.md`. The upstream architecture file recommends
a WebView shell; **that recommendation does not apply to Onee Meta**, which is a
native Rust + GPUI application. Use this skill only for platform conventions.

## Non-negotiable behaviors

- Native window frame, native minimize/maximize/close, resize and restore.
- Remember window size, position, and maximized state per monitor.
- Settings open as a separate window; Reader opens as a separate window.
- `Alt+F4` closes the active window; `Esc` closes the active popover, cancels
  the current operation, or dismisses the dialog — never does nothing.
- Full keyboard navigation: Tab order, arrow keys in lists, type-ahead in the
  library, visible focus, logical return focus after dialogs.
- `Ctrl+,` opens Settings; `Ctrl+O` opens a library; `Ctrl+S` reviews changes.
- Native file pickers for opening libraries, importing plugins, choosing
  Calibre, and choosing an export destination.
- No web-style download bars, in-page toasts for destructive results, or
  hand-painted title bars.
- No `cursor: pointer` on ordinary list rows. Use a hand only for links and
  true web-like affordances.
- For operations under 200ms, show no spinner. 200ms–2s: status-bar spinner.
  Over 2s: determinate progress and Cancel.
- Empty states are terse: one icon, one sentence, one action.
- Destructive actions require a review step, not an `alert()`-style modal.

## Deliberate GPUI constraints

GPUI 0.2.2 does not expose the full native accessibility tree or native context
menus on Windows. Where a platform API is unavailable:

- Implement an in-app, keyboard-navigable command palette and context menu.
- Keep focus and shortcut behavior native-equivalent.
- Record the limitation and fallback in `docs/design/09-accessibility.md` and
  `docs/design/11-decision-log.md`.
- Never pretend a web-style overlay is a native dialog.

## Review checklist

Use the upstream 75-item audit as a reference, but mark WebView-only items as
not applicable. The highest-priority failures for this app are multiple
navigation systems, unstable selection, modal abuse, hidden destructive writes,
and keyboard dead ends.
