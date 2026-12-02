# Changelog

## 0.2.0 — Rust / GPUI Windows foundation

- Rebuilt the Windows desktop shell with Rust and GPUI.
- Moved the ComicInfo model, XML serialization, library scanning, and batch-write boundary into a portable Rust core.
- Added a platform-service boundary for future Linux and Android native integrations.
- Added reproducible Cargo builds, tests, and a tag-triggered Windows release workflow.

### Migration status

This is a deliberate major-version migration release. The original Python application remains in the repository as a behavioural reference while advanced integrations (archive previews, Calibre lookups, and localized settings UI) are ported in subsequent releases.
