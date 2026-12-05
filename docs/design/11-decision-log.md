# 11 — Decision Log

## ADR-0001 — Native GPUI, no web shell

Status: accepted.

Use Rust + GPUI, not Electron/Tauri/Qt. The application is native, and the
existing portable core is reused. No WebView architecture advice applies.

## ADR-0002 — Stable selection by ComicId

Status: accepted.

Selection is a set of stable comic IDs, not row indices. Sorting, filtering,
and rescanning must not silently retarget selection. This replaces the v2
row-index model.

## ADR-0003 — Metadata-only write is the default

Status: accepted.

The v2 "save" path implicitly deleted source folders/archives and converted
them to CBZ. v3 separates `write_metadata_in_place` from `convert_to_cbz`.
Conversion is explicit, warned, and cannot be undone.

## ADR-0004 — Review before write

Status: accepted.

No file is written until a `WritePlan` is shown in the Review Changes dialog.
The dialog lists affected books, field diffs, warnings, mode, and backup policy.

## ADR-0005 — Reader window; Settings modal

Status: amended 2026-12-05.

Reader opens as a separate GPUI window. Settings is an in-window modal because
a child GPUI window on Windows 0.2.2 rendered an empty surface in this build.
The modal keeps the same categories, Apply/Cancel behaviour, and keyboard entry
(`F2` or `Ctrl+,`) without showing a blank window. Revisit when GPUI child
windows render reliably.

## ADR-0006 — Design docs are canonical

Status: accepted.

`docs/design/` is the source of truth for tokens, components, interaction, and
copy. A code change that alters a designed behavior must update the matching
document in the same change.

## ADR-0007 — Skills are curated, not auto-installed

Status: accepted.

Design skills are copied into `.dsh/skills` from pinned sources after review.
No `npx` installer or unreviewed script is executed. Licences and source
commits are recorded in `12-skill-sources.md`.

## ADR-0008 — No coordinate-based hit testing

Status: accepted.

Tabs, segmented controls, and list actions use real elements with stable IDs.
No arithmetic on pointer x/y to infer a target.

## ADR-0009 — Settings path fields use drafts

Status: accepted.

Path-like settings are validated and committed with Apply/Cancel. Appearance
toggles may apply immediately. No JSON write on every keystroke.

## ADR-0010 — GPUI accessibility limitation is disclosed

Status: accepted.

GPUI 0.2.2 lacks a complete Windows accessibility tree. We provide keyboard
navigation, focus, labels, and contrast, and disclose the remaining limitation
rather than claiming full screen-reader support.

## ADR-0011 — In-place metadata is the default write

Status: accepted.

v2 always converted folders and archives to `.cbz`. v3 writes `ComicInfo.xml`
in place and only converts when the user selects Convert in Review and
acknowledges the destructive warning. This is a deliberate operation-logic
change, not a missing feature.

## ADR-0013 — Dual-list views are retained for drag sorting

Status: accepted 2026-12-05.

The earlier v3 information architecture replaced the second list with a single
pane. That lost a real workflow: with two views of the same manual order, the
user can keep one view at the top and another at the bottom and drag an item to
the top without a long scroll. v3.0.3 restores Off/Left-Right/Top-Bottom dual
views. Both views share the same stable-ID order and selection; drop before a
row or onto the end zone.

## ADR-0012 — Calibre plugin manager is deferred

Status: accepted for v3.0.0; follow-up required.

Metadata search and native Calibre launch are available. The v2 plugin
list/enable/import/remove UI is not restored yet because the redesign prioritised
safe writes and the library/editor flow. The gap is recorded in `CHANGELOG.md`
and must not be described as feature-complete parity.
