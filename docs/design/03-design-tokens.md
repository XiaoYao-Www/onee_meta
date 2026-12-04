# 03 — Design Tokens

This file is the canonical visual token table. Code lives in
`src-rust/ui/theme.rs`; values must match this table. Do not introduce a raw
color, radius, spacing, or font size outside `theme.rs`.

## Color

| Token | Hex | Use |
|---|---|---|
| `canvas` | `#121316` | window background |
| `surface` | `#191A1D` | library pane, workspace |
| `surface-raised` | `#202126` | popovers, dialogs, selected field |
| `surface-hover` | `#27282D` | hover on rows and controls |
| `surface-pressed` | `#2E2F35` | pressed controls |
| `border` | `#2C2D33` | structural dividers |
| `border-strong` | `#3A3B42` | focused surfaces and dividers |
| `text` | `#F1EEE7` | primary text |
| `text-muted` | `#ABA69C` | metadata and secondary labels |
| `text-faint` | `#7D7971` | disabled, placeholders |
| `accent` | `#C74335` | selection rail, primary action, dirty marker |
| `accent-hover` | `#D95747` | primary hover |
| `accent-pressed` | `#A9362B` | primary pressed |
| `danger` | `#E05A4F` | destructive action, error |
| `success` | `#74B98A` | success marker |
| `warning` | `#D8A657` | warning marker |
| `focus` | system accent | focus ring; fallback `#66B2FF` |
| `overlay` | `#00000099` | dialog scrim only |

### Light theme

`ThemeMode::Light` uses the same roles with warm paper surfaces:

| Token | Hex |
|---|---|
| `canvas` | `#F4F1EA` |
| `surface` | `#FAF8F3` |
| `surface-raised` | `#FFFFFF` |
| `surface-hover` | `#EAE5DB` |
| `surface-pressed` | `#E0D9CC` |
| `border` | `#D8D1C4` |
| `border-strong` | `#BDB4A4` |
| `text` | `#1C1B18` |
| `text-muted` | `#625D54` |
| `text-faint` | `#8B8478` |
| `accent` | `#A9362B` |
| `accent-hover` | `#C74335` |
| `accent-pressed` | `#8D2A22` |
| `danger` | `#B83A32` |
| `success` | `#2F7D4D` |
| `warning` | `#8A5A12` |
| `focus` | `#0A64C8` |
| `overlay` | `#00000066` |

Rules:

- Never use pure black or pure white.
- Accent is for one thing at a time: primary action or selection.
- Error must also have an icon or text, never color alone.
- Covers may contain any color; chrome must not compete.

## Typography

System font: `Segoe UI Variable Text` with `Segoe UI` fallback.

| Token | Size / line | Weight | Use |
|---|---|---|---|
| `caption` | 11 / 16 | 400 | status, metadata |
| `meta` | 12 / 18 | 400 | secondary row text |
| `body` | 13 / 20 | 400 | form values, paragraphs |
| `control` | 13 / 20 | 500 | buttons, tabs |
| `label` | 12 / 18 | 500 | form labels |
| `section` | 16 / 24 | 600 | section titles |
| `page-title` | 20 / 28 | 600 | selected book title |
| `display` | 24 / 32 | 600 | empty-state title, review title |

- Use tabular figures for counts, pages, progress, years.
- Body line length 55–75 characters.
- No all-caps labels; no decorative eyebrow text.

## Spacing

`4, 8, 12, 16, 24, 32, 48`.

- Control inner padding: 8×12.
- Row padding: 8×12.
- Form row gap: 8.
- Section gap: 24.
- Pane padding: 16.

## Shape

| Token | Value | Use |
|---|---|---|
| `radius-sm` | 4 | inputs, rows, tags |
| `radius-md` | 6 | buttons |
| `radius-lg` | 8 | panels, popovers |
| `radius-dialog` | 12 | dialogs |
| `border` | 1px | structural |

No pill-shaped buttons except explicit chips/tags.

## Size

| Token | Value |
|---|---|
| `topbar` | 56 |
| `statusbar` | 32 |
| `library-pane` | 368 (320–440) |
| `library-row` | 52 |
| `section-rail` | 168 |
| `control` | 32 |
| `primary-control` | 36 |
| `hit-min` | 40 |
| `cover-thumb` | 40×56 |
| `cover-detail` | 96×136 |
| `dialog` | 720×640 |

## Motion

| Token | Value |
|---|---|
| `motion-fast` | 90ms |
| `motion-state` | 140ms |
| `motion-dialog` | 180ms |
| easing | `cubic-bezier(0.2, 0, 0, 1)` |

- Animate opacity, transform, and color only.
- Reduced motion: 0ms.
- No page transitions, no first-paint entrance animation.

## Elevation

- Panes and forms: borders only.
- Popover/dialog: `0 8px 24px #00000059` plus 1px border.
- No shadows on list rows, buttons, or metadata cards.
