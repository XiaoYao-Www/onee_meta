# 13 — Runtime Settings Schema

Design tokens live in `03-design-tokens.md`. This document covers the persisted
runtime settings in `assets/app_setting.json`. The file remains backward
compatible with v2 and unknown keys are preserved.

```json
{
  "version": 3,
  "font_size": 10,
  "lang": "",
  "image_exts": [".jpg", ".jpeg", ".png", ".webp", ".bmp", ".gif"],
  "allow_files": [".nomedia"],
  "calibre_path": "",
  "selected_plugins": [],
  "dual_comic_layout": 0,
  "theme": "system",
  "density": "comfortable",
  "last_library": null,
  "window": {
    "width": 1280,
    "height": 840,
    "x": null,
    "y": null,
    "maximized": false
  },
  "library_pane_width": 368,
  "sort": "manual",
  "reduce_motion": false,
  "confirm_before_write": true,
  "backup_before_write": true,
  "convert_on_save": false,
  "reader": {
    "mode": "single",
    "zoom": "fit_width"
  }
}
```

## Rules

- `version` lets future migrations run once.
- Missing fields receive defaults.
- Unknown fields are retained under a flattened map.
- `last_library` may be null; an unavailable path is shown as invalid, not
  silently cleared.
- `convert_on_save` defaults to `false` and is never implied by a shortcut.
- `window.x`/`y` are optional; invalid coordinates fall back to centered.
- Settings are written atomically to a temp file and renamed.
- Path-like fields are validated before persistence.
