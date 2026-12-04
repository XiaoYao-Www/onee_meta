---
name: onee-meta-design
description: Project-specific design contract for Onee Meta v3. Use before changing any GPUI screen, component, token, keyboard flow, or write operation. Enforces docs/design as the source of truth, safe metadata writes, stable selection, and the approved Ink & Seal direction.
---

# Onee Meta Design Contract

## Source of truth

`docs/design/` is canonical. If code and docs disagree, stop and update the
document first (or record why the document is being changed). Every UI change
must name the design-doc section it implements.

Key documents:

- `02-information-architecture.md`
- `03-design-tokens.md`
- `04-component-spec.md`
- `05-interaction-spec.md`
- `06-keyboard-and-commands.md`
- `07-state-and-error-matrix.md`
- `11-decision-log.md`

## Non-negotiables

- Selection is by stable `ComicId`, never row index. Sorting/filtering must not
  silently clear or retarget selection.
- Metadata editing has explicit `Keep`, `Clear`, and `Value` states. Never show
  raw `{keep}` or `{保留}` in a field.
- No file is written until the user reviews a `WritePlan`.
- Metadata-only writes are the default. Converting folders/archives to CBZ is
  an explicit, warned action.
- No destructive operation without a visible impact summary and backup policy.
- No duplicate navigation. One top-level navigation model.
- No hardcoded colors, spacing, radii, or font sizes outside `ui/theme.rs`.
- No coordinate arithmetic for hit testing, tab selection, or layout.
- Settings are explicit: no persistence on every keystroke for path-like fields.
- Every screen defines empty, loading, error, disabled, and mixed states.
- Errors say what happened, why, and the next action. They do not apologize.

## Visual identity

Ink & Seal: graphite canvas, warm paper text, seal-red accent, system font,
covers as the only high-chroma content. No generic card grid, no blue SaaS
selection, no glassmorphism.

## Before implementation

1. Load `ui-designer`, `usability-psychologist`, `interaction-polish`,
   `desktop-native`, and `visual-direction`.
2. Read the relevant design docs.
3. Write a short impact note: screens, states, commands, data flow, tests.
4. Only then edit code.

## After implementation

1. Run the interaction-polish review against the changed screen.
2. Run the usability checklist: keyboard-only, focus, error recovery.
3. Capture the required 100/125/150% DPI screenshots.
4. Update `docs/design/` and `CHANGELOG.md`.
5. Run `cargo fmt --check`, `cargo test --locked`, `cargo clippy --all-targets`.
