//! Lightweight Qt `.ts` reader used for the ported interface strings.
//!
//! The PySide6 build shipped compiled `.qm` files, which cannot be decoded
//! without pulling in Qt.  The source `.ts` files are bundled alongside them,
//! so the Rust front end can offer the same language selector and translations.

use crate::settings::asset_dir;
use anyhow::Result;
use quick_xml::{Reader, events::Event};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct Language {
    pub code: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct Translator {
    pub lang: String,
    messages: BTreeMap<String, String>,
}

impl Translator {
    pub fn load(lang: &str) -> Self {
        let mut translator = Self {
            lang: lang.to_owned(),
            messages: BTreeMap::new(),
        };
        if lang.is_empty() {
            return translator;
        }
        if let Some(path) = available_languages()
            .into_iter()
            .find(|language| language.code == lang)
            .map(|language| language.path)
        {
            translator.messages = parse_ts(&path).unwrap_or_default();
        }
        translator
    }

    pub fn t(&self, source: &str) -> String {
        self.messages
            .get(source)
            .filter(|value| !value.is_empty())
            .cloned()
            .unwrap_or_else(|| source.to_owned())
    }

    pub fn tf(&self, source: &str, replacements: &[(&str, &str)]) -> String {
        let mut text = self.t(source);
        for (key, value) in replacements {
            text = text.replace(key, value);
        }
        text
    }
}

pub fn available_languages() -> Vec<Language> {
    let Some(dir) = asset_dir("translations") else {
        return Vec::new();
    };
    let mut languages: Vec<Language> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("ts") {
                return None;
            }
            Some(Language {
                code: path.file_stem()?.to_string_lossy().into_owned(),
                path,
            })
        })
        .collect();
    languages.sort_by(|left, right| left.code.cmp(&right.code));
    languages
}

fn parse_ts(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path)?;
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(true);
    let mut messages = BTreeMap::new();
    let mut in_source = false;
    let mut in_translation = false;
    let mut source = String::new();
    let mut translation = String::new();

    loop {
        match reader.read_event()? {
            Event::Start(event) => match event.name().as_ref() {
                b"source" => in_source = true,
                b"translation" => in_translation = true,
                _ => {}
            },
            Event::End(event) => match event.name().as_ref() {
                b"source" => in_source = false,
                b"translation" => {
                    in_translation = false;
                    if !source.is_empty() && !translation.is_empty() {
                        messages.insert(source.trim().to_owned(), translation.trim().to_owned());
                    }
                    source.clear();
                    translation.clear();
                }
                _ => {}
            },
            Event::Text(event) => {
                let text = event.decode()?.into_owned();
                if in_source {
                    source.push_str(&text);
                } else if in_translation {
                    translation.push_str(&text);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(messages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_bundled_translation() {
        let translator = Translator::load("en_US");
        assert_eq!(translator.t("標題"), "Title");
        assert_eq!(translator.t("不存在"), "不存在");
    }

    #[test]
    fn parses_source_and_translation_pairs() {
        std::fs::create_dir_all("target").ok();
        let dir = tempfile::Builder::new()
            .prefix("onee-test-")
            .tempdir_in("target")
            .unwrap();
        let path = dir.path().join("en_US.ts");
        fs::write(
            &path,
            r#"<?xml version="1.0"?><TS><context><name>x</name><message><source>標題</source><translation>Title</translation></message></context></TS>"#,
        )
        .unwrap();
        let map = parse_ts(&path).unwrap();
        assert_eq!(map["標題"], "Title");
    }
}
