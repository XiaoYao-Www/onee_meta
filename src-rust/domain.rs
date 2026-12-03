use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub type FieldMap = BTreeMap<String, BTreeMap<String, String>>;

/// Lossless representation of a `ComicInfo.xml` document.
///
/// `fields` is keyed by XML namespace prefix (`base` for un-namespaced
/// elements), matching the original `XmlComicInfo` shape.  Unknown elements and
/// namespace declarations are preserved when a file is loaded and written back.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ComicInfo {
    #[serde(default)]
    pub nsmap: BTreeMap<String, String>,
    #[serde(default)]
    pub fields: FieldMap,
}

impl ComicInfo {
    pub fn base(&self) -> &BTreeMap<String, String> {
        match self.base_opt() {
            Some(fields) => fields,
            None => empty_map(),
        }
    }

    pub fn base_opt(&self) -> Option<&BTreeMap<String, String>> {
        self.fields.get("base")
    }

    pub fn get(&self, key: &str) -> &str {
        self.base().get(key).map(String::as_str).unwrap_or_default()
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        self.fields
            .entry("base".to_owned())
            .or_default()
            .insert(key.to_owned(), value.into());
    }

    pub fn remove(&mut self, key: &str) {
        if let Some(fields) = self.fields.get_mut("base") {
            fields.remove(key);
            if fields.is_empty() {
                self.fields.remove("base");
            }
        }
    }

    /// Apply editor values.  A missing key means "keep"; an empty string means
    /// "delete"; any other value replaces the existing element.  This mirrors
    /// `updataXmlComicInfo` in the Python version.
    pub fn merge_base(&mut self, updates: &BTreeMap<String, String>) {
        for (key, value) in updates {
            if value.is_empty() {
                self.remove(key);
            } else {
                self.set(key, value);
            }
        }
    }

    pub fn title(&self) -> &str {
        self.get("Title")
    }

    /// The "clear old title" placeholder strips the lock marker used by the
    /// original scanner.
    pub fn cleaned_title(&self) -> String {
        self.title().replace(" 🔒", "").replace('🔒', "")
    }
}

fn empty_map() -> &'static BTreeMap<String, String> {
    static EMPTY: std::sync::OnceLock<BTreeMap<String, String>> = std::sync::OnceLock::new();
    EMPTY.get_or_init(BTreeMap::new)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComicEntry {
    /// Stable runtime identifier; not persisted.
    pub id: String,
    /// Path relative to the chosen library root, using platform separators.
    pub comic_path: String,
    pub full_path: PathBuf,
    pub is_compressed: bool,
    /// Path of ComicInfo.xml inside the archive, or `ComicInfo.xml` for a
    /// folder.  `None` means the comic has no metadata file yet.
    pub comic_info_path: Option<String>,
    pub metadata: ComicInfo,
    pub image_count: usize,
    /// First page on disk.  For archives this points at the preview cache.
    pub first_image: Option<PathBuf>,
}

impl ComicEntry {
    pub fn display_name(&self) -> &str {
        &self.comic_path
    }

    pub fn file_name(&self) -> String {
        Path::new(&self.comic_path)
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned()
    }

    pub fn file_ext(&self) -> String {
        Path::new(&self.comic_path)
            .extension()
            .map(|ext| format!(".{}", ext.to_string_lossy()))
            .unwrap_or_default()
    }

    pub fn parent_folder(&self) -> String {
        Path::new(&self.comic_path)
            .parent()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned()
    }

    pub fn number(&self) -> i64 {
        self.metadata.get("Number").trim().parse().unwrap_or(-1)
    }

    pub fn natural_name(&self) -> String {
        self.comic_path.to_lowercase()
    }
}

/// Natural (human) ordering used by the filename sort option.
pub fn natural_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    let left = left.to_lowercase();
    let right = right.to_lowercase();
    let left_bytes = left.as_bytes();
    let right_bytes = right.as_bytes();
    let (mut i, mut j) = (0usize, 0usize);

    while i < left_bytes.len() && j < right_bytes.len() {
        if left_bytes[i].is_ascii_digit() && right_bytes[j].is_ascii_digit() {
            let start_i = i;
            let start_j = j;
            while i < left_bytes.len() && left_bytes[i].is_ascii_digit() {
                i += 1;
            }
            while j < right_bytes.len() && right_bytes[j].is_ascii_digit() {
                j += 1;
            }
            let left_num = left[start_i..i].trim_start_matches('0');
            let right_num = right[start_j..j].trim_start_matches('0');
            let ordering = left_num
                .len()
                .cmp(&right_num.len())
                .then_with(|| left_num.cmp(right_num))
                .then_with(|| (i - start_i).cmp(&(j - start_j)));
            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
        } else {
            let left_char = left[i..].chars().next().unwrap();
            let right_char = right[j..].chars().next().unwrap();
            let ordering = left_char.cmp(&right_char);
            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
            i += left_char.len_utf8();
            j += right_char.len_utf8();
        }
    }

    left.len().cmp(&right.len())
}
