use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A comic discovered under the selected library directory.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComicEntry {
    pub path: PathBuf,
    pub display_name: String,
    pub page_count: usize,
    pub metadata: ComicInfo,
}

/// The editable subset of the ComicInfo.xml schema used by the first GPUI UI.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComicInfo {
    pub title: String,
    pub series: String,
    pub number: String,
    pub writer: String,
    pub genre: String,
    pub tags: String,
    pub summary: String,
}

impl ComicInfo {
    pub const EDITABLE_FIELDS: [(&'static str, &'static str); 7] = [
        ("標題", "Title"),
        ("系列", "Series"),
        ("集數", "Number"),
        ("作者", "Writer"),
        ("類型", "Genre"),
        ("標籤", "Tags"),
        ("簡介", "Summary"),
    ];
}
