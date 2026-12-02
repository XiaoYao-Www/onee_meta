use crate::domain::{ComicEntry, ComicInfo};
use anyhow::{Context, Result};
use quick_xml::{de::from_str, se::to_string};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp"];

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename = "ComicInfo")]
struct ComicInfoXml {
    #[serde(rename = "Title", default)]
    title: String,
    #[serde(rename = "Series", default)]
    series: String,
    #[serde(rename = "Number", default)]
    number: String,
    #[serde(rename = "Writer", default)]
    writer: String,
    #[serde(rename = "Genre", default)]
    genre: String,
    #[serde(rename = "Tags", default)]
    tags: String,
    #[serde(rename = "Summary", default)]
    summary: String,
}

impl From<ComicInfoXml> for ComicInfo {
    fn from(xml: ComicInfoXml) -> Self {
        Self {
            title: xml.title,
            series: xml.series,
            number: xml.number,
            writer: xml.writer,
            genre: xml.genre,
            tags: xml.tags,
            summary: xml.summary,
        }
    }
}

impl From<&ComicInfo> for ComicInfoXml {
    fn from(info: &ComicInfo) -> Self {
        Self {
            title: info.title.clone(),
            series: info.series.clone(),
            number: info.number.clone(),
            writer: info.writer.clone(),
            genre: info.genre.clone(),
            tags: info.tags.clone(),
            summary: info.summary.clone(),
        }
    }
}

/// Scans leaf folders that contain at least one supported image.  Archive
/// formats are deliberately a later adapter; directories provide a safe,
/// working Windows migration path without rewriting the old files in place.
pub fn scan_library(root: &Path) -> Result<Vec<ComicEntry>> {
    let mut entries = Vec::new();
    for candidate in WalkDir::new(root)
        .min_depth(1)
        .max_depth(32)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_dir())
    {
        let path = candidate.path();
        let pages = fs::read_dir(path)
            .with_context(|| format!("cannot read {}", path.display()))?
            .filter_map(Result::ok)
            .filter(|item| item.file_type().is_ok_and(|type_| type_.is_file()))
            .filter(|item| is_image(&item.path()))
            .count();
        if pages == 0 {
            continue;
        }
        let metadata = read_comic_info(&path.join("ComicInfo.xml"))?;
        entries.push(ComicEntry {
            path: PathBuf::from(path),
            display_name: path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("未命名漫畫")
                .to_owned(),
            page_count: pages,
            metadata,
        });
    }
    entries.sort_by(|left, right| left.display_name.natural_cmp(&right.display_name));
    Ok(entries)
}

pub fn read_comic_info(path: &Path) -> Result<ComicInfo> {
    if !path.exists() {
        return Ok(ComicInfo::default());
    }
    let xml =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    Ok(from_str::<ComicInfoXml>(&xml)
        .context("ComicInfo.xml is not valid XML")?
        .into())
}

pub fn write_comic_info(folder: &Path, info: &ComicInfo) -> Result<()> {
    let xml = to_string(&ComicInfoXml::from(info)).context("cannot encode ComicInfo.xml")?;
    fs::write(folder.join("ComicInfo.xml"), xml)
        .with_context(|| format!("cannot write metadata in {}", folder.display()))
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            IMAGE_EXTENSIONS
                .iter()
                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
}

trait NaturalOrder {
    fn natural_cmp(&self, other: &str) -> std::cmp::Ordering;
}
impl NaturalOrder for str {
    fn natural_cmp(&self, other: &str) -> std::cmp::Ordering {
        self.to_lowercase().cmp(&other.to_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trips_editable_metadata() {
        let info = ComicInfo {
            title: "測試作品".into(),
            writer: "作者".into(),
            ..Default::default()
        };
        let xml = to_string(&ComicInfoXml::from(&info)).unwrap();
        let restored: ComicInfo = from_str::<ComicInfoXml>(&xml).unwrap().into();
        assert_eq!(restored, info);
    }
}
