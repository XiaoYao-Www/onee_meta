---
name: interaction-polish
description: Use when designing or reviewing desktop interaction details in Onee Meta or another GPUI interface — hit areas, focus, pressed/hover states, density, motion, optical alignment, icons, and micro-interaction feedback. Applies to component work and "feels off" UI reviews.
---

# Interaction Polish (GPUI desktop)

This is the GPUI desktop adaptation of `make-interfaces-feel-better` (MIT) and
`creative-coder` (MIT). Read the source references only for the generic
principles; the rules below override web-specific advice.

## Review order

1. Primary user path, then the highest-traffic secondary paths.
2. Every state: default, hover, focus-visible, pressed, selected, disabled,
   loading, empty, error.
3. Density at 100%, 125%, 150% display scaling.
4. Keyboard-only operation and reduced motion.

## GPUI rules

- Interactive rows use a subtle hover background, **not** a hand cursor. GPUI
  pointer cursors are allowed only for genuinely web-like affordances; native
  desktop lists keep the arrow cursor.
- Minimum hit area is 40×40 logical px in dense desktop UI. A visually smaller
  icon may extend its hit area without enlarging its paint bounds.
- Every focused control needs a visible 2px focus ring using the system accent
  color. Focus must not be conveyed by color alone.
- Buttons need a distinct pressed state. Do not rely on hover alone.
- Use one icon family, one stroke weight, and `currentColor`-equivalent tinting.
  Do not mix glyphs from different visual languages.
- Animate only state feedback (90–180ms, ease-out). No page transitions, no
  entrance animation on first paint, no decorative movement.
- Numbers that update (counts, pages, progress) must not shift layout; reserve
  fixed-width space.
- Prefer structural borders and one consistent surface hierarchy over shadows.
  Shadows only for dialogs and anchored popovers.
- Never use a modal overlay for a loading state that can live in the status bar.
- Destructive controls are visually distinct but never the default focus.

## Anti-patterns to reject

- Uniform hover treatment on every control.
- Rounded cards nested in rounded cards with identical radii.
- A backdrop-blur modal for ordinary confirmation.
- Toast notifications for errors that need a next action.
- Animating every list row or every keystroke.
- Using color alone to show dirty, error, or selection.
- Invisible hit targets, coordinate-based tab switching, or overlapping hitboxes.

## Required output for a review

State the scope and evidence inspected, then list findings with severity,
location, before, after, and why. Finish with verification and a verdict:
`Block`, `Needs changes`, or `Approve`. Do not claim a state was reviewed if it
was not exercised.
