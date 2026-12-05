use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use gpui::{
    AnyElement, App, Application, Bounds, Context, Focusable, IntoElement, KeyDownEvent, ObjectFit,
    PathPromptOptions, Render, ScrollHandle, Styled, Timer, Window, WindowBounds, WindowOptions,
    div, img, prelude::*, px, rgb, rgba, size, uniform_list,
};
use onee_meta::{
    APP_NAME, APP_VERSION,
    calibre::{CalibreRuntime, MetadataResult},
    domain::{ComicEntry, ComicInfo},
    fields::{self, FieldKind, FieldSpec, SECTIONS},
    placeholder::{self, PlaceholderData},
    services::{self, WriteMode},
    settings::{self, Settings, SortKey, ThemeMode},
    translations::Translator,
};

use super::{
    components::{ButtonKind, button, empty_state, field_shell, panel, tag},
    model::{ComicId, DraftMode, EditorDrafts, LibraryState, values_differ},
    reader::ReaderWindow,
    theme::{
        CONTROL, LIBRARY_ROW, RADIUS_DIALOG, RADIUS_LG, RADIUS_MD, RADIUS_SM, SECTION_RAIL,
        SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_6, STATUSBAR, TOPBAR, Theme,
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StatusTone {
    Normal,
    Error,
    Success,
    Busy,
}

struct StatusState {
    text: String,
    tone: StatusTone,
}

impl Default for StatusState {
    fn default() -> Self {
        Self {
            text: "就緒".into(),
            tone: StatusTone::Normal,
        }
    }
}

#[derive(Clone, Debug)]
struct ReviewItem {
    id: ComicId,
    path: String,
    is_folder: bool,
    before: ComicInfo,
    after: ComicInfo,
    changed_fields: usize,
}

struct ReviewState {
    items: Vec<ReviewItem>,
    mode: WriteMode,
    backup: bool,
    acknowledged: bool,
}

#[derive(Clone)]
struct DragPayload {
    ids: Vec<String>,
    label: String,
}

struct DragPreview {
    label: String,
}

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(SPACE_3))
            .py(px(SPACE_1))
            .rounded(px(RADIUS_SM))
            .bg(rgb(0x202126))
            .border_1()
            .border_color(rgb(0xC74335))
            .text_sm()
            .text_color(rgb(0xF1EEE7))
            .child(self.label.clone())
    }
}

#[derive(Clone, Debug)]
enum SelectionAction {
    Select(String),
    Toggle(String),
    Extend(String),
    Clear,
}

enum Dialog {
    Review(ReviewState),
    Choice {
        field: &'static str,
        title: String,
        labels: Vec<String>,
        values: Vec<String>,
    },
    Sort,
    Discard {
        pending: SelectionAction,
    },
    Settings,
    Message {
        title: String,
        text: String,
        danger: bool,
    },
}

struct WriteResult {
    id: ComicId,
    before: ComicInfo,
    after: ComicInfo,
    outcome: Result<services::WriteOutcome, String>,
}

pub struct OneeMetaApp {
    pub(crate) settings: Settings,
    pub(crate) translator: Translator,
    focus_handle: gpui::FocusHandle,
    library: LibraryState,
    drafts: EditorDrafts,
    editors: HashMap<&'static str, gpui::Entity<crate::input::TextInput>>,
    choices: HashMap<&'static str, usize>,
    active_section: usize,
    search: gpui::Entity<crate::input::TextInput>,
    calibre_title: gpui::Entity<crate::input::TextInput>,
    calibre_author: gpui::Entity<crate::input::TextInput>,
    calibre_isbn: gpui::Entity<crate::input::TextInput>,
    settings_calibre: gpui::Entity<crate::input::TextInput>,
    settings_exts: gpui::Entity<crate::input::TextInput>,
    settings_allow: gpui::Entity<crate::input::TextInput>,
    calibre_results: Vec<MetadataResult>,
    calibre_status: String,
    calibre_loading: bool,
    calibre_field_selection: HashMap<usize, BTreeSet<String>>,
    dialog: Option<Dialog>,
    status: StatusState,
    scanning: bool,
    write_progress: Option<(usize, usize)>,
    last_undo: Option<Vec<(ComicId, ComicInfo)>>,
    syncing: bool,
    last_theme: Option<Theme>,
    library_scroll: ScrollHandle,
    library_scroll_2: ScrollHandle,
    form_scroll: ScrollHandle,
    calibre_scroll: ScrollHandle,
    window_width: f32,
    window_height: f32,
    focus_initialized: bool,
}

impl Focusable for OneeMetaApp {
    fn focus_handle(&self, _: &App) -> gpui::FocusHandle {
        self.focus_handle.clone()
    }
}

impl OneeMetaApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let settings = settings::load();
        let translator = Translator::load(&settings.lang);
        let mut editors = HashMap::new();
        for (_section, spec) in fields::all_fields() {
            let key = spec.key;
            let placeholder = match spec.kind {
                FieldKind::Integer => "保留原值",
                FieldKind::Multiline => "",
                _ => "",
            };
            let multiline = matches!(spec.kind, FieldKind::Multiline);
            let input = cx.new(|cx| {
                if multiline {
                    crate::input::TextInput::new_multiline(
                        placeholder,
                        rgb(0xF1EEE7).into(),
                        px(13.),
                        cx,
                    )
                } else {
                    crate::input::TextInput::new(placeholder, rgb(0xF1EEE7).into(), px(13.), cx)
                }
            });
            cx.subscribe(
                &input,
                move |this, _, event: &crate::input::TextInputEvent, cx| {
                    let crate::input::TextInputEvent::Changed(value) = event;
                    if this.syncing {
                        return;
                    }
                    this.drafts.set(key, value.clone());
                    this.status = StatusState {
                        text: "有未儲存的變更".into(),
                        tone: StatusTone::Normal,
                    };
                    cx.notify();
                },
            )
            .detach();
            editors.insert(spec.key, input);
        }

        let search = cx.new(|cx| {
            crate::input::TextInput::new(
                "搜尋標題、系列、路徑、標籤",
                rgb(0xF1EEE7).into(),
                px(13.),
                cx,
            )
        });
        cx.subscribe(
            &search,
            |this, _, event: &crate::input::TextInputEvent, cx| {
                let crate::input::TextInputEvent::Changed(value) = event;
                if this.syncing {
                    return;
                }
                this.library.query = value.clone();
                cx.notify();
            },
        )
        .detach();

        let calibre_title =
            cx.new(|cx| crate::input::TextInput::new("書名", rgb(0xF1EEE7).into(), px(13.), cx));
        let calibre_author =
            cx.new(|cx| crate::input::TextInput::new("作者", rgb(0xF1EEE7).into(), px(13.), cx));
        let calibre_isbn =
            cx.new(|cx| crate::input::TextInput::new("ISBN", rgb(0xF1EEE7).into(), px(13.), cx));
        let settings_calibre = cx.new(|cx| {
            crate::input::TextInput::new("Calibre 路徑", rgb(0xF1EEE7).into(), px(13.), cx)
        });
        settings_calibre.update(cx, |input, cx| {
            input.set_content(settings.calibre_path.clone(), cx)
        });
        let settings_exts = cx.new(|cx| {
            crate::input::TextInput::new("圖片副檔名", rgb(0xF1EEE7).into(), px(13.), cx)
        });
        settings_exts.update(cx, |input, cx| {
            input.set_content(settings.image_exts.join(", "), cx)
        });
        let settings_allow = cx
            .new(|cx| crate::input::TextInput::new("允許檔案", rgb(0xF1EEE7).into(), px(13.), cx));
        settings_allow.update(cx, |input, cx| {
            input.set_content(settings.allow_files.join(", "), cx)
        });

        let calibre_status = match CalibreRuntime::discover(&settings.calibre_path) {
            Ok(runtime) => format!("Calibre：{}", runtime.dir.display()),
            Err(_) => "找不到 Calibre；可在設定中指定，或使用內附可攜版。".into(),
        };

        let mut app = Self {
            settings,
            translator,
            focus_handle: cx.focus_handle(),
            library: LibraryState::default(),
            drafts: EditorDrafts::default(),
            editors,
            choices: HashMap::new(),
            active_section: 0,
            search,
            calibre_title,
            calibre_author,
            calibre_isbn,
            settings_calibre,
            settings_exts,
            settings_allow,
            calibre_results: Vec::new(),
            calibre_status,
            calibre_loading: false,
            calibre_field_selection: HashMap::new(),
            dialog: None,
            status: StatusState::default(),
            scanning: false,
            write_progress: None,
            last_undo: None,
            syncing: false,
            last_theme: None,
            library_scroll: ScrollHandle::new(),
            library_scroll_2: ScrollHandle::new(),
            form_scroll: ScrollHandle::new(),
            calibre_scroll: ScrollHandle::new(),
            window_width: 1280.,
            window_height: 840.,
            focus_initialized: false,
        };

        if let Some(root) = app.settings.last_library.clone()
            && root.is_dir()
        {
            app.scan_root(root, cx);
        }
        app
    }

    pub(crate) fn t(&self, source: &str) -> String {
        self.translator.t(source)
    }

    fn theme(&self, window: &Window) -> Theme {
        Theme::resolve(self.settings.theme, window.appearance())
    }

    fn selected(&self) -> Vec<&ComicEntry> {
        self.library.selected_comics()
    }

    fn selected_count(&self) -> usize {
        self.library.selected.len()
    }

    fn dirty(&self) -> bool {
        self.drafts.is_dirty()
    }

    fn save_settings(&mut self, cx: &mut Context<Self>) {
        self.settings.last_library = if self.library.root.as_os_str().is_empty() {
            self.settings.last_library.clone()
        } else {
            Some(self.library.root.clone())
        };
        if let Err(error) = settings::save(&self.settings) {
            self.status = StatusState {
                text: format!("無法儲存設定：{error}"),
                tone: StatusTone::Error,
            };
        }
        cx.notify();
    }

    fn sync_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let theme = self.theme(window);
        if self.last_theme == Some(theme) {
            return;
        }
        self.last_theme = Some(theme);
        for input in self.editors.values() {
            input.update(cx, |input, cx| input.set_text_color(theme.text_color(), cx));
        }
        for input in [
            &self.search,
            &self.calibre_title,
            &self.calibre_author,
            &self.calibre_isbn,
            &self.settings_calibre,
            &self.settings_exts,
            &self.settings_allow,
        ] {
            input.update(cx, |input, cx| input.set_text_color(theme.text_color(), cx));
        }
    }

    fn open_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dirty() {
            self.status = StatusState {
                text: "有未儲存的變更；請先寫入或按 Esc 放棄。".into(),
                tone: StatusTone::Error,
            };
            cx.notify();
            return;
        }
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("選擇漫畫資料夾".into()),
        });
        let _ = window;
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                this.update(cx, |this, cx| this.scan_root(path, cx)).ok();
            }
        })
        .detach();
    }

    fn rescan(&mut self, cx: &mut Context<Self>) {
        if self.dirty() {
            self.status = StatusState {
                text: "有未儲存的變更；請先寫入或按 Esc 放棄。".into(),
                tone: StatusTone::Error,
            };
            cx.notify();
            return;
        }
        if self.library.root.is_dir() {
            self.scan_root(self.library.root.clone(), cx);
        }
    }

    fn scan_root(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        if !root.is_dir() {
            self.status = StatusState {
                text: format!("資料夾不存在：{}", root.display()),
                tone: StatusTone::Error,
            };
            return;
        }
        let settings = self.settings.clone();
        let cache = settings::cache_dir();
        self.scanning = true;
        self.status = StatusState {
            text: "正在掃描漫畫資料夾…".into(),
            tone: StatusTone::Busy,
        };
        let scan_path = root.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { services::scan_library(&root, &settings, &cache) })
                .await;
            this.update(cx, |this, cx| {
                this.scanning = false;
                match result {
                    Ok(comics) => {
                        let count = comics.len();
                        this.library.replace(scan_path.clone(), comics);
                        this.library.set_sort(this.settings.sort);
                        this.active_section = 0;
                        this.reset_editor(cx);
                        this.status = StatusState {
                            text: format!("已載入 {count} 本漫畫"),
                            tone: StatusTone::Success,
                        };
                        this.save_settings(cx);
                    }
                    Err(error) => {
                        this.status = StatusState {
                            text: format!("掃描失敗：{error}"),
                            tone: StatusTone::Error,
                        };
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn reset_editor(&mut self, cx: &mut Context<Self>) {
        self.drafts.reset();
        self.calibre_results.clear();
        self.calibre_field_selection.clear();
        self.sync_fields(cx);
    }

    fn after_selection(&mut self, cx: &mut Context<Self>) {
        let selected: Vec<ComicEntry> = self
            .library
            .selected_comics()
            .into_iter()
            .cloned()
            .collect();
        let selected_refs: Vec<&ComicEntry> = selected.iter().collect();
        self.drafts.load(&selected_refs);
        self.active_section = 0;
        self.status = if selected.is_empty() {
            StatusState::default()
        } else {
            StatusState {
                text: format!("已選取 {} 本漫畫", selected.len()),
                tone: StatusTone::Normal,
            }
        };
        self.sync_fields(cx);
    }

    fn sync_fields(&mut self, cx: &mut Context<Self>) {
        self.syncing = true;
        let selected_count = self.selected_count();
        for (_section, spec) in fields::all_fields() {
            let mode = self.drafts.mode(spec.key);
            if let FieldKind::Choice(options) = spec.kind {
                let value = self.drafts.value(spec.key);
                let index = if mode == DraftMode::Keep {
                    options
                        .iter()
                        .position(|option| *option == "{保留}")
                        .unwrap_or(1)
                } else if mode == DraftMode::Clear || value.is_empty() {
                    0
                } else {
                    options
                        .iter()
                        .position(|option| *option == value)
                        .unwrap_or(0)
                };
                self.choices.insert(spec.key, index);
                continue;
            }
            if let Some(input) = self.editors.get(spec.key) {
                input.update(cx, |input, cx| {
                    input.set_content(self.drafts.value(spec.key).to_owned(), cx);
                    let placeholder = if selected_count > 1 && mode == DraftMode::Keep {
                        "保留原值"
                    } else if matches!(spec.kind, FieldKind::Integer) {
                        "輸入數字或 {index:03d}"
                    } else {
                        ""
                    };
                    input.set_placeholder(placeholder, cx);
                });
            }
        }
        self.syncing = false;
    }

    fn on_row_click(
        &mut self,
        id: &str,
        event: &gpui::ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (modifiers, count) = match event {
            gpui::ClickEvent::Mouse(event) => (event.down.modifiers, event.up.click_count),
            gpui::ClickEvent::Keyboard(_) => (gpui::Modifiers::default(), 1),
        };
        if count >= 2 && self.library.selected.len() == 1 {
            self.open_reader(cx);
            return;
        }
        let action = if modifiers.shift {
            SelectionAction::Extend(id.to_owned())
        } else if modifiers.control {
            SelectionAction::Toggle(id.to_owned())
        } else {
            SelectionAction::Select(id.to_owned())
        };
        if !self.selection_would_change(&action) {
            return;
        }
        if self.dirty() {
            self.dialog = Some(Dialog::Discard { pending: action });
            cx.notify();
            return;
        }
        self.apply_selection(action, cx);
        cx.notify();
    }

    fn selection_would_change(&self, action: &SelectionAction) -> bool {
        match action {
            SelectionAction::Select(id) => {
                !(self.library.selected.len() == 1 && self.library.selected.contains(id))
            }
            SelectionAction::Toggle(id) => {
                !self.library.selected.is_empty() || !self.library.selected.contains(id)
            }
            SelectionAction::Extend(id) => {
                self.library.selected.is_empty() || !self.library.selected.contains(id)
            }
            SelectionAction::Clear => !self.library.selected.is_empty(),
        }
    }

    fn move_dragged_before(&mut self, ids: &[String], target: &str, cx: &mut Context<Self>) {
        if self.library.reorder_before(ids, target) {
            self.finish_drag(cx);
        }
    }

    fn move_dragged_to_end(&mut self, ids: &[String], cx: &mut Context<Self>) {
        if self.library.reorder_to_end(ids) {
            self.finish_drag(cx);
        }
    }

    fn finish_drag(&mut self, cx: &mut Context<Self>) {
        self.library.sort = SortKey::Manual;
        self.settings.sort = SortKey::Manual;
        let _ = settings::save(&self.settings);
        self.status = StatusState {
            text: "已更新手動排序".into(),
            tone: StatusTone::Success,
        };
        cx.notify();
    }

    fn apply_selection(&mut self, action: SelectionAction, cx: &mut Context<Self>) {
        match action {
            SelectionAction::Select(id) => self.library.select_only(id),
            SelectionAction::Toggle(id) => self.library.toggle(id),
            SelectionAction::Extend(id) => self.library.extend_to(id),
            SelectionAction::Clear => {
                self.library.selected.clear();
                self.library.anchor = None;
            }
        }
        self.after_selection(cx);
    }

    fn clear_field(&mut self, key: &'static str, cx: &mut Context<Self>) {
        self.drafts.clear(key);
        self.sync_fields(cx);
        cx.notify();
    }

    fn keep_field(&mut self, key: &'static str, cx: &mut Context<Self>) {
        self.drafts.keep(key);
        self.sync_fields(cx);
        cx.notify();
    }

    fn choose_field_option(&mut self, key: &'static str, value: &str, cx: &mut Context<Self>) {
        if value == "{保留}" {
            self.drafts.keep(key);
        } else if value.is_empty() {
            self.drafts.clear(key);
        } else {
            self.drafts.set(key, value);
        }
        self.sync_fields(cx);
        cx.notify();
    }

    fn open_field_choice(&mut self, spec: &'static FieldSpec, cx: &mut Context<Self>) {
        let FieldKind::Choice(options) = spec.kind else {
            return;
        };
        self.dialog = Some(Dialog::Choice {
            field: spec.key,
            title: self.t(spec.label),
            labels: options
                .iter()
                .map(|option| {
                    if option.is_empty() {
                        "清除".to_owned()
                    } else if *option == "{保留}" {
                        "保留原值（不改動）".to_owned()
                    } else {
                        (*option).to_owned()
                    }
                })
                .collect(),
            values: options.iter().map(|option| (*option).to_owned()).collect(),
        });
        cx.notify();
    }

    fn validate_drafts(&self) -> HashMap<&'static str, String> {
        let mut errors = HashMap::new();
        for (_section, spec) in fields::all_fields() {
            if self.drafts.mode(spec.key) == DraftMode::Keep {
                continue;
            }
            let value = self.drafts.value(spec.key).trim();
            if value.is_empty() || value.starts_with('{') {
                continue;
            }
            match spec.kind {
                FieldKind::Integer => {
                    if value.parse::<i64>().is_err() {
                        errors.insert(spec.key, "請輸入整數".to_owned());
                    } else if matches!(spec.key, "Month") {
                        let month = value.parse::<i64>().unwrap_or(0);
                        if !(1..=12).contains(&month) {
                            errors.insert(spec.key, "月份需介於 1–12".to_owned());
                        }
                    } else if matches!(spec.key, "Day") {
                        let day = value.parse::<i64>().unwrap_or(0);
                        if !(1..=31).contains(&day) {
                            errors.insert(spec.key, "日期需介於 1–31".to_owned());
                        }
                    }
                }
                FieldKind::Text if spec.key == "Web" && !value.starts_with("http") => {
                    errors.insert(spec.key, "網址需以 http:// 或 https:// 開頭".to_owned());
                }
                _ => {}
            }
        }
        errors
    }

    fn open_review(&mut self, mode: WriteMode, cx: &mut Context<Self>) {
        let selected = self
            .library
            .selected_comics()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        if selected.is_empty() {
            return;
        }
        if mode == WriteMode::MetadataOnly && !self.dirty() {
            return;
        }
        if !self.validate_drafts().is_empty() {
            self.status = StatusState {
                text: "有欄位格式不正確，請先修正".into(),
                tone: StatusTone::Error,
            };
            return;
        }
        let updates = self.drafts.updates();
        let display_order = self.library.order.clone();
        let mut items = Vec::new();
        for (order_index, comic) in selected.iter().enumerate() {
            let absolute_index = display_order
                .iter()
                .position(|id| *id == comic.id)
                .map(|index| index + 1)
                .unwrap_or(order_index + 1);
            let placeholders = PlaceholderData::for_entry(comic, absolute_index, order_index + 1);
            let mut edited = ComicInfo::default();
            for (key, value) in &updates {
                edited.set(key, value.clone());
            }
            let processed = placeholder::apply_to_metadata(&edited, &placeholders);
            let mut after = comic.metadata.clone();
            after.merge_base(processed.base());
            items.push(ReviewItem {
                id: comic.id.clone(),
                path: comic.comic_path.clone(),
                is_folder: !comic.is_compressed,
                before: comic.metadata.clone(),
                after,
                changed_fields: updates.len(),
            });
        }
        self.dialog = Some(Dialog::Review(ReviewState {
            items,
            mode,
            backup: self.settings.backup_before_write,
            acknowledged: false,
        }));
        cx.notify();
    }

    fn execute_review(&mut self, review: ReviewState, cx: &mut Context<Self>) {
        if review.mode == WriteMode::ConvertToCbz && !review.acknowledged {
            return;
        }
        let root = self.library.root.clone();
        let selected = self.library.selected_ids();
        let mut jobs = Vec::new();
        for item in review.items {
            if !selected.contains(&item.id) {
                continue;
            }
            if let Some(comic) = self.library.comic(&item.id) {
                let mut entry = comic.clone();
                entry.metadata = item.after.clone();
                jobs.push((item, entry));
            }
        }
        let total = jobs.len();
        if total == 0 {
            return;
        }
        let backup = review.backup;
        let mode = review.mode;
        let progress = Arc::new(AtomicUsize::new(0));
        let done = Arc::new(AtomicBool::new(false));
        let results: Arc<Mutex<Vec<WriteResult>>> = Arc::new(Mutex::new(Vec::new()));
        let progress_thread = progress.clone();
        let done_thread = done.clone();
        let results_thread = results.clone();
        self.dialog = None;
        self.write_progress = Some((0, total));
        self.status = StatusState {
            text: format!("寫入中 0/{total}"),
            tone: StatusTone::Busy,
        };

        std::thread::spawn(move || {
            let mut output = Vec::new();
            for (index, (item, entry)) in jobs.into_iter().enumerate() {
                if backup {
                    let _ = services::backup_metadata(&root, &entry);
                }
                let outcome = match mode {
                    WriteMode::MetadataOnly => services::write_metadata_in_place(&root, &entry),
                    WriteMode::ConvertToCbz => services::convert_to_cbz(&root, &entry),
                }
                .map_err(|error| error.to_string());
                output.push(WriteResult {
                    id: item.id,
                    before: item.before,
                    after: item.after,
                    outcome,
                });
                progress_thread.store(index + 1, Ordering::SeqCst);
            }
            *results_thread.lock().unwrap() = output;
            done_thread.store(true, Ordering::SeqCst);
        });

        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(50)).await;
                let current = progress.load(Ordering::SeqCst);
                let finished = done.load(Ordering::SeqCst);
                this.update(cx, |this, cx| {
                    this.write_progress = Some((current, total));
                    this.status = StatusState {
                        text: format!("寫入中 {current}/{total}"),
                        tone: StatusTone::Busy,
                    };
                    cx.notify();
                })
                .ok();
                if finished {
                    break;
                }
            }
            let results = results.lock().unwrap().drain(..).collect::<Vec<_>>();
            this.update(cx, |this, cx| {
                this.write_progress = None;
                let mut failures = Vec::new();
                let mut undo = Vec::new();
                for result in results {
                    match result.outcome {
                        Ok(outcome) => {
                            if let Some(comic) = this.library.comic_mut(&result.id) {
                                comic.comic_path = outcome.comic_path;
                                comic.full_path = outcome.full_path;
                                comic.comic_info_path = outcome.comic_info_path;
                                comic.is_compressed = true;
                                comic.metadata = result.after;
                            }
                            if mode == WriteMode::MetadataOnly {
                                undo.push((result.id, result.before));
                            }
                        }
                        Err(error) => failures.push((result.id, error)),
                    }
                }
                this.last_undo = if undo.is_empty() { None } else { Some(undo) };
                let selected: Vec<ComicEntry> = this
                    .library
                    .selected_comics()
                    .into_iter()
                    .cloned()
                    .collect();
                let selected_refs: Vec<&ComicEntry> = selected.iter().collect();
                this.drafts.load(&selected_refs);
                this.sync_fields(cx);
                if failures.is_empty() {
                    this.status = StatusState {
                        text: format!("已寫入 {total} 本漫畫"),
                        tone: StatusTone::Success,
                    };
                } else {
                    this.status = StatusState {
                        text: format!("{} 本寫入失敗", failures.len()),
                        tone: StatusTone::Error,
                    };
                    this.dialog = Some(Dialog::Message {
                        title: "部分寫入失敗".into(),
                        text: failures
                            .into_iter()
                            .map(|(id, error)| format!("{id}: {error}"))
                            .collect::<Vec<_>>()
                            .join("\n"),
                        danger: true,
                    });
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn undo_last_write(&mut self, cx: &mut Context<Self>) {
        let Some(entries) = self.last_undo.take() else {
            return;
        };
        let root = self.library.root.clone();
        let mut failed = 0;
        for (id, metadata) in entries {
            if let Some(comic) = self.library.comic(&id) {
                let mut entry = comic.clone();
                entry.metadata = metadata;
                if services::write_metadata_in_place(&root, &entry).is_err() {
                    failed += 1;
                }
            }
        }
        let selected: Vec<ComicEntry> = self
            .library
            .selected_comics()
            .into_iter()
            .cloned()
            .collect();
        let selected_refs: Vec<&ComicEntry> = selected.iter().collect();
        self.drafts.load(&selected_refs);
        self.sync_fields(cx);
        self.status = if failed == 0 {
            StatusState {
                text: "已復原上一次中繼資料寫入".into(),
                tone: StatusTone::Success,
            }
        } else {
            StatusState {
                text: format!("復原時有 {failed} 本失敗"),
                tone: StatusTone::Error,
            }
        };
        cx.notify();
    }

    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.dialog = Some(Dialog::Settings);
        cx.notify();
    }

    fn apply_settings_paths(&mut self, cx: &mut Context<Self>) {
        let calibre = self.settings_calibre.read(cx).content();
        let exts = split_csv(&self.settings_exts.read(cx).content())
            .into_iter()
            .map(|value| {
                if value.starts_with('.') {
                    value
                } else {
                    format!(".{value}")
                }
            })
            .collect::<Vec<_>>();
        let allow = split_csv(&self.settings_allow.read(cx).content());
        self.settings.calibre_path = calibre.clone();
        self.settings.image_exts = exts.clone();
        self.settings.allow_files = allow.clone();
        let _ = settings::save(&self.settings);
        self.settings_calibre
            .update(cx, |input, cx| input.set_content(calibre, cx));
        self.settings_exts
            .update(cx, |input, cx| input.set_content(exts.join(", "), cx));
        self.settings_allow
            .update(cx, |input, cx| input.set_content(allow.join(", "), cx));
        self.status = StatusState {
            text: "設定已儲存".into(),
            tone: StatusTone::Success,
        };
        cx.notify();
    }

    fn open_reader(&mut self, cx: &mut Context<Self>) {
        let selected = self.library.selected_comics();
        if selected.len() != 1 {
            return;
        }
        let entry = selected[0].clone();
        let settings = self.settings.clone();
        let translator = self.translator.clone();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1100.), px(800.)),
                cx,
            ))),
            window_min_size: Some(size(px(640.), px(480.))),
            ..Default::default()
        };
        if let Ok(window) = cx.open_window(options, |_, cx| {
            cx.new(|cx| ReaderWindow::new(entry.clone(), settings.clone(), translator.clone(), cx))
        }) {
            window
                .update(cx, |_, window, _| {
                    window.set_window_title("Onee Meta — 閱讀器");
                })
                .ok();
        }
    }

    fn run_calibre_search(&mut self, cx: &mut Context<Self>) {
        let title = self.calibre_title.read(cx).content();
        let author = self.calibre_author.read(cx).content();
        let isbn = self.calibre_isbn.read(cx).content();
        if title.trim().is_empty() && author.trim().is_empty() && isbn.trim().is_empty() {
            self.calibre_status = "請先輸入書名、作者或 ISBN。".into();
            cx.notify();
            return;
        }
        let custom = self.settings.calibre_path.clone();
        let allowed = self.settings.selected_plugins.clone();
        self.calibre_loading = true;
        self.calibre_status = "正在搜尋 Calibre 外掛…".into();
        self.calibre_results.clear();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let runtime = CalibreRuntime::discover(&custom)?;
                    runtime.fetch_metadata(
                        (!title.trim().is_empty()).then_some(title.as_str()),
                        (!author.trim().is_empty()).then_some(author.as_str()),
                        (!isbn.trim().is_empty()).then_some(isbn.as_str()),
                        &allowed,
                        30,
                    )
                })
                .await;
            this.update(cx, |this, cx| {
                this.calibre_loading = false;
                match result {
                    Ok(results) => {
                        this.calibre_status = if results.is_empty() {
                            "搜尋無結果。".into()
                        } else {
                            format!("找到 {} 筆結果", results.len())
                        };
                        this.calibre_results = results;
                        this.calibre_field_selection.clear();
                    }
                    Err(error) => {
                        this.calibre_status = format!("Calibre 搜尋失敗：{error}");
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn apply_calibre_result(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(result) = self.calibre_results.get(index).cloned() else {
            return;
        };
        let selection = self
            .calibre_field_selection
            .get(&index)
            .cloned()
            .unwrap_or_else(|| calibre_all_fields(&result));
        for key in selection {
            let (target, value) = match key.as_str() {
                "Title" => ("Title", result.get("Title")),
                "Author(s)" => ("Writer", result.get("Author(s)")),
                "Publisher" => ("Publisher", result.get("Publisher")),
                "Languages" => ("Language", result.get("Languages")),
                "Identifiers" => ("Notes", result.get("Identifiers")),
                "Tags" => ("Tags", result.get("Tags")),
                _ => continue,
            };
            if !value.trim().is_empty() {
                self.drafts.set(target, value.to_owned());
                if let Some(input) = self.editors.get(target) {
                    input.update(cx, |input, cx| input.set_content(value.to_owned(), cx));
                }
            }
        }
        self.status = StatusState {
            text: "已套用 Calibre 欄位到草稿".into(),
            tone: StatusTone::Success,
        };
        cx.notify();
    }

    fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let control = event.keystroke.modifiers.control;
        if key == "escape" {
            if self.dialog.is_some() {
                self.close_dialog(cx);
            } else if !self.library.query.is_empty() {
                self.library.query.clear();
                self.search
                    .update(cx, |input, cx| input.set_content("", cx));
                cx.notify();
            } else if self.dirty() {
                self.dialog = Some(Dialog::Discard {
                    pending: SelectionAction::Clear,
                });
                cx.notify();
            } else {
                self.library.selected.clear();
                self.after_selection(cx);
            }
            return;
        }
        if control && key == "s" {
            self.open_review(WriteMode::MetadataOnly, cx);
            return;
        }
        if control && key == "o" {
            self.open_library(window, cx);
            return;
        }
        if control && key == "r" {
            self.rescan(cx);
            return;
        }
        if control && key == "f" {
            window.focus(&self.search.read(cx).focus_handle(cx));
            return;
        }
        if (control && (key == "," || key == "comma")) || key == "f2" {
            self.open_settings(cx);
            return;
        }
        if control && key == "z" && self.dialog.is_none() {
            if self.dirty() {
                self.status = StatusState {
                    text: "草稿復原尚未支援；可個別按「清除」或「保留原值」。".into(),
                    tone: StatusTone::Normal,
                };
                cx.notify();
            } else if self.last_undo.is_some() {
                self.undo_last_write(cx);
            }
            return;
        }
        if self.dialog.is_none() && (key == "down" || key == "up") {
            let visible = self.library.visible_ids();
            if !visible.is_empty() {
                let current = visible
                    .iter()
                    .position(|id| self.library.selected.contains(id));
                let next = if key == "down" {
                    current
                        .map(|index| (index + 1).min(visible.len() - 1))
                        .unwrap_or(0)
                } else {
                    current.map(|index| index.saturating_sub(1)).unwrap_or(0)
                };
                if self.dirty() {
                    self.dialog = Some(Dialog::Discard {
                        pending: SelectionAction::Select(visible[next].clone()),
                    });
                } else {
                    self.library.select_only(visible[next].clone());
                    self.after_selection(cx);
                }
                cx.notify();
            }
            return;
        }
        if control {
            if let Some(index) = key
                .parse::<usize>()
                .ok()
                .and_then(|value| value.checked_sub(1))
            {
                let max = SECTIONS.len() + 1;
                if index <= max {
                    self.active_section = index;
                    cx.notify();
                }
                return;
            }
        }
        if key == "enter" && self.dialog.is_none() {
            self.open_reader(cx);
        }
    }

    fn render_topbar(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let sort_label = match self.library.sort {
            SortKey::Manual => "手動",
            SortKey::Filename => "檔名",
            SortKey::Issue => "集數",
            SortKey::DateAdded => "加入時間",
        };
        let folder_label = if self.library.root.as_os_str().is_empty() {
            "選擇資料夾".to_owned()
        } else {
            self.library
                .root
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("漫畫庫")
                .to_owned()
        };
        let review_label = if self.dirty() {
            format!("檢視 ({})", self.drafts.dirty_count())
        } else {
            "檢視".to_owned()
        };
        let can_review = self.dirty() && self.selected_count() > 0;
        let left = div()
            .absolute()
            .left(px(SPACE_4))
            .top(px(10.))
            .flex()
            .items_center()
            .gap(px(SPACE_2))
            .child(
                div()
                    .id("library-button")
                    .h(px(CONTROL))
                    .flex_none()
                    .px(px(SPACE_3))
                    .flex()
                    .items_center()
                    .gap(px(SPACE_2))
                    .rounded(px(RADIUS_MD))
                    .bg(rgb(theme.surface_raised))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(theme.surface_hover)))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child(folder_label),
                    )
                    .child(div().text_xs().text_color(rgb(theme.text_faint)).child("▾"))
                    .on_click(cx.listener(|this, _, window, cx| this.open_library(window, cx))),
            )
            .child(
                div()
                    .h(px(CONTROL))
                    .w(px(320.))
                    .px(px(SPACE_2))
                    .rounded(px(RADIUS_MD))
                    .bg(rgb(theme.canvas))
                    .border_1()
                    .border_color(rgb(theme.border))
                    .flex()
                    .items_center()
                    .child(self.search.clone()),
            );
        let right = div()
            .absolute()
            .left(px((self.window_width - 340.).max(0.)))
            .top(px(10.))
            .flex()
            .items_center()
            .gap(px(SPACE_2))
            .child(
                div()
                    .id("sort-button")
                    .h(px(CONTROL))
                    .flex_none()
                    .px(px(SPACE_3))
                    .flex()
                    .items_center()
                    .gap(px(SPACE_2))
                    .rounded(px(RADIUS_MD))
                    .text_sm()
                    .text_color(rgb(theme.text_muted))
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(theme.surface_hover)))
                    .child(sort_label)
                    .child("▾")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialog = Some(Dialog::Sort);
                        cx.notify();
                    })),
            )
            .child(
                button(theme, "設定", ButtonKind::Ghost, true)
                    .id("settings-button")
                    .flex_none()
                    .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
            )
            .child(
                button(theme, review_label, ButtonKind::Primary, can_review)
                    .id("review-button")
                    .flex_none()
                    .on_click(
                        cx.listener(|this, _, _, cx| this.open_review(WriteMode::MetadataOnly, cx)),
                    ),
            );
        div()
            .relative()
            .w(px(self.window_width))
            .h(px(TOPBAR))
            .flex_none()
            .overflow_hidden()
            .border_b_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .child(left)
            .child(right)
            .into_any_element()
    }
    #[allow(dead_code)]
    fn render_top_actions(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let sort_label = match self.library.sort {
            SortKey::Manual => "手動",
            SortKey::Filename => "檔名",
            SortKey::Issue => "集數",
            SortKey::DateAdded => "加入時間",
        };
        let review_label = if self.dirty() {
            format!("檢視變更 ({})", self.drafts.dirty_count())
        } else {
            "檢視變更".to_owned()
        };
        div()
            .absolute()
            .top(px(10.))
            .right(px(SPACE_4))
            .flex()
            .items_center()
            .gap(px(SPACE_2))
            .child(
                div()
                    .id("sort-button-fixed")
                    .h(px(CONTROL))
                    .flex_none()
                    .px(px(SPACE_3))
                    .flex()
                    .items_center()
                    .gap(px(SPACE_2))
                    .rounded(px(RADIUS_MD))
                    .text_sm()
                    .text_color(rgb(theme.text_muted))
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(theme.surface_hover)))
                    .child(sort_label)
                    .child("▾")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dialog = Some(Dialog::Sort);
                        cx.notify();
                    })),
            )
            .child(
                button(theme, "設定", ButtonKind::Ghost, true)
                    .id("settings-button-fixed")
                    .flex_none()
                    .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
            )
            .child(
                button(
                    theme,
                    review_label,
                    ButtonKind::Primary,
                    self.dirty() && self.selected_count() > 0,
                )
                .id("review-button-fixed")
                .flex_none()
                .on_click(
                    cx.listener(|this, _, _, cx| this.open_review(WriteMode::MetadataOnly, cx)),
                ),
            )
            .into_any_element()
    }

    fn render_library_row(
        &self,
        list_id: &'static str,
        index: usize,
        id: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(comic) = self.library.comic(id) else {
            return div().into_any_element();
        };
        let theme = self
            .last_theme
            .unwrap_or_else(|| Theme::resolve(self.settings.theme, gpui::WindowAppearance::Dark));
        let selected = self.library.selected.contains(id);
        let title = if comic.metadata.title().is_empty() {
            comic
                .full_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(&comic.comic_path)
                .to_owned()
        } else {
            comic.metadata.title().to_owned()
        };
        let series = comic.metadata.get("Series");
        let number = comic.metadata.get("Number");
        let meta = if series.is_empty() {
            format!("{} 頁", comic.image_count)
        } else if number.is_empty() {
            series.to_owned()
        } else {
            format!("{series} · #{number}")
        };
        let cover = comic.first_image.as_ref().map(|path| {
            div()
                .w(px(40.))
                .h(px(56.))
                .flex_none()
                .overflow_hidden()
                .rounded(px(RADIUS_SM))
                .border_1()
                .border_color(rgba(0xffffff1a))
                .child(
                    img(path.clone())
                        .object_fit(ObjectFit::Cover)
                        .w_full()
                        .h_full(),
                )
                .into_any_element()
        });
        let cover = cover.unwrap_or_else(|| {
            div()
                .w(px(40.))
                .h(px(56.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_SM))
                .bg(rgb(theme.surface_pressed))
                .text_xs()
                .text_color(rgb(theme.text_faint))
                .child("IMG")
                .into_any_element()
        });
        let has_xml = comic.comic_info_path.is_some();
        let drag_target = id.to_owned();
        let click_id = id.to_owned();
        let drag_ids = if selected {
            self.library.selected_ids()
        } else {
            vec![id.to_owned()]
        };
        let drag_label = if drag_ids.len() > 1 {
            format!("移動 {} 本", drag_ids.len())
        } else {
            title.clone()
        };
        let payload = DragPayload {
            ids: drag_ids,
            label: drag_label,
        };
        div()
            .id(gpui::ElementId::named_usize(list_id, index))
            .h(px(LIBRARY_ROW))
            .w_full()
            .flex()
            .items_center()
            .gap(px(SPACE_2))
            .border_b_1()
            .border_color(rgb(theme.border))
            .bg(if selected {
                rgb(theme.surface_raised)
            } else {
                rgb(theme.surface)
            })
            .hover(move |style| style.bg(rgb(theme.surface_hover)))
            .drag_over::<DragPayload>(move |style, _, _, _| style.bg(rgb(theme.surface_pressed)))
            .child(div().w(px(2.)).h_full().bg(if selected {
                rgb(theme.accent)
            } else {
                rgba(0x00000000)
            }))
            .child(div().pl(px(SPACE_2)).child(cover))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .truncate()
                            .text_sm()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(rgb(theme.text))
                            .child(title),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child(meta),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(2.))
                    .pr(px(SPACE_2))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_faint))
                            .child(format!("{}p", comic.image_count)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(if has_xml {
                                rgb(theme.success)
                            } else {
                                rgb(theme.warning)
                            })
                            .child(if has_xml { "XML" } else { "無 XML" }),
                    ),
            )
            .on_drag(payload, |payload: &DragPayload, _, _, cx| {
                cx.new(|_| DragPreview {
                    label: payload.label.clone(),
                })
            })
            .on_drop(cx.listener(move |this, payload: &DragPayload, _, cx| {
                this.move_dragged_before(&payload.ids, &drag_target, cx)
            }))
            .on_click(cx.listener(move |this, event, window, cx| {
                this.on_row_click(&click_id, event, window, cx)
            }))
            .into_any_element()
    }

    fn render_list(
        &self,
        list_id: &'static str,
        ids: &[String],
        _scroll: &ScrollHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ids = ids.to_vec();
        uniform_list(
            list_id,
            ids.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                range
                    .map(|index| this.render_library_row(list_id, index, &ids[index], cx))
                    .collect::<Vec<_>>()
            }),
        )
        .h_full()
        .w_full()
        .into_any_element()
    }

    fn render_library(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let visible = self.library.visible_ids();
        let count = self.library.comics.len();
        let selected = self.selected_count();
        let hidden = self.library.hidden_selected_count();
        let list = if visible.is_empty() {
            if self.library.root.as_os_str().is_empty() {
                empty_state(
                    theme,
                    "尚未選擇漫畫資料夾",
                    "選擇一個包含漫畫的資料夾開始整理。",
                )
                .into_any_element()
            } else if !self.library.query.is_empty() {
                empty_state(theme, "沒有符合條件的漫畫", "清除搜尋或改用其他關鍵字。")
                    .into_any_element()
            } else {
                empty_state(
                    theme,
                    "此資料夾沒有漫畫",
                    "支援資料夾、ZIP 與 CBZ；可重新掃描或選擇其他資料夾。",
                )
                .into_any_element()
            }
        } else if self.settings.dual_comic_layout == 0 {
            div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .child(self.render_list("library-list-1", &visible, &self.library_scroll, cx))
                .into_any_element()
        } else {
            let first = div()
                .flex_1()
                .min_h(px(0.))
                .min_w(px(0.))
                .flex()
                .overflow_hidden()
                .bg(rgb(theme.surface))
                .child(self.render_list("library-list-1", &visible, &self.library_scroll, cx));
            let second = div()
                .flex_1()
                .min_h(px(0.))
                .min_w(px(0.))
                .flex()
                .overflow_hidden()
                .bg(rgb(theme.surface))
                .child(self.render_list("library-list-2", &visible, &self.library_scroll_2, cx));
            let split = if self.settings.dual_comic_layout == 1 {
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .flex()
                    .gap(px(1.))
                    .bg(rgb(theme.border))
                    .child(first)
                    .child(second)
            } else {
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .bg(rgb(theme.border))
                    .child(first)
                    .child(second)
            };
            split.into_any_element()
        };

        div()
            .w(px(self.settings.library_pane_width))
            .flex_none()
            .flex()
            .flex_col()
            .overflow_hidden()
            .border_r_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .child(
                div()
                    .h(px(44.))
                    .flex_none()
                    .px(px(SPACE_3))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child("漫畫庫"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_faint))
                            .child(format!("{count} 本")),
                    ),
            )
            .child(list)
            .child(
                if self.settings.dual_comic_layout != 0 && !visible.is_empty() {
                    div()
                        .h(px(20.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_t_1()
                        .border_color(rgb(theme.border))
                        .text_xs()
                        .text_color(rgb(theme.text_faint))
                        .child("拖到此處移至最後")
                        .on_drop(cx.listener(|this, payload: &DragPayload, _, cx| {
                            this.move_dragged_to_end(&payload.ids, cx)
                        }))
                        .into_any_element()
                } else {
                    div().h(px(0.)).into_any_element()
                },
            )
            .child(
                div()
                    .h(px(32.))
                    .flex_none()
                    .px(px(SPACE_3))
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_t_1()
                    .border_color(rgb(theme.border))
                    .text_xs()
                    .text_color(rgb(theme.text_faint))
                    .child(if hidden > 0 {
                        format!("{selected} 已選 · {hidden} 被篩選隱藏")
                    } else {
                        format!("{selected} 已選")
                    })
                    .child(
                        div()
                            .id("rescan-button")
                            .cursor_pointer()
                            .text_color(rgb(theme.text_muted))
                            .hover(move |style| style.text_color(rgb(theme.text)))
                            .child("重新掃描")
                            .on_click(cx.listener(|this, _, _, cx| this.rescan(cx))),
                    ),
            )
            .into_any_element()
    }

    fn render_header(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.selected();
        if selected.is_empty() {
            return empty_state(
                theme,
                "從左側選擇漫畫開始編輯",
                "單選可編輯一本；按住 Ctrl 或 Shift 可批次編輯多本。",
            )
            .into_any_element();
        }
        let first = selected[0];
        let title = if selected.len() == 1 {
            if first.metadata.title().is_empty() {
                first.comic_path.clone()
            } else {
                first.metadata.title().to_owned()
            }
        } else {
            format!("{} 本漫畫", selected.len())
        };
        let subtitle = if selected.len() == 1 {
            format!(
                "{} · {} 頁 · {}",
                first.comic_path,
                first.image_count,
                if first.is_compressed {
                    "壓縮檔"
                } else {
                    "資料夾"
                }
            )
        } else {
            "批次編輯：只修改有變更的欄位，其餘保留原值。".to_owned()
        };
        let cover = if selected.len() == 1 {
            first.first_image.as_ref().map(|path| {
                div()
                    .w(px(96.))
                    .h(px(136.))
                    .flex_none()
                    .overflow_hidden()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(rgba(0xffffff1a))
                    .child(
                        img(path.clone())
                            .object_fit(ObjectFit::Cover)
                            .w_full()
                            .h_full(),
                    )
                    .into_any_element()
            })
        } else {
            None
        };
        let cover = cover.unwrap_or_else(|| {
            div()
                .w(px(96.))
                .h(px(136.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_LG))
                .bg(rgb(theme.surface_pressed))
                .text_xs()
                .text_color(rgb(theme.text_faint))
                .child(if selected.len() == 1 { "IMGC" } else { "MULTI" })
                .into_any_element()
        });

        div()
            .flex_none()
            .p(px(SPACE_4))
            .flex()
            .gap(px(SPACE_4))
            .border_b_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .child(cover)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(SPACE_2))
                    .child(
                        div()
                            .truncate()
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child(title),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_sm()
                            .text_color(rgb(theme.text_muted))
                            .child(subtitle),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(SPACE_2))
                            .child(
                                button(
                                    theme,
                                    "開啟閱讀器",
                                    ButtonKind::Secondary,
                                    selected.len() == 1,
                                )
                                .id("reader-button")
                                .on_click(cx.listener(|this, _, _, cx| this.open_reader(cx))),
                            )
                            .child(
                                button(
                                    theme,
                                    "在檔案總管中顯示",
                                    ButtonKind::Ghost,
                                    selected.len() == 1,
                                )
                                .id("reveal-button")
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        if let Some(comic) = this.selected().first() {
                                            cx.reveal_path(&comic.full_path);
                                        }
                                    },
                                )),
                            )
                            .child(
                                button(
                                    theme,
                                    "轉換為 CBZ",
                                    ButtonKind::Ghost,
                                    !selected.is_empty(),
                                )
                                .id("convert-button")
                                .on_click(cx.listener(
                                    |this, _, _, cx| this.open_review(WriteMode::ConvertToCbz, cx),
                                )),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn render_section_rail(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut rail = div()
            .w(px(SECTION_RAIL))
            .flex_none()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .py(px(SPACE_2));
        for (index, section) in SECTIONS.iter().enumerate() {
            rail = rail.child(self.section_item(theme, index, &self.t(section.label), cx));
        }
        rail = rail
            .child(self.section_item(theme, SECTIONS.len(), "Calibre", cx))
            .child(self.section_item(theme, SECTIONS.len() + 1, "Activity", cx));
        rail.into_any_element()
    }

    fn section_item(
        &self,
        theme: &Theme,
        index: usize,
        label: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active = self.active_section == index;
        div()
            .id(("section", index))
            .h(px(36.))
            .px(px(SPACE_3))
            .flex()
            .items_center()
            .gap(px(SPACE_2))
            .cursor_pointer()
            .text_sm()
            .text_color(if active {
                rgb(theme.text)
            } else {
                rgb(theme.text_muted)
            })
            .bg(if active {
                rgb(theme.surface_raised)
            } else {
                rgb(theme.surface)
            })
            .hover(move |style| style.bg(rgb(theme.surface_hover)))
            .child(div().w(px(2.)).h(px(18.)).bg(if active {
                rgb(theme.accent)
            } else {
                rgba(0x00000000)
            }))
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_section = index;
                cx.notify();
            }))
            .into_any_element()
    }

    fn render_field(
        &self,
        theme: &Theme,
        spec: &'static FieldSpec,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let selected = self.selected();
        let mixed = selected.len() > 1 && values_differ(&selected, spec.key);
        let mode = self.drafts.mode(spec.key);
        let error = self.validate_drafts().get(spec.key).cloned();
        let label = div()
            .w(px(112.))
            .flex_none()
            .flex()
            .flex_col()
            .items_end()
            .gap(px(2.))
            .child(
                div()
                    .text_xs()
                    .text_color(if error.is_some() {
                        rgb(theme.danger)
                    } else {
                        rgb(theme.text_muted)
                    })
                    .child(self.t(spec.label)),
            )
            .when(mixed, |this| this.child(tag(theme, "混合")));

        let editor = match spec.kind {
            FieldKind::Choice(options) => {
                let index = self.choices.get(spec.key).copied().unwrap_or(1);
                let value = options.get(index).copied().unwrap_or("");
                let display = if value.is_empty() {
                    "清除"
                } else if index == 1 {
                    "保留原值"
                } else {
                    value
                };
                div()
                    .id(spec.key)
                    .h(px(CONTROL))
                    .w_full()
                    .px(px(SPACE_2))
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded(px(RADIUS_SM))
                    .bg(rgb(theme.canvas))
                    .border_1()
                    .border_color(rgb(if error.is_some() {
                        theme.danger
                    } else {
                        theme.border
                    }))
                    .cursor_pointer()
                    .text_sm()
                    .text_color(rgb(theme.text))
                    .child(display.to_owned())
                    .child(div().text_xs().text_color(rgb(theme.text_faint)).child("▾"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some((_section, field)) =
                            fields::all_fields().find(|(_section, field)| field.key == spec.key)
                        {
                            this.open_field_choice(field, cx);
                        }
                    }))
                    .into_any_element()
            }
            _ => {
                let input = self
                    .editors
                    .get(spec.key)
                    .cloned()
                    .expect("editor input exists");
                if matches!(spec.kind, FieldKind::Multiline) {
                    div()
                        .w_full()
                        .min_h(px(104.))
                        .px(px(SPACE_2))
                        .py(px(SPACE_2))
                        .rounded(px(RADIUS_SM))
                        .bg(rgb(theme.canvas))
                        .border_1()
                        .border_color(rgb(if error.is_some() {
                            theme.danger
                        } else {
                            theme.border
                        }))
                        .flex()
                        .items_start()
                        .child(input)
                        .into_any_element()
                } else {
                    field_shell(theme, CONTROL)
                        .when(error.is_some(), |this| this.border_color(rgb(theme.danger)))
                        .child(input)
                        .into_any_element()
                }
            }
        };

        let mut actions = div().flex().gap(px(SPACE_3));
        if selected.len() > 1 {
            actions = actions.child(
                div()
                    .id(gpui::ElementId::named_usize(spec.key, 1))
                    .text_xs()
                    .text_color(rgb(theme.text_faint))
                    .cursor_pointer()
                    .hover(move |style| style.text_color(rgb(theme.text)))
                    .child("保留原值")
                    .on_click(cx.listener(move |this, _, _, cx| this.keep_field(spec.key, cx))),
            );
        }
        if mode != DraftMode::Keep {
            actions = actions.child(
                div()
                    .id(gpui::ElementId::named_usize(spec.key, 2))
                    .text_xs()
                    .text_color(rgb(theme.text_faint))
                    .cursor_pointer()
                    .hover(move |style| style.text_color(rgb(theme.danger)))
                    .child("清除")
                    .on_click(cx.listener(move |this, _, _, cx| this.clear_field(spec.key, cx))),
            );
        }

        div()
            .w_full()
            .flex()
            .gap(px(SPACE_2))
            .items_start()
            .py(px(SPACE_1))
            .child(label)
            .child(
                div()
                    .w(px((self.window_width
                        * if matches!(spec.kind, FieldKind::Multiline) {
                            0.55
                        } else {
                            0.32
                        })
                    .max(180.)))
                    .flex_none()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(editor)
                    .children(error.map(|message| {
                        div()
                            .text_xs()
                            .text_color(rgb(theme.danger))
                            .child(message)
                            .into_any_element()
                    }))
                    .child(actions),
            )
            .into_any_element()
    }

    fn render_metadata_section(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let section = &SECTIONS[self.active_section.min(SECTIONS.len() - 1)];
        let selected = self.selected();
        let header = div()
            .mb(px(SPACE_4))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.text))
                    .child(self.t(section.label)),
            )
            .child(div().text_xs().text_color(rgb(theme.text_faint)).child(
                if selected.len() > 1 {
                    format!("{} 本 · 只修改有動的欄位", selected.len())
                } else {
                    "空白代表清除".to_owned()
                },
            ));
        let mut form = div().w_full().flex().flex_col().gap(px(SPACE_2));
        for spec in section.fields {
            form = form.child(self.render_field(theme, spec, cx));
        }
        div()
            .id("form-scroll")
            .w(px(0.))
            .flex_1()
            .min_w(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.form_scroll)
            .p(px(SPACE_6))
            .child(header)
            .child(form)
            .into_any_element()
    }

    fn render_calibre(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut results = div().flex().flex_col().gap(px(SPACE_2));
        for (index, result) in self.calibre_results.iter().enumerate() {
            let mut card = panel(theme)
                .p(px(SPACE_3))
                .flex()
                .flex_col()
                .gap(px(SPACE_2))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(theme.text))
                                .child(result.title().to_owned()),
                        )
                        .child(
                            button(theme, "套用選取欄位", ButtonKind::Secondary, true)
                                .id(("apply-calibre", index))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.apply_calibre_result(index, cx)
                                })),
                        ),
                );
            let selection = self
                .calibre_field_selection
                .get(&index)
                .cloned()
                .unwrap_or_else(|| calibre_all_fields(result));
            for key in [
                "Title",
                "Author(s)",
                "Publisher",
                "Languages",
                "Identifiers",
                "Tags",
            ] {
                if result.get(key).is_empty() {
                    continue;
                }
                let active = selection.contains(key);
                card = card.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(SPACE_2))
                        .child(
                            div()
                                .id(("calibre-field", index * 8 + key.len()))
                                .cursor_pointer()
                                .text_xs()
                                .text_color(if active {
                                    rgb(theme.accent)
                                } else {
                                    rgb(theme.text_faint)
                                })
                                .child(if active { "☑" } else { "☐" })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    let all = this
                                        .calibre_results
                                        .get(index)
                                        .map(calibre_all_fields)
                                        .unwrap_or_default();
                                    let entry =
                                        this.calibre_field_selection.entry(index).or_insert(all);
                                    if !entry.remove(key) {
                                        entry.insert(key.to_owned());
                                    }
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(theme.text_muted))
                                .child(format!("{key}: {}", result.get(key))),
                        ),
                );
            }
            results = results.child(card);
        }
        let content = if self.calibre_loading {
            div()
                .py(px(SPACE_6))
                .text_sm()
                .text_color(rgb(theme.text_muted))
                .child("正在搜尋 Calibre 外掛…")
                .into_any_element()
        } else if self.calibre_results.is_empty() {
            empty_state(
                theme,
                "用 Calibre 補齊中繼資料",
                "輸入書名、作者或 ISBN；第三方 metadata 外掛也會納入搜尋。",
            )
            .into_any_element()
        } else {
            results.into_any_element()
        };
        div()
            .id("calibre-scroll")
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(&self.calibre_scroll)
            .p(px(SPACE_6))
            .flex()
            .flex_col()
            .gap(px(SPACE_3))
            .child(
                div()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.text))
                    .child("Calibre 中繼資料"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child(self.calibre_status.clone()),
            )
            .child(
                div()
                    .flex()
                    .gap(px(SPACE_2))
                    .child(calibre_input(theme, self.calibre_title.clone()))
                    .child(calibre_input(theme, self.calibre_author.clone()))
                    .child(calibre_input(theme, self.calibre_isbn.clone()))
                    .child(
                        button(theme, "搜尋", ButtonKind::Primary, !self.calibre_loading)
                            .id("calibre-search")
                            .on_click(cx.listener(|this, _, _, cx| this.run_calibre_search(cx))),
                    ),
            )
            .child(content)
            .into_any_element()
    }

    fn render_activity(&self, theme: &Theme) -> AnyElement {
        let selected = self.selected();
        let body = if selected.is_empty() {
            empty_state(
                theme,
                "尚未選擇漫畫",
                "選取一本漫畫後可查看檔案與中繼資料狀態。",
            )
            .into_any_element()
        } else {
            let comic = selected[0];
            div()
                .flex()
                .flex_col()
                .gap(px(SPACE_2))
                .text_sm()
                .text_color(rgb(theme.text_muted))
                .child(format!("檔案：{}", comic.full_path.display()))
                .child(format!("相對路徑：{}", comic.comic_path))
                .child(format!("頁數：{}", comic.image_count))
                .child(format!(
                    "ComicInfo：{}",
                    comic.comic_info_path.as_deref().unwrap_or("尚未建立")
                ))
                .child(format!(
                    "格式：{}",
                    if comic.is_compressed {
                        "ZIP / CBZ"
                    } else {
                        "資料夾"
                    }
                ))
                .into_any_element()
        };
        div()
            .flex_1()
            .p(px(SPACE_6))
            .flex()
            .flex_col()
            .gap(px(SPACE_3))
            .child(
                div()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.text))
                    .child("Activity"),
            )
            .child(body)
            .into_any_element()
    }

    fn render_workspace(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        if self.selected_count() == 0 {
            return div()
                .w(px(
                    (self.window_width - self.settings.library_pane_width).max(0.)
                ))
                .flex_none()
                .flex()
                .bg(rgb(theme.canvas))
                .child(empty_state(
                    theme,
                    "從左側選擇漫畫開始編輯",
                    "單選可編輯一本；按住 Ctrl 或 Shift 可批次編輯多本。",
                ))
                .into_any_element();
        }
        let header = self.render_header(theme, cx);
        let content = if self.active_section < SECTIONS.len() {
            div()
                .flex_1()
                .flex()
                .overflow_hidden()
                .child(self.render_section_rail(theme, cx))
                .child(self.render_metadata_section(theme, cx))
                .into_any_element()
        } else if self.active_section == SECTIONS.len() {
            div()
                .flex_1()
                .flex()
                .overflow_hidden()
                .child(self.render_section_rail(theme, cx))
                .child(self.render_calibre(theme, cx))
                .into_any_element()
        } else {
            div()
                .flex_1()
                .flex()
                .overflow_hidden()
                .child(self.render_section_rail(theme, cx))
                .child(self.render_activity(theme))
                .into_any_element()
        };
        div()
            .w(px(
                (self.window_width - self.settings.library_pane_width).max(0.)
            ))
            .flex_none()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(rgb(theme.canvas))
            .child(header)
            .child(content)
            .into_any_element()
    }

    fn render_status(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let tone_color = match self.status.tone {
            StatusTone::Normal => theme.text_faint,
            StatusTone::Error => theme.danger,
            StatusTone::Success => theme.success,
            StatusTone::Busy => theme.warning,
        };
        let mut status = div()
            .w(px(self.window_width - 48.))
            .h(px(STATUSBAR))
            .flex_none()
            .px(px(SPACE_4))
            .flex()
            .items_center()
            .justify_between()
            .border_t_1()
            .border_color(rgb(theme.border))
            .bg(rgb(theme.surface))
            .text_xs()
            .text_color(rgb(theme.text_faint))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_3))
                    .child(
                        div()
                            .text_color(rgb(tone_color))
                            .child(self.status.text.clone()),
                    )
                    .child(format!("{} 已選", self.selected_count())),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(SPACE_3))
                    .child(if let Some((current, total)) = self.write_progress {
                        format!("寫入 {current}/{total}")
                    } else if self.dirty() {
                        format!("{} 個欄位未儲存", self.drafts.dirty_count())
                    } else {
                        "Ctrl+S 檢視變更".to_owned()
                    })
                    .when(self.last_undo.is_some() && !self.dirty(), |this| {
                        this.child(
                            div()
                                .id("undo-write")
                                .cursor_pointer()
                                .text_color(rgb(theme.text_muted))
                                .hover(move |style| style.text_color(rgb(theme.text)))
                                .child("復原上次寫入")
                                .on_click(cx.listener(|this, _, _, cx| this.undo_last_write(cx))),
                        )
                    }),
            );
        if self.scanning {
            status = status.child(div().text_color(rgb(theme.warning)).child("掃描中…"));
        }
        status.into_any_element()
    }

    fn render_settings_dialog(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let mut theme_row = div().flex().gap(px(SPACE_2));
        for (label, mode) in [
            ("跟隨系統", ThemeMode::System),
            ("深色", ThemeMode::Dark),
            ("淺色", ThemeMode::Light),
        ] {
            let active = self.settings.theme == mode;
            theme_row = theme_row.child(
                div()
                    .id(label)
                    .px(px(SPACE_3))
                    .py(px(SPACE_1))
                    .rounded(px(RADIUS_SM))
                    .cursor_pointer()
                    .text_sm()
                    .bg(rgb(if active { theme.accent } else { theme.surface }))
                    .text_color(rgb(if active { 0xFFFFFF } else { theme.text_muted }))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.theme = mode;
                        this.last_theme = None;
                        let _ = settings::save(&this.settings);
                        cx.notify();
                    })),
            );
        }
        let mut language_row = div().flex().gap(px(SPACE_2));
        for (label, code) in [("預設", ""), ("繁體中文", "zh_TW"), ("English", "en")] {
            let active = self.settings.lang == code;
            language_row = language_row.child(
                div()
                    .id(if code.is_empty() {
                        "settings-lang-default"
                    } else {
                        code
                    })
                    .px(px(SPACE_3))
                    .py(px(SPACE_1))
                    .rounded(px(RADIUS_SM))
                    .cursor_pointer()
                    .text_sm()
                    .bg(rgb(if active { theme.accent } else { theme.surface }))
                    .text_color(rgb(if active { 0xFFFFFF } else { theme.text_muted }))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.lang = code.to_owned();
                        this.translator = Translator::load(code);
                        let _ = settings::save(&this.settings);
                        cx.notify();
                    })),
            );
        }
        let mut font = div().flex().items_center().gap(px(SPACE_2));
        font = font
            .child(
                button(
                    theme,
                    "−",
                    ButtonKind::Secondary,
                    self.settings.font_size > 8,
                )
                .id("settings-font-minus")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings.font_size = this.settings.font_size.saturating_sub(1).max(8);
                    let _ = settings::save(&this.settings);
                    cx.notify();
                })),
            )
            .child(
                div()
                    .w(px(36.))
                    .text_center()
                    .text_sm()
                    .text_color(rgb(theme.text))
                    .child(self.settings.font_size.to_string()),
            )
            .child(
                button(
                    theme,
                    "+",
                    ButtonKind::Secondary,
                    self.settings.font_size < 30,
                )
                .id("settings-font-plus")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings.font_size = (this.settings.font_size + 1).min(30);
                    let _ = settings::save(&this.settings);
                    cx.notify();
                })),
            );
        let mut dual = div().flex().gap(px(SPACE_2));
        for (label, value) in [("關閉", 0u32), ("左右", 1), ("上下", 2)] {
            let active = self.settings.dual_comic_layout == value;
            dual = dual.child(
                div()
                    .id(("settings-dual", value))
                    .px(px(SPACE_3))
                    .py(px(SPACE_1))
                    .rounded(px(RADIUS_SM))
                    .cursor_pointer()
                    .text_sm()
                    .bg(rgb(if active { theme.accent } else { theme.surface }))
                    .text_color(rgb(if active { 0xFFFFFF } else { theme.text_muted }))
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.dual_comic_layout = value;
                        let _ = settings::save(&this.settings);
                        cx.notify();
                    })),
            );
        }
        let mut toggles = div().flex().flex_col().gap(px(SPACE_1));
        for (id, label, value) in [
            (
                "settings-backup",
                "寫入前備份",
                self.settings.backup_before_write,
            ),
            (
                "settings-confirm",
                "寫入前確認",
                self.settings.confirm_before_write,
            ),
            (
                "settings-convert",
                "預設轉換為 CBZ",
                self.settings.convert_on_save,
            ),
            (
                "settings-motion",
                "減少動態效果",
                self.settings.reduce_motion,
            ),
        ] {
            toggles = toggles.child(
                div()
                    .id(id)
                    .flex()
                    .items_center()
                    .gap(px(SPACE_2))
                    .cursor_pointer()
                    .text_sm()
                    .text_color(rgb(if value {
                        theme.success
                    } else {
                        theme.text_muted
                    }))
                    .child(if value { "☑" } else { "☐" })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        match id {
                            "settings-backup" => {
                                this.settings.backup_before_write =
                                    !this.settings.backup_before_write
                            }
                            "settings-confirm" => {
                                this.settings.confirm_before_write =
                                    !this.settings.confirm_before_write
                            }
                            "settings-convert" => {
                                this.settings.convert_on_save = !this.settings.convert_on_save
                            }
                            "settings-motion" => {
                                this.settings.reduce_motion = !this.settings.reduce_motion
                            }
                            _ => {}
                        }
                        let _ = settings::save(&this.settings);
                        cx.notify();
                    })),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(SPACE_4))
            .child(
                div()
                    .text_lg()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(theme.text))
                    .child("設定"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_faint))
                    .child(format!("Onee Meta {APP_VERSION} · Rust + GPUI")),
            )
            .child(self.row_with_label(theme, "主題", theme_row.into_any_element()))
            .child(self.row_with_label(theme, "語言", language_row.into_any_element()))
            .child(self.row_with_label(theme, "字體大小", font.into_any_element()))
            .child(self.row_with_label(theme, "雙列表", dual.into_any_element()))
            .child(self.row_with_label(theme, "寫入", toggles.into_any_element()))
            .child(self.row_with_label(
                theme,
                "Calibre 路徑",
                settings_input(theme, self.settings_calibre.clone()).into_any_element(),
            ))
            .child(self.row_with_label(
                theme,
                "圖片副檔名",
                settings_input(theme, self.settings_exts.clone()).into_any_element(),
            ))
            .child(self.row_with_label(
                theme,
                "允許檔案",
                settings_input(theme, self.settings_allow.clone()).into_any_element(),
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_faint))
                            .child("以逗號分隔；副檔名會自動補上 ."),
                    )
                    .child(
                        button(theme, "套用路徑", ButtonKind::Secondary, true)
                            .id("settings-apply-paths")
                            .on_click(cx.listener(|this, _, _, cx| this.apply_settings_paths(cx))),
                    ),
            )
            .child(
                div().flex().justify_end().child(
                    button(theme, "關閉", ButtonKind::Primary, true)
                        .id("settings-close")
                        .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
                ),
            );
        dialog_shell(theme, "設定".into(), 600., body.into_any_element())
    }

    fn row_with_label(&self, theme: &Theme, label: &str, content: AnyElement) -> AnyElement {
        div()
            .flex()
            .items_start()
            .gap(px(SPACE_3))
            .child(
                div()
                    .w(px(90.))
                    .flex_none()
                    .text_sm()
                    .text_color(rgb(theme.text_muted))
                    .child(label.to_owned()),
            )
            .child(div().flex_1().child(content))
            .into_any_element()
    }

    fn render_dialog(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut dialog = self.dialog.take()?;
        let element = match &mut dialog {
            Dialog::Review(review) => self.render_review(theme, review, cx),
            Dialog::Choice {
                field,
                title,
                labels,
                values,
            } => {
                let field = *field;
                let mut list = div().flex().flex_col().gap(px(SPACE_1));
                for (index, label) in labels.iter().enumerate() {
                    let value = values[index].clone();
                    list = list.child(
                        div()
                            .id(("choice-option", index))
                            .h(px(32.))
                            .px(px(SPACE_3))
                            .flex()
                            .items_center()
                            .rounded(px(RADIUS_SM))
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgb(theme.text))
                            .hover(move |style| style.bg(rgb(theme.surface_hover)))
                            .child(label.clone())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.choose_field_option(field, &value, cx);
                                this.dialog = None;
                                cx.notify();
                            })),
                    );
                }
                dialog_shell(theme, title.clone(), 360., list.into_any_element())
            }
            Dialog::Discard { pending } => {
                let pending = pending.clone();
                dialog_shell(
                    theme,
                    "放棄未儲存的變更？".into(),
                    420.,
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(SPACE_4))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(theme.text_muted))
                                .child("目前有尚未寫入的欄位變更。切換選取會放棄這些草稿。"),
                        )
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap(px(SPACE_2))
                                .child(
                                    button(theme, "取消", ButtonKind::Secondary, true)
                                        .id("discard-cancel")
                                        .on_click(
                                            cx.listener(|this, _, _, cx| this.close_dialog(cx)),
                                        ),
                                )
                                .child(
                                    button(theme, "放棄並切換", ButtonKind::Danger, true)
                                        .id("discard-confirm")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            let pending = pending.clone();
                                            this.dialog = None;
                                            this.apply_selection(pending, cx);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .into_any_element(),
                )
            }
            Dialog::Settings => self.render_settings_dialog(theme, cx),
            Dialog::Sort => {
                let options = [
                    (SortKey::Manual, "手動"),
                    (SortKey::Filename, "檔名"),
                    (SortKey::Issue, "集數"),
                    (SortKey::DateAdded, "加入時間"),
                ];
                let mut list = div().flex().flex_col().gap(px(SPACE_1));
                for (value, label) in options {
                    let active = self.library.sort == value;
                    list = list.child(
                        div()
                            .id((
                                "sort-option",
                                match value {
                                    SortKey::Manual => 0usize,
                                    SortKey::Filename => 1,
                                    SortKey::Issue => 2,
                                    SortKey::DateAdded => 3,
                                },
                            ))
                            .h(px(32.))
                            .px(px(SPACE_3))
                            .flex()
                            .items_center()
                            .justify_between()
                            .rounded(px(RADIUS_SM))
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgb(if active { theme.accent } else { theme.text }))
                            .hover(move |style| style.bg(rgb(theme.surface_hover)))
                            .child(label)
                            .when(active, |this| this.child("✓"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.library.set_sort(value);
                                this.settings.sort = value;
                                this.save_settings(cx);
                                this.dialog = None;
                                cx.notify();
                            })),
                    );
                }
                dialog_shell(theme, "排序方式".into(), 260., list.into_any_element())
            }
            Dialog::Message {
                title,
                text,
                danger,
            } => {
                let title = title.clone();
                let text = text.clone();
                let danger = *danger;
                dialog_shell(
                    theme,
                    title,
                    420.,
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(SPACE_4))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(if danger {
                                    theme.danger
                                } else {
                                    theme.text_muted
                                }))
                                .child(text),
                        )
                        .child(
                            div().flex().justify_end().child(
                                button(theme, "關閉", ButtonKind::Primary, true)
                                    .id("message-close")
                                    .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
                            ),
                        )
                        .into_any_element(),
                )
            }
        };
        self.dialog = Some(dialog);
        Some(element)
    }

    fn render_review(
        &mut self,
        theme: &Theme,
        review: &mut ReviewState,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let count = review.items.len();
        let folder_count = review.items.iter().filter(|item| item.is_folder).count();
        let mode_metadata = review.mode == WriteMode::MetadataOnly;
        let mut rows = div().flex().flex_col().gap(px(SPACE_2));
        for item in &review.items {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(SPACE_3))
                    .py(px(SPACE_2))
                    .border_b_1()
                    .border_color(rgb(theme.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .truncate()
                                    .text_sm()
                                    .text_color(rgb(theme.text))
                                    .child(item.path.clone()),
                            )
                            .child(div().text_xs().text_color(rgb(theme.text_faint)).child(
                                format!(
                                    "{} 個欄位 · {}",
                                    item.changed_fields,
                                    if item.is_folder {
                                        "資料夾"
                                    } else {
                                        "壓縮檔"
                                    }
                                ),
                            )),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_faint))
                            .child(format!(
                                "{} → {}",
                                short_title(&item.before),
                                short_title(&item.after)
                            )),
                    ),
            );
        }
        let mode_row = div()
            .flex()
            .gap(px(SPACE_2))
            .child(
                div()
                    .id("mode-metadata")
                    .flex_1()
                    .p(px(SPACE_3))
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(rgb(if mode_metadata {
                        theme.accent
                    } else {
                        theme.border
                    }))
                    .bg(rgb(if mode_metadata {
                        theme.surface_raised
                    } else {
                        theme.surface
                    }))
                    .cursor_pointer()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child("只更新中繼資料"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_muted))
                            .child("保留原始資料夾與壓縮檔格式，可復原。"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(Dialog::Review(review)) = &mut this.dialog {
                            review.mode = WriteMode::MetadataOnly;
                            review.acknowledged = false;
                        }
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("mode-convert")
                    .flex_1()
                    .p(px(SPACE_3))
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(rgb(if !mode_metadata {
                        theme.danger
                    } else {
                        theme.border
                    }))
                    .bg(rgb(if !mode_metadata {
                        theme.surface_raised
                    } else {
                        theme.surface
                    }))
                    .cursor_pointer()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child("轉換為 CBZ"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.danger))
                            .child("會刪除原始資料夾或壓縮檔，無法復原。"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(Dialog::Review(review)) = &mut this.dialog {
                            review.mode = WriteMode::ConvertToCbz;
                        }
                        cx.notify();
                    })),
            );

        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(SPACE_3))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(theme.text))
                            .child("檢視變更"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(theme.text_faint))
                            .child(format!("{count} 本漫畫")),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child("確認要寫入的範圍與方式。寫入前不會修改任何檔案。"),
            )
            .child(mode_row)
            .child(
                div()
                    .id("review-rows")
                    .max_h(px(260.))
                    .overflow_y_scroll()
                    .child(rows),
            );
        if !mode_metadata {
            body = body.child(
                div()
                    .p(px(SPACE_3))
                    .rounded(px(RADIUS_MD))
                    .bg(rgb(theme.surface_raised))
                    .border_1()
                    .border_color(rgb(theme.danger))
                    .text_xs()
                    .text_color(rgb(theme.text_muted))
                    .child(format!(
                        "{} 本漫畫將被轉換；原始檔案會被取代。",
                        folder_count
                    ))
                    .child(
                        div()
                            .id("ack-convert")
                            .mt(px(SPACE_2))
                            .cursor_pointer()
                            .text_color(rgb(if review.acknowledged {
                                theme.danger
                            } else {
                                theme.text_muted
                            }))
                            .child(if review.acknowledged {
                                "☑ 我了解原始檔案會被取代"
                            } else {
                                "☐ 我了解原始檔案會被取代"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Dialog::Review(review)) = &mut this.dialog {
                                    review.acknowledged = !review.acknowledged;
                                }
                                cx.notify();
                            })),
                    ),
            );
        }
        body = body.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .id("backup-toggle")
                        .cursor_pointer()
                        .text_xs()
                        .text_color(rgb(if review.backup {
                            theme.success
                        } else {
                            theme.text_muted
                        }))
                        .child(if review.backup {
                            "☑ 寫入前備份中繼資料"
                        } else {
                            "☐ 寫入前備份中繼資料"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Some(Dialog::Review(review)) = &mut this.dialog {
                                review.backup = !review.backup;
                            }
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(SPACE_2))
                        .child(
                            button(theme, "取消", ButtonKind::Secondary, true)
                                .id("review-cancel")
                                .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx))),
                        )
                        .child(
                            button(
                                theme,
                                format!("寫入 {count} 本"),
                                if mode_metadata {
                                    ButtonKind::Primary
                                } else {
                                    ButtonKind::Danger
                                },
                                count > 0 && (mode_metadata || review.acknowledged),
                            )
                            .id("review-confirm")
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(Dialog::Review(review)) = this.dialog.take() {
                                    this.execute_review(review, cx);
                                }
                            })),
                        ),
                ),
        );

        dialog_shell(theme, "檢視變更".into(), 720., body.into_any_element())
    }

    fn render_root(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.sync_theme(window, cx);
        let theme = self.last_theme.unwrap_or_else(|| self.theme(window));
        let font_size = self.settings.font_size.clamp(8, 30) as f32;
        window.set_rem_size(px(font_size + 6.0));
        if !self.focus_initialized {
            window.focus(&self.focus_handle);
            self.focus_initialized = true;
        }
        let viewport = window.viewport_size();
        let width: f32 = viewport.width.into();
        let height: f32 = viewport.height.into();
        self.window_width = width;
        self.window_height = height;

        let mut root = div()
            .relative()
            .w(px(self.window_width))
            .h(px(self.window_height))
            .flex()
            .flex_col()
            .bg(rgb(theme.canvas))
            .text_color(rgb(theme.text))
            .text_size(px(font_size + 6.0))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event, window, cx| this.on_key(event, window, cx)));
        root = root.child(self.render_topbar(&theme, cx));
        root = root.child(
            div()
                .w(px(self.window_width))
                .flex_1()
                .min_h(px(0.))
                .flex()
                .overflow_hidden()
                .child(self.render_library(&theme, cx))
                .child(self.render_workspace(&theme, cx)),
        );
        root = root.child(self.render_status(&theme, cx));
        if let Some(dialog) = self.render_dialog(&theme, cx) {
            root = root.child(dialog);
        }
        root.into_any_element()
    }
}

impl Render for OneeMetaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title(APP_NAME);
        self.render_root(window, cx)
    }
}

pub fn run() {
    Application::new().run(|cx: &mut App| {
        crate::input::bind_keys(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1280.), px(840.)),
                cx,
            ))),
            window_min_size: Some(size(px(1040.), px(680.))),
            ..Default::default()
        };
        let window = cx
            .open_window(options, |_, cx| cx.new(OneeMetaApp::new))
            .expect("open Onee Meta window");
        window
            .update(cx, |_, window, _| {
                window.set_window_title(APP_NAME);
            })
            .ok();
        cx.activate(true);
    });
}

fn settings_input(theme: &Theme, input: gpui::Entity<crate::input::TextInput>) -> AnyElement {
    div()
        .h(px(CONTROL))
        .w_full()
        .px(px(SPACE_2))
        .rounded(px(RADIUS_SM))
        .bg(rgb(theme.canvas))
        .border_1()
        .border_color(rgb(theme.border))
        .child(input)
        .into_any_element()
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

fn calibre_input(theme: &Theme, input: gpui::Entity<crate::input::TextInput>) -> AnyElement {
    div()
        .h(px(CONTROL))
        .flex_1()
        .px(px(SPACE_2))
        .rounded(px(RADIUS_SM))
        .bg(rgb(theme.canvas))
        .border_1()
        .border_color(rgb(theme.border))
        .child(input)
        .into_any_element()
}

fn calibre_all_fields(result: &MetadataResult) -> BTreeSet<String> {
    [
        "Title",
        "Author(s)",
        "Publisher",
        "Languages",
        "Identifiers",
        "Tags",
    ]
    .into_iter()
    .filter(|key| !result.get(key).is_empty())
    .map(str::to_owned)
    .collect()
}

fn short_title(info: &ComicInfo) -> String {
    if info.title().is_empty() {
        "(無標題)".to_owned()
    } else {
        info.title().to_owned()
    }
}

fn dialog_shell(theme: &Theme, _title: String, width: f32, content: AnyElement) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .bg(rgba(theme.overlay))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(width))
                .max_h(px(720.))
                .p(px(SPACE_6))
                .rounded(px(RADIUS_DIALOG))
                .bg(rgb(theme.surface_raised))
                .border_1()
                .border_color(rgb(theme.border_strong))
                .shadow_lg()
                .flex()
                .flex_col()
                .gap(px(SPACE_3))
                .child(content),
        )
        .into_any_element()
}
