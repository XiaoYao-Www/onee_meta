# Third-party notices

## Calibre

Release builds may bundle a portable copy of Calibre, downloaded by
`scripts/fetch-calibre.ps1`.

- Project: https://calibre-ebook.com/
- Source: https://github.com/kovidgoyal/calibre
- Licence: GPL-3.0-only

Calibre is distributed under GPL-3.0. The bundled copy is unmodified and is
provided as a separate portable runtime. Its source code and licence are
available from the project links above.

## Design skills

The following reviewed skills are copied into `.dsh/skills/` and are not part of
the application binary:

- `ui-designer`, `usability-psychologist` — mae616/design-skills, commit
  `79e3398bee27664de70c7b97a30dd928f6fe7976`, MIT.
- `interaction-polish` — derived from make-interfaces-feel-better commit
  `7e2fab591128e6d41fa03e04f4a4926136c0b3cf` and mae616 `creative-coder`,
  MIT; rewritten for GPUI.
- `desktop-native` — derived from native-feel-skill commit
  `9bd88c6378e1a80a4da165f3ee7bebb761a74945`, MIT; Electron/WebView advice
  excluded.
- `visual-direction` — adapted from anthropics/skills `frontend-design` commit
  `6e83444ffacecd38b93d1be8381967de84a427f6`, Apache-2.0.
- `onee-meta-design` — this repository, GPL-3.0.

Full source and modification notes are in `docs/design/12-skill-sources.md`.

## Calibre plugins

Third-party Calibre plugins are not bundled. Users install them into their own
Calibre profile. Each plugin remains under its own licence and source terms.
