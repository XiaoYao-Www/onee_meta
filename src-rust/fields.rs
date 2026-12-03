//! Declarative editor configuration shared by every front end.
//!
//! The Python/PySide6 version keeps this data in
//! `src/view/tabs/info_editor_config.py`.  Keeping it in the portable crate
//! means a Linux or Android shell can render exactly the same ComicInfo schema
//! without depending on GPUI.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldKind {
    Text,
    Multiline,
    Integer,
    Choice(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug)]
pub struct FieldSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: FieldKind,
}

#[derive(Clone, Copy, Debug)]
pub struct SectionSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub fields: &'static [FieldSpec],
}

const BLACK_AND_WHITE: &[&str] = &["", "{保留}", "Unknown", "Yes", "No"];
const MANGA: &[&str] = &["", "{保留}", "Unknown", "Yes", "No", "YesAndRightToLeft"];
const AGE_RATING: &[&str] = &[
    "",
    "{保留}",
    "Unknown",
    "Adults Only 18+",
    "Early Childhood",
    "Everyone",
    "Everyone 10+",
    "G",
    "Kids to Adults",
    "M",
    "MA15+",
    "Mature 17+",
    "PG",
    "R18+",
    "Rating Pending",
    "Teen",
    "X18+",
];

pub const SECTIONS: &[SectionSpec] = &[
    SectionSpec {
        key: "書籍資訊",
        label: "書籍資訊",
        fields: &[
            FieldSpec {
                key: "Title",
                label: "標題",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Series",
                label: "系列名稱",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "SeriesGroup",
                label: "系列分組",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Genre",
                label: "風格類型",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Tags",
                label: "標籤",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Number",
                label: "集數編號",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Count",
                label: "總集數",
                kind: FieldKind::Integer,
            },
            FieldSpec {
                key: "Volume",
                label: "卷/冊號",
                kind: FieldKind::Integer,
            },
            FieldSpec {
                key: "PageCount",
                label: "頁數",
                kind: FieldKind::Integer,
            },
            FieldSpec {
                key: "Format",
                label: "格式描述",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Language",
                label: "語言",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "LanguageISO",
                label: "語言 (ISO 639)",
                kind: FieldKind::Text,
            },
        ],
    },
    SectionSpec {
        key: "替代版本",
        label: "替代版本",
        fields: &[
            FieldSpec {
                key: "AlternateSeries",
                label: "替代系列名稱",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "AlternateNumber",
                label: "替代集數",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "AlternateCount",
                label: "替代總集數",
                kind: FieldKind::Integer,
            },
        ],
    },
    SectionSpec {
        key: "內容摘要",
        label: "內容摘要",
        fields: &[
            FieldSpec {
                key: "Summary",
                label: "簡介",
                kind: FieldKind::Multiline,
            },
            FieldSpec {
                key: "Notes",
                label: "備註",
                kind: FieldKind::Multiline,
            },
            FieldSpec {
                key: "Review",
                label: "評論",
                kind: FieldKind::Multiline,
            },
        ],
    },
    SectionSpec {
        key: "角色與劇情",
        label: "角色與劇情",
        fields: &[
            FieldSpec {
                key: "Characters",
                label: "登場角色",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "MainCharacterOrTeam",
                label: "主角或主團隊",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "StoryArc",
                label: "故事主軸",
                kind: FieldKind::Multiline,
            },
            FieldSpec {
                key: "Locations",
                label: "地點",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Teams",
                label: "出場團隊",
                kind: FieldKind::Text,
            },
        ],
    },
    SectionSpec {
        key: "內容屬性",
        label: "內容屬性",
        fields: &[
            FieldSpec {
                key: "BlackAndWhite",
                label: "黑白色彩",
                kind: FieldKind::Choice(BLACK_AND_WHITE),
            },
            FieldSpec {
                key: "Manga",
                label: "是否為漫畫",
                kind: FieldKind::Choice(MANGA),
            },
            FieldSpec {
                key: "AgeRating",
                label: "年齡分級",
                kind: FieldKind::Choice(AGE_RATING),
            },
        ],
    },
    SectionSpec {
        key: "創作團隊",
        label: "創作團隊",
        fields: &[
            FieldSpec {
                key: "Writer",
                label: "作者",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Penciller",
                label: "畫者 (鉛筆)",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Inker",
                label: "墨線師",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Colorist",
                label: "上色師",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Letterer",
                label: "字體設計",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "CoverArtist",
                label: "封面設計",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Editor",
                label: "編輯",
                kind: FieldKind::Text,
            },
        ],
    },
    SectionSpec {
        key: "出版資訊",
        label: "出版資訊",
        fields: &[
            FieldSpec {
                key: "Publisher",
                label: "出版社",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Imprint",
                label: "品牌 / 出版系列",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Web",
                label: "網站",
                kind: FieldKind::Text,
            },
            FieldSpec {
                key: "Year",
                label: "出版年",
                kind: FieldKind::Integer,
            },
            FieldSpec {
                key: "Month",
                label: "出版月",
                kind: FieldKind::Integer,
            },
            FieldSpec {
                key: "Day",
                label: "出版日",
                kind: FieldKind::Integer,
            },
            FieldSpec {
                key: "ScanInformation",
                label: "掃描資訊",
                kind: FieldKind::Text,
            },
        ],
    },
];

pub fn all_fields() -> impl Iterator<Item = (&'static SectionSpec, &'static FieldSpec)> {
    SECTIONS
        .iter()
        .flat_map(|section| section.fields.iter().map(move |field| (section, field)))
}

pub fn is_keep(value: &str) -> bool {
    value == "{keep}" || value == "{保留}"
}

/// Whether a value is allowed by the original `SmartIntegerField`.
pub fn is_integer_input(value: &str) -> bool {
    let value = value.trim();
    value.is_empty()
        || value == "{}"
        || (value.starts_with('{')
            && value.ends_with('}')
            && value[1..value.len().saturating_sub(1)]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_'))
        || value.chars().all(|c| c.is_ascii_digit())
}
