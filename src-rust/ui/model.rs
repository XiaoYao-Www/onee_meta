#![allow(dead_code)]
//! UI-independent application state: library, selection, drafts, filtering.

use onee_meta::{
    domain::{ComicEntry, natural_cmp},
    fields::{self, FieldKind, is_keep},
    settings::SortKey,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::PathBuf,
};

pub type ComicId = String;

#[derive(Clone, Debug, Default)]
pub struct LibraryState {
    pub root: PathBuf,
    pub comics: Vec<ComicEntry>,
    by_id: HashMap<ComicId, usize>,
    pub order: Vec<ComicId>,
    original_order: Vec<ComicId>,
    pub selected: BTreeSet<ComicId>,
    pub anchor: Option<ComicId>,
    pub query: String,
    pub sort: SortKey,
}

impl LibraryState {
    pub fn replace(&mut self, root: PathBuf, comics: Vec<ComicEntry>) {
        let previous: BTreeSet<ComicId> = self
            .selected
            .iter()
            .filter(|id| comics.iter().any(|comic| comic.id == **id))
            .cloned()
            .collect();
        self.root = root;
        self.comics = comics;
        self.by_id = self
            .comics
            .iter()
            .enumerate()
            .map(|(index, comic)| (comic.id.clone(), index))
            .collect();
        self.order = self.comics.iter().map(|comic| comic.id.clone()).collect();
        self.original_order = self.order.clone();
        self.selected = previous;
        self.anchor = self.selected.iter().next().cloned();
        self.apply_sort();
    }

    pub fn clear(&mut self) {
        self.root.clear();
        self.comics.clear();
        self.by_id.clear();
        self.order.clear();
        self.original_order.clear();
        self.selected.clear();
        self.anchor = None;
        self.query.clear();
    }

    pub fn comic(&self, id: &str) -> Option<&ComicEntry> {
        self.by_id.get(id).and_then(|index| self.comics.get(*index))
    }

    pub fn comic_mut(&mut self, id: &str) -> Option<&mut ComicEntry> {
        let index = *self.by_id.get(id)?;
        self.comics.get_mut(index)
    }

    pub fn selected_ids(&self) -> Vec<ComicId> {
        self.selected.iter().cloned().collect()
    }

    pub fn selected_comics(&self) -> Vec<&ComicEntry> {
        self.selected
            .iter()
            .filter_map(|id| self.comic(id))
            .collect()
    }

    pub fn visible_ids(&self) -> Vec<ComicId> {
        let query = self.query.trim().to_lowercase();
        self.order
            .iter()
            .filter(|id| {
                if query.is_empty() {
                    return true;
                }
                let Some(comic) = self.comic(id) else {
                    return false;
                };
                comic.comic_path.to_lowercase().contains(&query)
                    || comic.metadata.title().to_lowercase().contains(&query)
                    || comic.metadata.get("Series").to_lowercase().contains(&query)
                    || comic.metadata.get("Tags").to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    pub fn hidden_selected_count(&self) -> usize {
        let visible_ids = self.visible_ids();
        let visible: BTreeSet<&ComicId> = visible_ids.iter().collect();
        self.selected
            .iter()
            .filter(|id| !visible.contains(id))
            .count()
    }

    pub fn select_only(&mut self, id: ComicId) {
        self.selected.clear();
        self.selected.insert(id.clone());
        self.anchor = Some(id);
    }

    pub fn toggle(&mut self, id: ComicId) {
        if !self.selected.remove(&id) {
            self.selected.insert(id.clone());
        }
        self.anchor = Some(id);
    }

    pub fn extend_to(&mut self, id: ComicId) {
        let Some(anchor) = self.anchor.clone() else {
            self.select_only(id);
            return;
        };
        let visible = self.visible_ids();
        let Some(anchor_index) = visible.iter().position(|item| *item == anchor) else {
            self.select_only(id);
            return;
        };
        let Some(target_index) = visible.iter().position(|item| *item == id) else {
            return;
        };
        let (start, end) = if anchor_index <= target_index {
            (anchor_index, target_index)
        } else {
            (target_index, anchor_index)
        };
        self.selected.clear();
        for item in &visible[start..=end] {
            self.selected.insert(item.clone());
        }
    }

    pub fn select_all_visible(&mut self) {
        self.selected = self.visible_ids().into_iter().collect();
        self.anchor = self.visible_ids().first().cloned();
    }

    pub fn set_sort(&mut self, sort: SortKey) {
        self.sort = sort;
        self.apply_sort();
    }

    /// Move `ids` immediately before `target`, preserving the dragged order.
    /// The new order becomes the manual order so a later Manual sort keeps it.
    pub fn reorder_before(&mut self, ids: &[String], target: &str) -> bool {
        if ids.is_empty() || ids.iter().any(|id| id == target) {
            return false;
        }
        let mut moving = ids.to_vec();
        moving.sort_by_key(|id| {
            self.order
                .iter()
                .position(|item| item == id)
                .unwrap_or(usize::MAX)
        });
        moving.dedup();
        self.order.retain(|id| !moving.contains(id));
        let Some(insert_at) = self.order.iter().position(|id| id == target) else {
            return false;
        };
        for (offset, id) in moving.iter().enumerate() {
            self.order.insert(insert_at + offset, id.clone());
        }
        self.original_order = self.order.clone();
        true
    }

    pub fn reorder_to_end(&mut self, ids: &[String]) -> bool {
        if ids.is_empty() {
            return false;
        }
        let mut moving = ids.to_vec();
        moving.dedup();
        self.order.retain(|id| !moving.contains(id));
        self.order.extend(moving);
        self.original_order = self.order.clone();
        true
    }

    pub fn apply_sort(&mut self) {
        match self.sort {
            SortKey::Manual | SortKey::DateAdded => {
                let rank: HashMap<&ComicId, usize> = self
                    .original_order
                    .iter()
                    .enumerate()
                    .map(|(index, id)| (id, index))
                    .collect();
                self.order
                    .sort_by_key(|id| rank.get(id).copied().unwrap_or(usize::MAX));
            }
            SortKey::Filename => {
                let paths: HashMap<ComicId, String> = self
                    .comics
                    .iter()
                    .map(|comic| (comic.id.clone(), comic.comic_path.clone()))
                    .collect();
                self.order.sort_by(|left, right| {
                    natural_cmp(
                        paths.get(left).map(String::as_str).unwrap_or(""),
                        paths.get(right).map(String::as_str).unwrap_or(""),
                    )
                });
            }
            SortKey::Issue => {
                let numbers: HashMap<ComicId, i64> = self
                    .comics
                    .iter()
                    .map(|comic| {
                        (
                            comic.id.clone(),
                            comic
                                .metadata
                                .get("Number")
                                .trim()
                                .parse::<i64>()
                                .unwrap_or(-1),
                        )
                    })
                    .collect();
                self.order
                    .sort_by_key(|id| numbers.get(id).copied().unwrap_or(-1));
            }
        }
    }

    pub fn refresh_metadata(&mut self, id: &str, metadata: onee_meta::domain::ComicInfo) {
        if let Some(comic) = self.comic_mut(id) {
            comic.metadata = metadata;
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DraftMode {
    Keep,
    Clear,
    Value,
}

#[derive(Clone, Debug, Default)]
pub struct FieldDraft {
    pub mode: DraftMode,
    pub value: String,
}

impl Default for DraftMode {
    fn default() -> Self {
        Self::Keep
    }
}

#[derive(Clone, Debug, Default)]
pub struct EditorDrafts {
    pub multi: bool,
    pub fields: BTreeMap<&'static str, FieldDraft>,
    initial: BTreeMap<&'static str, String>,
}

impl EditorDrafts {
    pub fn load(&mut self, selected: &[&ComicEntry]) {
        self.fields.clear();
        self.initial.clear();
        self.multi = selected.len() > 1;
        for (_section, spec) in fields::all_fields() {
            let draft = if selected.len() == 1 {
                let value = selected[0].metadata.get(spec.key).to_owned();
                self.initial.insert(spec.key, value.clone());
                FieldDraft {
                    mode: DraftMode::Value,
                    value,
                }
            } else {
                FieldDraft {
                    mode: DraftMode::Keep,
                    value: String::new(),
                }
            };
            self.fields.insert(spec.key, draft);
        }
    }

    pub fn field(&self, key: &str) -> Option<&FieldDraft> {
        self.fields.get(key)
    }

    pub fn mode(&self, key: &str) -> DraftMode {
        self.fields
            .get(key)
            .map(|field| field.mode)
            .unwrap_or(DraftMode::Keep)
    }

    pub fn value(&self, key: &str) -> &str {
        self.fields
            .get(key)
            .map(|field| field.value.as_str())
            .unwrap_or_default()
    }

    pub fn set(&mut self, key: &'static str, value: impl Into<String>) {
        let value = value.into();
        self.fields.insert(
            key,
            FieldDraft {
                mode: DraftMode::Value,
                value,
            },
        );
    }

    pub fn clear(&mut self, key: &'static str) {
        self.fields.insert(
            key,
            FieldDraft {
                mode: DraftMode::Clear,
                value: String::new(),
            },
        );
    }

    pub fn keep(&mut self, key: &'static str) {
        self.fields.insert(
            key,
            FieldDraft {
                mode: DraftMode::Keep,
                value: String::new(),
            },
        );
    }

    pub fn is_dirty(&self) -> bool {
        if self.multi {
            return self
                .fields
                .values()
                .any(|field| field.mode != DraftMode::Keep);
        }
        self.fields.iter().any(|(key, field)| {
            let initial = self.initial.get(*key).map(String::as_str).unwrap_or("");
            field.mode == DraftMode::Clear || field.value != initial
        })
    }

    pub fn dirty_count(&self) -> usize {
        if self.multi {
            self.fields
                .values()
                .filter(|field| field.mode != DraftMode::Keep)
                .count()
        } else {
            self.fields
                .iter()
                .filter(|(key, field)| {
                    let initial = self.initial.get(*key).map(String::as_str).unwrap_or("");
                    field.mode == DraftMode::Clear || field.value != initial
                })
                .count()
        }
    }

    pub fn updates(&self) -> BTreeMap<String, String> {
        let mut updates = BTreeMap::new();
        for (key, field) in &self.fields {
            match field.mode {
                DraftMode::Keep => {}
                DraftMode::Clear => {
                    updates.insert((*key).to_owned(), String::new());
                }
                DraftMode::Value => {
                    if !self.multi
                        && field.value == self.initial.get(*key).map(String::as_str).unwrap_or("")
                    {
                        continue;
                    }
                    let value = field.value.trim_end().to_owned();
                    if !is_keep(&value) {
                        updates.insert((*key).to_owned(), value);
                    }
                }
            }
        }
        updates
    }

    pub fn reset(&mut self) {
        self.fields.clear();
        self.initial.clear();
        self.multi = false;
    }
}

/// Whether selected comics have different stored values for a field.
pub fn values_differ(selected: &[&ComicEntry], key: &str) -> bool {
    let mut values = selected.iter().map(|comic| comic.metadata.get(key));
    let Some(first) = values.next() else {
        return false;
    };
    values.any(|value| value != first)
}

pub fn is_choice(key: &str) -> bool {
    fields::all_fields()
        .find(|(_section, field)| field.key == key)
        .is_some_and(|(_section, field)| matches!(field.kind, FieldKind::Choice(_)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use onee_meta::domain::ComicInfo;

    fn comic(id: &str, title: &str, number: &str) -> ComicEntry {
        let mut metadata = ComicInfo::default();
        metadata.set("Title", title);
        metadata.set("Number", number);
        ComicEntry {
            id: id.into(),
            comic_path: format!("{id}.cbz"),
            full_path: PathBuf::from(format!("{id}.cbz")),
            is_compressed: true,
            comic_info_path: Some("ComicInfo.xml".into()),
            metadata,
            image_count: 1,
            first_image: None,
        }
    }

    #[test]
    fn selection_survives_sort_and_filter() {
        let mut library = LibraryState::default();
        library.replace(
            PathBuf::from("lib"),
            vec![comic("b", "Beta", "2"), comic("a", "Alpha", "1")],
        );
        library.select_only("b".into());
        library.set_sort(SortKey::Filename);
        assert!(library.selected.contains("b"));
        library.query = "alpha".into();
        assert_eq!(library.hidden_selected_count(), 1);
        library.query.clear();
        assert_eq!(library.visible_ids(), vec!["a", "b"]);
    }

    #[test]
    fn shift_range_selection_uses_visible_order() {
        let mut library = LibraryState::default();
        library.replace(
            PathBuf::from("lib"),
            vec![
                comic("a", "A", "1"),
                comic("b", "B", "2"),
                comic("c", "C", "3"),
            ],
        );
        library.select_only("a".into());
        library.extend_to("c".into());
        assert_eq!(library.selected.len(), 3);
    }

    #[test]
    fn multi_drafts_start_as_keep_and_only_changed_fields_update() {
        let mut library = LibraryState::default();
        library.replace(
            PathBuf::from("lib"),
            vec![comic("a", "A", "1"), comic("b", "B", "2")],
        );
        let selected = library.selected_comics();
        let mut drafts = EditorDrafts::default();
        drafts.load(&selected);
        assert!(!drafts.is_dirty());
        drafts.set("Title", "Unified");
        assert_eq!(
            drafts.updates().get("Title").map(String::as_str),
            Some("Unified")
        );
        assert_eq!(drafts.updates().len(), 1);
        drafts.clear("Genre");
        assert!(drafts.updates().contains_key("Genre"));
    }

    #[test]
    fn drag_reorder_moves_before_target_and_keeps_manual_order() {
        let mut library = LibraryState::default();
        library.replace(
            PathBuf::from("lib"),
            vec![
                comic("a", "A", "1"),
                comic("b", "B", "2"),
                comic("c", "C", "3"),
                comic("d", "D", "4"),
            ],
        );
        assert!(library.reorder_before(&["d".into()], "a"));
        assert_eq!(library.order, vec!["d", "a", "b", "c"]);
        library.set_sort(SortKey::Manual);
        assert_eq!(library.order, vec!["d", "a", "b", "c"]);
        assert!(library.reorder_to_end(&["d".into()]));
        assert_eq!(library.order, vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn single_draft_tracks_dirty_against_initial() {
        let mut library = LibraryState::default();
        library.replace(PathBuf::from("lib"), vec![comic("a", "Alpha", "1")]);
        library.select_only("a".into());
        let selected = library.selected_comics();
        let mut drafts = EditorDrafts::default();
        drafts.load(&selected);
        assert!(!drafts.is_dirty());
        drafts.set("Title", "Alpha");
        assert!(!drafts.is_dirty());
        drafts.set("Title", "Changed");
        assert!(drafts.is_dirty());
        assert_eq!(
            drafts.updates().get("Title").map(String::as_str),
            Some("Changed")
        );
        assert_eq!(drafts.updates().len(), 1);
    }
}
