# Changelog

## 2.0.0 — Rust / GPUI feature-equivalent Windows release

- Rebuilt the Windows desktop application with Rust and GPUI while retaining the original PySide6 sources as the behavioural reference.
- Ported the full ComicInfo field set, collapsible editor sections, batch selection, placeholders, sorting, dual-list layout, settings, translations, About page and status bar.
- Ported folder and `.zip`/`.cbz` scanning, first-page previews, ComicInfo.xml read/write, and the original folder/archive-to-CBZ write flow.
- Added the single-page, double-page and continuous-scroll comic reader.
- Replaced the old Calibre sidecar with a Calibre integration layer: bundled portable runtime discovery, metadata-plugin listing, enable/disable, ZIP import, removal, multi-plugin metadata search, and native Calibre settings launch.
- Preserved `assets/app_setting.json` compatibility and added translation-source loading so existing language selections continue to work.
- Added Windows x64 portable ZIP packaging with an optional bundled Calibre runtime.
- Kept the domain, XML, scanning, placeholder and Calibre code independent of GPUI for future Linux and Android shells.

### Migration status

The Python/PySide6 implementation remains in the repository as a reference. The Rust implementation is the release application.

## 0.2.0 — Rust / GPUI Windows foundation

- Rebuilt the Windows desktop shell with Rust and GPUI.
- Moved the ComicInfo model, XML serialization, library scanning, and batch-write boundary into a portable Rust core.
- Added a platform-service boundary for future Linux and Android native integrations.
- Added reproducible Cargo builds, tests, and a tag-triggered Windows release workflow.
