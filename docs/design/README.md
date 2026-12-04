# Onee Meta Design Docs

This directory is the canonical source of truth for the v3 redesign. Code
changes that alter a documented behavior must update the corresponding file in
the same commit.

| File | Scope |
|---|---|
| `00-product-brief.md` | product goal, users, success |
| `01-design-principles.md` | principles and anti-patterns |
| `02-information-architecture.md` | window model, layout, navigation |
| `03-design-tokens.md` | colors, type, spacing, shape, motion |
| `04-component-spec.md` | component responsibilities and states |
| `05-interaction-spec.md` | selection, editing, search, write, Calibre, reader |
| `06-keyboard-and-commands.md` | shortcuts, command enablement |
| `07-state-and-error-matrix.md` | every required state |
| `08-content-voice.md` | naming, buttons, errors, copy |
| `09-accessibility.md` | keyboard, focus, contrast, limitations |
| `10-visual-acceptance.md` | viewports, screenshots, pass criteria |
| `11-decision-log.md` | ADRs |
| `12-skill-sources.md` | design skills and attribution |
| `13-settings-schema.md` | persisted runtime settings |

## Change process

1. Update the relevant `.md`.
2. Update `11-decision-log.md` if the decision is architectural or changes a
   destructive flow.
3. Update code and tests.
4. Capture the required acceptance screenshots.
5. Run the interaction and usability reviews.
