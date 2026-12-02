# Rust / GPUI migration

The Python/PySide6 application remains in the repository as the behavioural reference during migration. The Rust application is the new entry point:

```powershell
cargo run
```

For an optimized local Windows build, install the Windows SDK (which provides
`fxc.exe`) before running `cargo build --release`. GitHub Releases performs
this build on a Windows runner with the SDK enabled.

## Current Windows scope

- GPUI desktop shell matching the original library-list / metadata-editor layout.
- Portable `ComicInfo` model and XML reader/writer.
- Recursive folder-comic scanner (image folders with `ComicInfo.xml`).
- A strict platform boundary (`PlatformServices`) so native capabilities do not leak into domain code.

## Deliberately staged next work

1. Connect the Windows folder-picker and GPUI input controls to the portable scanner.
2. Port the batch placeholder processor, archive (`.cbz`/`.zip`) adapter, previews and settings.
3. Add a Linux GPUI shell and Android document-provider shell that both implement `PlatformServices`.

The scanner and ComicInfo model do not depend on GPUI or Windows APIs; only `src-rust/windows.rs` is Windows-specific.
