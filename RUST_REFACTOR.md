# Rust / GPUI migration (v2.0.0)

The Python/PySide6 application remains in the repository as the behavioural
reference. The Rust application is the released Windows front end:

```powershell
cargo run
```

## Architecture

```text
src-rust/
  lib.rs          portable crate root
  domain.rs       ComicInfo, ComicEntry, natural ordering
  fields.rs       the 40-field editor schema and sections
  services.rs     folder/zip scanning, XML read/write, CBZ packaging, pages
  placeholder.rs  placeholder replacement and Python-style format specs
  settings.rs     assets/app_setting.json compatibility
  translations.rs Qt .ts reader used by the language selector
  calibre.rs      bundled/system Calibre, plugin lifecycle, metadata parsing
  platform.rs     PlatformServices boundary for Windows/Linux/Android
  main.rs         Windows entry point
  windows.rs      GPUI shell
  input.rs        GPUI text field with IME/clipboard support
```

Nothing in `domain`, `fields`, `services`, `placeholder`, `settings`,
`translations` or `calibre` depends on GPUI or Win32. A Linux or Android front
end can reuse the entire core and provide its own file pickers and document
providers through `PlatformServices`.

## Feature parity

| PySide6 feature | Rust implementation |
| --- | --- |
| Folder scan, folder/zip/cbz comics | `services::scan_library` |
| ComicInfo.xml model and writer | `services::parse_comic_info` / `write_comic_info` |
| Batch metadata editor | `windows.rs`, `fields.rs` |
| Placeholder engine | `placeholder.rs` |
| Folder/archive to CBZ write flow | `services::write_comic` |
| First-page preview | scan cache + GPUI image element |
| Single/double/scroll reader | `ReaderState` in `windows.rs` |
| Dual list layouts | shared model rendered twice in `windows.rs` |
| Settings and app_setting.json | `settings.rs` |
| Qt translations | `translations.rs` + bundled `.ts` files |
| Calibre metadata search | `calibre.rs` + `fetch-ebook-metadata` |
| Calibre third-party plugins | list / enable / disable / add / remove / native settings |
| About page and links | GPUI About tab |
| Loading, critical and information dialogs | GPUI overlays |

## Calibre

Release builds are expected to contain:

```text
vendor/Calibre Portable/Calibre/calibre-customize.exe
vendor/Calibre Portable/Calibre/fetch-ebook-metadata.exe
vendor/Calibre Portable/Calibre Settings/
```

`scripts/fetch-calibre.ps1` installs a pinned portable runtime into
`vendor/Calibre Portable`. The app also accepts a user-selected directory from
the settings tab or a system `calibre-customize` on `PATH`.

Third-party metadata plugins are discovered through Calibre's own
`MetadataSourcePlugin` API. Plugin ZIPs are imported with
`calibre-customize --add-plugin`, removed with `--remove-plugin`, and toggled
with `--enable-plugin` / `--disable-plugin`. Plugin preference pages that are
themselves Qt UIs cannot be reproduced by GPUI; the plugin manager therefore
opens the native Calibre GUI for those settings.

## Deliberately not embedded

Calibre itself is GPL-3.0 and can be redistributed with the portable ZIP, but
third-party plugins are not pre-bundled. They keep their own source, licence and
update lifecycle and are installed by the user.

## Next platform work

1. Linux GPUI shell implementing `PlatformServices` (XDG paths, file picker).
2. Android shell using the Storage Access Framework document provider; archive
   writing is reported unsupported by `PlatformServices`.
3. Shared UI extraction where GPUI makes it useful; the core APIs are already
   front-end agnostic.
