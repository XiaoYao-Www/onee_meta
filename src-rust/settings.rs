//! Settings compatible with the original `assets/app_setting.json`.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: u32,
    pub lang: String,
    pub image_exts: Vec<String>,
    pub allow_files: Vec<String>,
    pub calibre_path: String,
    pub dual_comic_layout: u32,
    /// Plugins explicitly enabled for metadata searches.  Empty means "all
    /// metadata plugins currently enabled in Calibre".
    pub selected_plugins: Vec<String>,
    /// Unknown keys from older or newer versions are retained on save.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 10,
            lang: String::new(),
            image_exts: vec![
                ".jpg".into(),
                ".jpeg".into(),
                ".png".into(),
                ".webp".into(),
                ".bmp".into(),
                ".gif".into(),
            ],
            allow_files: vec![".nomedia".into()],
            calibre_path: String::new(),
            dual_comic_layout: 0,
            selected_plugins: Vec::new(),
            extra: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn image_exts_normalized(&self) -> Vec<String> {
        normalize_exts(&self.image_exts)
    }

    pub fn allowed_files(&self) -> &[String] {
        &self.allow_files
    }
}

pub fn normalize_exts(values: &[String]) -> Vec<String> {
    values
        .iter()
        .map(|value| value.trim().to_lowercase())
        .filter(|value| !value.is_empty())
        .map(|value| {
            if value.starts_with('.') {
                value
            } else {
                format!(".{value}")
            }
        })
        .collect()
}

/// Find the settings path.  Portable builds keep their data beside the
/// executable, exactly like the PySide6 build (`assets/app_setting.json`
/// relative to the working directory).
pub fn settings_path() -> PathBuf {
    if let Some(path) = std::env::var_os("ONEE_META_SETTING") {
        return PathBuf::from(path);
    }
    if let Some(dir) = executable_dir() {
        let portable = dir.join("assets").join("app_setting.json");
        if portable.exists() {
            return portable;
        }
    }
    let cwd = PathBuf::from("assets").join("app_setting.json");
    if cwd.exists() {
        return cwd;
    }
    if let Some(dir) = executable_dir() {
        return dir.join("assets").join("app_setting.json");
    }
    cwd
}

pub fn load() -> Settings {
    let path = settings_path();
    let mut settings = read_file(&path).unwrap_or_default();
    if settings.font_size == 0 {
        settings.font_size = 10;
    }
    settings.dual_comic_layout = settings.dual_comic_layout.min(2);
    settings
}

pub fn save(settings: &Settings) -> Result<()> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create settings folder {}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(settings)?;
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, format!("{json}\n"))
        .with_context(|| format!("cannot write {}", temp.display()))?;
    fs::rename(&temp, &path)
        .with_context(|| format!("cannot replace settings file {}", path.display()))?;
    Ok(())
}

fn read_file(path: &Path) -> Result<Settings> {
    if !path.exists() {
        return Ok(Settings::default());
    }
    let data = fs::read_to_string(path)
        .with_context(|| format!("cannot read settings {}", path.display()))?;
    serde_json::from_str(&data).with_context(|| format!("invalid settings {}", path.display()))
}

pub fn app_data_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("OneeMeta")
}

pub fn cache_dir() -> PathBuf {
    app_data_dir().join("cache")
}

pub fn executable_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
}

/// Locate a bundled read-only asset (`assets/...`) beside the executable or in
/// the repository working directory.
pub fn asset_path(relative: impl AsRef<Path>) -> Option<PathBuf> {
    let relative = relative.as_ref();
    if let Some(dir) = executable_dir() {
        let path = dir.join("assets").join(relative);
        if path.exists() {
            return Some(path);
        }
    }
    let path = PathBuf::from("assets").join(relative);
    path.exists().then_some(path)
}

pub fn asset_dir(relative: impl AsRef<Path>) -> Option<PathBuf> {
    let relative = relative.as_ref();
    if let Some(dir) = executable_dir() {
        let path = dir.join("assets").join(relative);
        if path.is_dir() {
            return Some(path);
        }
    }
    let path = PathBuf::from("assets").join(relative);
    path.is_dir().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_legacy_json_and_preserves_unknown_keys() {
        let json = r#"{
            "font_size": 12,
            "image_exts": [".jpg", ".cbz"],
            "allow_files": [".nomedia"],
            "calibre_path": "C:\\Calibre",
            "dual_comic_layout": 2,
            "some_future_key": true
        }"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.font_size, 12);
        assert_eq!(settings.dual_comic_layout, 2);
        assert_eq!(settings.image_exts_normalized(), vec![".jpg", ".cbz"]);
        assert!(settings.extra.contains_key("some_future_key"));
    }

    #[test]
    fn normalizes_extensions() {
        let settings = Settings {
            image_exts: vec!["jpg".into(), " .PNG ".into(), "".into()],
            ..Default::default()
        };
        assert_eq!(settings.image_exts_normalized(), vec![".jpg", ".png"]);
    }
}
