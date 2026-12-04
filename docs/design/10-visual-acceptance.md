# 10 — Visual Acceptance

## Required viewports

| Viewport | What to verify |
|---|---|
| 1040×680 | no clipped labels, form usable, panes resizable |
| 1280×840 | default composition, cover/title hierarchy |
| 1600×1000 | whitespace is intentional, form columns not stretched |

## Required scaling

- 100%
- 125%
- 150%

Check: text clipping, focus ring, hit targets, icons, scrollbars, dialog
centering, and native title bar.

## Screens

1. Empty library.
2. Library with 20+ books, one selected, clean.
3. Library with multi-selection and mixed fields.
4. Metadata form with dirty fields and one validation error.
5. Review Changes dialog, metadata mode.
6. Review Changes dialog, conversion warning.
7. Calibre results.
8. Settings / Appearance.
9. Reader single page.
10. Reader scroll mode.

## Pass criteria

- No horizontal scrollbar at minimum width.
- No label overlaps a field or another label.
- No blue full-row selection or generic card stack.
- No `{keep}`/`{保留}` visible.
- No duplicate navigation.
- Focus ring visible on every interactive element.
- Cover is the strongest visual element in the detail header.
- The primary action is unambiguous and not repeated.
- Destructive conversion is visibly different from metadata write.
- Empty states are one sentence plus one action.
- Status bar does not overflow.

## Artifacts

Store screenshots under `docs/design/screenshots/` with names:

```text
library-1280x840-100.png
library-multi-1280x840-150.png
review-metadata.png
review-convert.png
calibre-results.png
settings-appearance.png
reader-single.png
```

Screenshots are evidence, not source of truth. The `.md` specs remain canonical.
