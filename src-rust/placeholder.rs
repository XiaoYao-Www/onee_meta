//! The placeholder engine used while batch-writing metadata.
//!
//! Supports `{key}` and Python-style format specs for the common cases:
//! `{index:03d}`, `{index:d}`, `{file_name:.5s}`, `{file_name:>20s}`.

use crate::{
    domain::{ComicEntry, ComicInfo},
    fields::{FieldKind, SECTIONS},
};
use chrono::{Datelike, Local};

#[derive(Clone, Debug, Default)]
pub struct PlaceholderData {
    pub index: usize,
    pub order: usize,
    pub file_name: String,
    pub file_ext: String,
    pub parent_folder: String,
    pub year: String,
    pub month: String,
    pub day: String,
    pub date: String,
    pub clear_old_title: String,
    pub image_count: usize,
}

impl PlaceholderData {
    pub fn for_entry(entry: &ComicEntry, index: usize, order: usize) -> Self {
        let now = Local::now();
        Self {
            index,
            order,
            file_name: entry.file_name(),
            file_ext: entry.file_ext(),
            parent_folder: entry.parent_folder(),
            year: now.year().to_string(),
            month: format!("{:02}", now.month()),
            day: format!("{:02}", now.day()),
            date: now.format("%Y-%m-%d").to_string(),
            clear_old_title: entry.metadata.cleaned_title(),
            image_count: entry.image_count,
        }
    }

    fn get(&self, key: &str) -> Option<String> {
        Some(match key {
            "index" => self.index.to_string(),
            "order" => self.order.to_string(),
            "file_name" => self.file_name.clone(),
            "file_ext" => self.file_ext.clone(),
            "parent_folder" => self.parent_folder.clone(),
            "year" => self.year.clone(),
            "month" => self.month.clone(),
            "day" => self.day.clone(),
            "date" => self.date.clone(),
            "clear_old_title" => self.clear_old_title.clone(),
            "image_count" => self.image_count.to_string(),
            _ => return None,
        })
    }

    pub fn keys() -> &'static [&'static str] {
        &[
            "index",
            "order",
            "file_name",
            "file_ext",
            "parent_folder",
            "year",
            "month",
            "day",
            "date",
            "clear_old_title",
            "image_count",
        ]
    }
}

pub fn replace(text: &str, data: &PlaceholderData) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(open) = rest.find('{') {
        output.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('}') else {
            output.push_str(&rest[open..]);
            return output;
        };
        let inner = &after_open[..close];
        let (key, spec) = inner
            .split_once(':')
            .map(|(key, spec)| (key, Some(spec)))
            .unwrap_or((inner, None));

        if key.is_empty() || !key.chars().all(|c| c.is_alphanumeric() || c == '_') {
            output.push_str(&rest[open..open + close + 2]);
        } else if let Some(value) = data.get(key) {
            output.push_str(&format_value(&value, spec));
        } else {
            output.push_str(&rest[open..open + close + 2]);
        }
        rest = &after_open[close + 1..];
    }
    output.push_str(rest);
    output
}

fn format_value(value: &str, spec: Option<&str>) -> String {
    let Some(spec) = spec else {
        return value.to_owned();
    };
    if spec.is_empty() {
        return value.to_owned();
    }

    // Split alignment/fill from precision and type.  This intentionally
    // implements the subset used by the original documentation and UI.
    let (body, ty) = match spec.chars().last() {
        Some(last @ ('d' | 's')) => (&spec[..spec.len() - 1], Some(last)),
        _ => (spec, None),
    };
    let (precision, width_part) = if let Some((left, right)) = body.split_once('.') {
        (right.parse::<usize>().ok(), left)
    } else {
        (None, body)
    };
    let (align, width) = parse_width(width_part);
    let fill_zero = align == Some('0');
    let width = width.unwrap_or(0);

    let mut rendered = match ty {
        Some('d') => value.trim().parse::<i64>().unwrap_or(0).to_string(),
        _ => {
            let mut text = value.to_owned();
            if let Some(precision) = precision {
                text = text.chars().take(precision).collect();
            }
            text
        }
    };

    if rendered.chars().count() < width {
        let padding = width - rendered.chars().count();
        let numeric = ty == Some('d');
        match align {
            Some('>') => rendered = format!("{}{}", " ".repeat(padding), rendered),
            Some('^') => {
                let left = padding / 2;
                let right = padding - left;
                rendered = format!("{}{}{}", " ".repeat(left), rendered, " ".repeat(right));
            }
            _ if fill_zero => rendered = format!("{}{}", "0".repeat(padding), rendered),
            _ if numeric => rendered = format!("{}{}", " ".repeat(padding), rendered),
            _ => rendered = format!("{}{}", rendered, " ".repeat(padding)),
        }
    }
    rendered
}

fn parse_width(spec: &str) -> (Option<char>, Option<usize>) {
    let mut chars = spec.chars().peekable();
    let mut align = None;
    if let Some(first) = chars.peek().copied() {
        if matches!(first, '<' | '>' | '^' | '=') {
            align = Some(first);
            chars.next();
        } else if first == '0' {
            align = Some('0');
            chars.next();
        }
    }
    let width: String = chars.collect();
    (align, width.parse().ok())
}

/// Apply placeholders to the text-valued ComicInfo fields, returning a copy.
pub fn apply_to_metadata(metadata: &ComicInfo, data: &PlaceholderData) -> ComicInfo {
    let mut result = metadata.clone();
    for section in SECTIONS {
        for field in section.fields {
            if matches!(field.kind, FieldKind::Choice(_)) {
                continue;
            }
            if let Some(value) = result
                .fields
                .get_mut("base")
                .and_then(|base| base.get_mut(field.key))
            {
                *value = replace(value, data);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_and_strings() {
        let data = PlaceholderData {
            index: 5,
            order: 2,
            file_name: "abcdef".into(),
            ..Default::default()
        };
        assert_eq!(replace("{index:03d}", &data), "005");
        assert_eq!(replace("{index:3d}", &data), "  5");
        assert_eq!(replace("{index:d}", &data), "5");
        assert_eq!(replace("{file_name:.3s}", &data), "abc");
        assert_eq!(replace("{unknown}", &data), "{unknown}");
        assert_eq!(replace("{order}", &data), "2");
    }
}
