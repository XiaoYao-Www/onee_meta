# Bundled Calibre runtime

Release builds put a portable Calibre installation at:

```text
vendor/Calibre Portable/Calibre/
```

The application discovers it automatically. The release workflow downloads a
pinned version with `scripts/fetch-calibre.ps1`; the runtime is not committed to
Git because it is large and carries its own third-party plugin ecosystem.

A user-selected Calibre directory still takes priority when `calibre_path` is
set in `assets/app_setting.json`.
