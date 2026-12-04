# 01 — Design Principles

1. **Decision support over decoration.**
   The screen exists to help a user decide what to edit and write. Remove
   decoration that does not carry state or structure.

2. **Stable context.**
   Selection, active book, scroll position, and unsaved drafts survive sorting,
   filtering, rescanning, and opening secondary windows.

3. **Progressive disclosure.**
   The library list shows the minimum needed to identify a book. The detail
   workspace reveals form sections on demand. Advanced Calibre and plugin
   management are not on the primary path.

4. **States are specifications.**
   Every screen defines normal, loading, empty, error, disabled, selected,
   mixed, and dirty states.

5. **One navigation model.**
   No duplicate tabs and side navigation. The top bar owns global actions; the
   library owns navigation; the workspace owns the selected book.

6. **Destructive actions are explicit.**
   Writing metadata and converting files are different commands. Conversion
   is warned and never the default.

7. **Native first.**
   Native title bar, native file dialogs, native window behavior, system font,
   visible focus, keyboard reachability, no web-only idioms.

8. **Quiet chrome, loud content.**
   Covers and book titles carry visual weight. Chrome uses structural lines and
   restrained surfaces.

## Anti-patterns

- Full-row blue selection and blue primary buttons on near-black.
- A card around every form section.
- `{keep}` as user-facing text.
- Loading overlays for work that can run in the status bar.
- A hidden conversion step inside "Save".
- Settings saved on every keystroke.
- Coordinate-based hit testing.
