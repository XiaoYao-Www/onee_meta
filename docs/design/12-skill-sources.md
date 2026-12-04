# 12 — Skill Sources and Attribution

Skills are installed at `.dsh/skills/<name>/SKILL.md`. DSH scans that directory
at the project level, ahead of user-level skills. Each bundle contains its
licence; this file records the exact source commit.

| Local skill | Source | Commit | Licence | Modifications |
|---|---|---|---|---|
| `ui-designer` | [mae616/design-skills](https://github.com/mae616/design-skills) | `79e3398bee27664de70c7b97a30dd928f6fe7976` | MIT | none |
| `usability-psychologist` | same | `79e3398bee27664de70c7b97a30dd928f6fe7976` | MIT | none |
| `interaction-polish` | [make-interfaces-feel-better](https://github.com/jakubkrehel/make-interfaces-feel-better) + mae616 `creative-coder` | `7e2fab591128e6d41fa03e04f4a4926136c0b3cf` / `79e3398` | MIT | rewritten for GPUI; CSS-specific rules replaced |
| `desktop-native` | [native-feel-skill](https://github.com/yetone/native-feel-skill) `06-native-conventions.md` | `9bd88c6378e1a80a4da165f3ee7bebb761a74945` | MIT | Electron/WebView architecture excluded; Windows/GPUI focus |
| `visual-direction` | [anthropics/skills/frontend-design](https://github.com/anthropics/skills/tree/main/skills/frontend-design) | `6e83444ffacecd38b93d1be8381967de84a427f6` | Apache-2.0 | adapted from web pages to native desktop |
| `onee-meta-design` | this repository | current | GPL-3.0 | project-specific contract |

## Evaluated but not installed

- `ui-ux-pro-max`: broad searchable database, heavily web/Tailwind oriented and
  too large for the value it adds here.
- `awesome-design-skills`: an index, not a loadable skill.
- Any skill requiring an installer script or unreviewed executable was rejected.

## Verification

After installation, load each skill with the `skill` tool and confirm it
appears in the session catalog. The catalog update is automatic; no restart is
required.
