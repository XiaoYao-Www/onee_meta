//! Calibre integration.
//!
//! The application ships a pinned portable Calibre runtime in release builds,
//! but this module also accepts a user-selected Calibre directory or a system
//! installation.  All metadata plugins (including third-party plugins) are
//! discovered through Calibre's own Python API, and searches delegate to
//! `fetch-ebook-metadata` with the selected `--allowed-plugin` arguments.

use crate::settings::{cache_dir, executable_dir};
use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PluginInfo {
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub builtin: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MetadataResult {
    pub fields: BTreeMap<String, String>,
}

impl MetadataResult {
    pub fn get(&self, key: &str) -> &str {
        self.fields.get(key).map(String::as_str).unwrap_or_default()
    }

    pub fn title(&self) -> &str {
        self.get("Title")
    }

    pub fn tags(&self) -> Vec<String> {
        self.get("Tags")
            .split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct CalibreRuntime {
    pub dir: PathBuf,
    pub customize: PathBuf,
    pub fetch: PathBuf,
    pub debug: PathBuf,
    pub gui: PathBuf,
    pub config_dir: Option<PathBuf>,
    pub env: Vec<(String, String)>,
}

impl CalibreRuntime {
    pub fn discover(custom_path: &str) -> Result<Self> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if !custom_path.trim().is_empty() {
            candidates.extend(custom_candidates(Path::new(custom_path.trim())));
        }
        if let Some(dir) = executable_dir() {
            candidates.push(dir.join("vendor").join("Calibre Portable").join("Calibre"));
            candidates.push(dir.join("vendor").join("Calibre"));
        }
        candidates.push(
            PathBuf::from("vendor")
                .join("Calibre Portable")
                .join("Calibre"),
        );
        candidates.push(PathBuf::from("vendor").join("Calibre"));

        let mut dir = None;
        for candidate in &candidates {
            if find_exe(candidate, "calibre-customize").is_some() {
                dir = Some(candidate.clone());
                break;
            }
        }
        if dir.is_none() {
            if let Some(found) = find_in_path("calibre-customize") {
                dir = found.parent().map(Path::to_path_buf);
            }
        }
        let dir = dir.ok_or_else(|| {
            anyhow!(
                "找不到 Calibre。請在設定中指定 Calibre 目錄，或將可攜版放在 vendor/Calibre Portable/Calibre。"
            )
        })?;

        let customize = find_exe(&dir, "calibre-customize")
            .ok_or_else(|| anyhow!("Calibre 目錄缺少 calibre-customize：{}", dir.display()))?;
        let fetch = find_exe(&dir, "fetch-ebook-metadata")
            .ok_or_else(|| anyhow!("Calibre 目錄缺少 fetch-ebook-metadata：{}", dir.display()))?;
        let debug =
            find_exe(&dir, "calibre-debug").unwrap_or_else(|| dir.join(exe_name("calibre-debug")));
        let gui = find_exe(&dir, "calibre").unwrap_or_else(|| dir.join(exe_name("calibre")));

        let config_dir = dir
            .parent()
            .map(|parent| parent.join("Calibre Settings"))
            .filter(|path| path.is_dir());

        let mut env = vec![
            ("LANG".into(), "en_US.UTF-8".into()),
            ("LC_ALL".into(), "en_US.UTF-8".into()),
            ("LANGUAGE".into(), "en".into()),
            ("CALIBRE_OVERRIDE_LANG".into(), "en".into()),
        ];
        if let Some(config_dir) = &config_dir {
            env.push((
                "CALIBRE_CONFIG_DIRECTORY".into(),
                config_dir.display().to_string(),
            ));
        }

        Ok(Self {
            dir,
            customize,
            fetch,
            debug,
            gui,
            config_dir,
            env,
        })
    }

    pub fn is_available(custom_path: &str) -> bool {
        Self::discover(custom_path).is_ok()
    }

    pub fn list_plugins(&self) -> Result<Vec<PluginInfo>> {
        let script = r#"
import json
from calibre.customize import MetadataSourcePlugin
from calibre.customize.ui import all_plugins, metadata_plugins

active = {p.name for p in metadata_plugins(['identify'])}
plugins = []
for p in all_plugins():
    if not isinstance(p, MetadataSourcePlugin):
        continue
    plugins.append({
        "name": getattr(p, "name", "Unknown"),
        "version": str(getattr(p, "version", "")),
        "description": getattr(p, "description", "") or "",
        "author": getattr(p, "author", "") or "",
        "enabled": getattr(p, "name", "") in active,
        "builtin": bool(getattr(p, "builtin", False)),
    })
print(json.dumps(plugins, ensure_ascii=False))
"#;
        let script_dir = cache_dir().join("calibre");
        fs::create_dir_all(&script_dir)?;
        let script_path = script_dir.join(format!("list_plugins_{}.py", std::process::id()));
        fs::write(&script_path, script)?;
        let output = self
            .command(&self.debug)
            .arg("-e")
            .arg(&script_path)
            .output()
            .context("無法執行 calibre-debug");
        let _ = fs::remove_file(&script_path);
        let output = output?;
        if output.status.success() {
            if let Ok(plugins) = serde_json::from_slice::<Vec<PluginInfo>>(&output.stdout) {
                return Ok(plugins);
            }
            // Calibre occasionally prints a banner before the JSON array.
            if let Some(start) = output.stdout.iter().position(|byte| *byte == b'[') {
                if let Ok(plugins) =
                    serde_json::from_slice::<Vec<PluginInfo>>(&output.stdout[start..])
                {
                    return Ok(plugins);
                }
            }
        }
        self.fallback_list_plugins()
    }

    fn fallback_list_plugins(&self) -> Result<Vec<PluginInfo>> {
        let output = self
            .command(&self.customize)
            .arg("--list-plugins")
            .output()
            .context("無法列出 Calibre 外掛")?;
        let text = String::from_utf8_lossy(&output.stdout);
        let mut plugins = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('[') || line.starts_with('=') {
                continue;
            }
            let Some(open) = line.find('(') else { continue };
            let Some(close) = line[open..].find(')').map(|index| open + index) else {
                continue;
            };
            let name = line[..open].trim();
            if name.is_empty() {
                continue;
            }
            plugins.push(PluginInfo {
                name: name.to_owned(),
                version: line[open + 1..close].to_owned(),
                description: line[close + 1..].trim_start_matches(['-', ' ']).to_owned(),
                author: String::new(),
                enabled: true,
                builtin: false,
            });
        }
        Ok(plugins)
    }

    pub fn fetch_metadata(
        &self,
        title: Option<&str>,
        authors: Option<&str>,
        isbn: Option<&str>,
        allowed_plugins: &[String],
        timeout_secs: u64,
    ) -> Result<Vec<MetadataResult>> {
        if title.unwrap_or_default().is_empty()
            && authors.unwrap_or_default().is_empty()
            && isbn.unwrap_or_default().is_empty()
        {
            return Err(anyhow!("必須提供書名、作者或 ISBN 其中一項"));
        }
        let mut command = self.command(&self.fetch);
        if let Some(title) = title.filter(|value| !value.trim().is_empty()) {
            command.arg("--title").arg(title);
        }
        if let Some(authors) = authors.filter(|value| !value.trim().is_empty()) {
            command.arg("--authors").arg(authors);
        }
        if let Some(isbn) = isbn.filter(|value| !value.trim().is_empty()) {
            command.arg("--isbn").arg(isbn);
        }
        for plugin in allowed_plugins {
            command.arg("--allowed-plugin").arg(plugin);
        }
        command
            .arg("--timeout")
            .arg(timeout_secs.to_string())
            .arg("-v");

        let output = command.output().context("無法執行 Calibre metadata 搜尋")?;
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        Ok(parse_metadata_output(&combined))
    }

    pub fn set_plugin_enabled(&self, name: &str, enabled: bool) -> Result<String> {
        let flag = if enabled {
            "--enable-plugin"
        } else {
            "--disable-plugin"
        };
        self.run_customize(&[flag, name])
    }

    pub fn add_plugin(&self, path: &Path) -> Result<String> {
        self.run_customize(&["--add-plugin", &path.display().to_string()])
    }

    pub fn remove_plugin(&self, name: &str) -> Result<String> {
        self.run_customize(&["--remove-plugin", name])
    }

    /// Calibre's supported native customization entry point.  The string is
    /// exactly what the Calibre plugin configuration dialog would submit.
    pub fn customize_plugin(&self, name: &str, customization: &str) -> Result<String> {
        let argument = if customization.is_empty() {
            name.to_owned()
        } else {
            format!("{name},{customization}")
        };
        self.run_customize(&["--customize-plugin", &argument])
    }

    /// Launch the Calibre GUI so third-party plugins with arbitrary Qt
    /// preference pages can use their own native configuration dialogs.
    pub fn open_native_gui(&self) -> Result<()> {
        let mut command = Command::new(&self.gui);
        command.envs(self.env.iter().map(|(k, v)| (k, v)));
        hide_console(&mut command);
        command
            .spawn()
            .with_context(|| format!("無法啟動 {}", self.gui.display()))?;
        Ok(())
    }

    fn run_customize(&self, args: &[&str]) -> Result<String> {
        let output = self
            .command(&self.customize)
            .args(args)
            .output()
            .context("無法執行 calibre-customize")?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if output.status.success() {
            Ok(text)
        } else {
            Err(anyhow!(text.trim().to_owned()))
        }
    }

    fn command(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .envs(self.env.iter().map(|(key, value)| (key, value)))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        hide_console(&mut command);
        command
    }
}

fn custom_candidates(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return path
            .parent()
            .map(|parent| vec![parent.to_path_buf()])
            .unwrap_or_default();
    }
    let mut candidates = vec![path.to_path_buf()];
    candidates.push(path.join("Calibre"));
    if let Some(parent) = path.parent() {
        candidates.push(parent.join("Calibre"));
        candidates.push(parent.to_path_buf());
    }
    candidates
}

fn find_exe(dir: &Path, stem: &str) -> Option<PathBuf> {
    let direct = dir.join(exe_name(stem));
    if direct.is_file() {
        return Some(direct);
    }
    let without = dir.join(stem);
    without.is_file().then_some(without)
}

fn exe_name(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_owned()
    }
}

fn find_in_path(stem: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        if let Some(found) = find_exe(&dir, stem) {
            return Some(found);
        }
    }
    None
}

fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
}

/// Parse the text emitted by `fetch-ebook-metadata -v`.
///
/// Calibre separates plugin results with `---` lines and prefixes plugin names
/// with `****`.  We accept both, and only expose the fields the original
/// `DataCard` understood.
pub fn parse_metadata_output(output: &str) -> Vec<MetadataResult> {
    const VALID_KEYS: &[&str] = &[
        "Title",
        "Author(s)",
        "Publisher",
        "Tags",
        "Languages",
        "Rating",
        "Identifiers",
    ];
    let mut results = Vec::new();
    let mut current = BTreeMap::new();
    let mut in_metadata = false;

    let flush = |current: &mut BTreeMap<String, String>, results: &mut Vec<MetadataResult>| {
        if current.contains_key("Title") {
            results.push(MetadataResult {
                fields: std::mem::take(current),
            });
        } else {
            current.clear();
        }
    };

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("***") || trimmed.starts_with("****") {
            flush(&mut current, &mut results);
            in_metadata = true;
            continue;
        }
        if trimmed.len() >= 3 && trimmed.chars().all(|c| c == '-') {
            flush(&mut current, &mut results);
            in_metadata = true;
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if !VALID_KEYS.contains(&key) {
            continue;
        }
        if key == "Title" && current.contains_key("Title") && in_metadata {
            flush(&mut current, &mut results);
        }
        in_metadata = true;
        current.insert(key.to_owned(), value.trim().to_owned());
    }
    flush(&mut current, &mut results);
    results
}

/// Test-support for packaged builds: report whether the bundled runtime is
/// present without invoking Calibre.
pub fn bundled_runtime_present() -> bool {
    executable_dir()
        .map(|dir| {
            dir.join("vendor")
                .join("Calibre Portable")
                .join("Calibre")
                .join(exe_name("calibre-customize"))
                .is_file()
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plugin_blocks() {
        let output = r#"
**** E-hentai Galleries (1.0.0) ****
Title: A Book
Author(s): Someone
Tags: one, two
---
Title: Second Book
Publisher: Publisher
"#;
        let results = parse_metadata_output(output);
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].title(), "A Book");
        assert_eq!(results[1].get("Publisher"), "Publisher");
    }
}
