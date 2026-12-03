use crate::input::{TextInput, TextInputEvent};
use gpui::{
    AnyElement, App, Application, Bounds, Context, Div, FocusHandle, Focusable, IntoElement,
    KeyDownEvent, ObjectFit, PathPromptOptions, Render, ScrollHandle, SharedString, Stateful,
    Styled, Timer, Window, WindowBounds, WindowOptions, div, img, prelude::*, px, rgb, rgba, size,
};
use onee_meta::{
    APP_NAME, APP_VERSION,
    calibre::{CalibreRuntime, MetadataResult, PluginInfo},
    domain::{ComicEntry, ComicInfo, natural_cmp},
    fields::{self, FieldKind, FieldSpec, SECTIONS, is_keep},
    placeholder::{self, PlaceholderData},
    services,
    settings::{self, Settings},
    translations::{self, Translator},
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

const BG: u32 = 0x1c1c1e;
const PANEL: u32 = 0x232326;
const PANEL_2: u32 = 0x2c2c2e;
const BORDER: u32 = 0x3a3a3c;
const ACCENT: u32 = 0x0a84ff;

fn text_color() -> gpui::Hsla {
    rgb(0xf2f2f7).into()
}

fn input_bg() -> gpui::Rgba {
    rgb(0x1c1c1e)
}

fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
) -> Stateful<Div> {
    let mut button = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px_3()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .text_sm()
        .child(label.into());
    if primary {
        button = button.bg(rgb(ACCENT)).text_color(rgb(0xffffff));
    } else {
        button = button
            .bg(rgb(PANEL_2))
            .text_color(rgb(0xf2f2f7))
            .border_1()
            .border_color(rgb(BORDER))
            .hover(|style| style.bg(rgb(0x3a3a3c)));
    }
    button
}

fn icon_button(id: impl Into<gpui::ElementId>, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(26.))
        .h(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .bg(rgb(PANEL_2))
        .text_color(rgb(0xf2f2f7))
        .hover(|style| style.bg(rgb(0x3a3a3c)))
        .child(label)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tab {
    Info,
    Settings,
    About,
}

#[derive(Clone, Debug)]
enum ChoicePurpose {
    Field(&'static str),
    Language,
    DualLayout,
}

#[derive(Clone, Debug)]
struct ChoiceDialog {
    title: String,
    labels: Vec<String>,
    values: Vec<String>,
    purpose: ChoicePurpose,
}

#[derive(Clone, Debug)]
struct MessageDialog {
    title: String,
    text: String,
    critical: bool,
}

#[derive(Clone, Debug)]
struct LoadingState {
    text: String,
    progress: Option<(usize, usize)>,
}

#[derive(Clone, Debug)]
struct PluginManagerState {
    plugins: Vec<PluginInfo>,
    selected: BTreeSet<String>,
    busy: bool,
    status: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReaderMode {
    Single,
    Double,
    Scroll,
}

struct ReaderState {
    comic_index: usize,
    title: String,
    files: Vec<String>,
    page: usize,
    mode: ReaderMode,
    page_paths: HashMap<usize, PathBuf>,
    error: Option<String>,
}

impl ReaderState {
    fn new(comic_index: usize, entry: &ComicEntry, image_exts: &[String]) -> Self {
        let files = services::page_names(entry, image_exts).unwrap_or_default();
        Self {
            comic_index,
            title: entry.comic_path.clone(),
            files,
            page: 0,
            mode: ReaderMode::Single,
            page_paths: HashMap::new(),
            error: None,
        }
    }

    fn total(&self) -> usize {
        self.files.len()
    }

    fn ensure_page(&mut self, entry: &ComicEntry, page: usize) {
        if page >= self.files.len() || self.page_paths.contains_key(&page) {
            return;
        }
        match services::extract_page(
            entry,
            &self.files[page],
            &settings::cache_dir().join("reader"),
        ) {
            Ok(path) => {
                self.page_paths.insert(page, path);
            }
            Err(error) => {
                self.error = Some(error.to_string());
            }
        }
    }

    fn ensure_visible(&mut self, entry: &ComicEntry) {
        match self.mode {
            ReaderMode::Single => self.ensure_page(entry, self.page),
            ReaderMode::Double => {
                self.ensure_page(entry, self.page);
                self.ensure_page(entry, self.page + 1);
            }
            ReaderMode::Scroll => {
                for page in 0..self.files.len() {
                    self.ensure_page(entry, page);
                }
            }
        }
    }
}

enum Overlay {
    Loading(LoadingState),
    Message(MessageDialog),
    Choice(ChoiceDialog),
    Plugins(PluginManagerState),
    Reader(ReaderState),
}

struct OneeMetaApp {
    focus_handle: FocusHandle,
    settings: Settings,
    translator: Translator,
    library_root: PathBuf,
    comics: Vec<ComicEntry>,
    order: Vec<usize>,
    selected: BTreeSet<usize>,
    selection_anchor: Option<usize>,
    active_tab: Tab,
    info_tab_visible: bool,
    open_sections: [bool; SECTIONS.len()],
    editors: HashMap<&'static str, gpui::Entity<TextInput>>,
    choices: HashMap<&'static str, usize>,
    syncing_fields: bool,
    status: String,
    overlay: Option<Overlay>,
    search_title: gpui::Entity<TextInput>,
    search_author: gpui::Entity<TextInput>,
    search_isbn: gpui::Entity<TextInput>,
    search_results: Vec<MetadataResult>,
    image_ext_input: gpui::Entity<TextInput>,
    allow_files_input: gpui::Entity<TextInput>,
    calibre_path_input: gpui::Entity<TextInput>,
    calibre_status: String,
    list_scroll: ScrollHandle,
    list_scroll_2: ScrollHandle,
    editor_scroll: ScrollHandle,
    sidebar_scroll: ScrollHandle,
    reader_scroll: ScrollHandle,
}

impl Focusable for OneeMetaApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl OneeMetaApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let settings = settings::load();
        let translator = Translator::load(&settings.lang);
        let mut editors = HashMap::new();
        for (_section, field) in fields::all_fields() {
            let input =
                cx.new(|cx| TextInput::new(choice_placeholder(field), text_color(), px(13.), cx));
            cx.subscribe(&input, move |this, _, event: &TextInputEvent, cx| {
                let TextInputEvent::Changed(_) = event;
                if this.syncing_fields {
                    return;
                }
                cx.notify();
            })
            .detach();
            editors.insert(field.key, input);
        }

        let image_ext_input = cx.new(|cx| TextInput::new("", text_color(), px(13.), cx));
        image_ext_input.update(cx, |input, cx| {
            input.set_content(settings.image_exts.join(", "), cx)
        });
        cx.subscribe(&image_ext_input, |this, _, event: &TextInputEvent, cx| {
            let TextInputEvent::Changed(value) = event;
            this.settings.image_exts = split_list(value);
            this.save_settings(cx);
        })
        .detach();

        let allow_files_input = cx.new(|cx| TextInput::new("", text_color(), px(13.), cx));
        allow_files_input.update(cx, |input, cx| {
            input.set_content(settings.allow_files.join(", "), cx)
        });
        cx.subscribe(&allow_files_input, |this, _, event: &TextInputEvent, cx| {
            let TextInputEvent::Changed(value) = event;
            this.settings.allow_files = split_list(value);
            this.save_settings(cx);
        })
        .detach();

        let calibre_path_input = cx.new(|cx| TextInput::new("", text_color(), px(13.), cx));
        calibre_path_input.update(cx, |input, cx| {
            input.set_content(settings.calibre_path.clone(), cx)
        });
        cx.subscribe(
            &calibre_path_input,
            |this, _, event: &TextInputEvent, cx| {
                let TextInputEvent::Changed(value) = event;
                this.settings.calibre_path = value.trim().to_owned();
                this.refresh_calibre_status();
                this.save_settings(cx);
            },
        )
        .detach();

        let search_title = cx.new(|cx| TextInput::new("書名", text_color(), px(13.), cx));
        let search_author = cx.new(|cx| TextInput::new("作者", text_color(), px(13.), cx));
        let search_isbn = cx.new(|cx| TextInput::new("ISBN", text_color(), px(13.), cx));

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            translator,
            settings,
            library_root: PathBuf::new(),
            comics: Vec::new(),
            order: Vec::new(),
            selected: BTreeSet::new(),
            selection_anchor: None,
            active_tab: Tab::About,
            info_tab_visible: false,
            open_sections: [false; SECTIONS.len()],
            editors,
            choices: HashMap::new(),
            syncing_fields: false,
            status: "就緒".to_owned(),
            overlay: None,
            search_title,
            search_author,
            search_isbn,
            search_results: Vec::new(),
            image_ext_input,
            allow_files_input,
            calibre_path_input,
            calibre_status: String::new(),
            list_scroll: ScrollHandle::new(),
            list_scroll_2: ScrollHandle::new(),
            editor_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            reader_scroll: ScrollHandle::new(),
        };
        app.refresh_calibre_status();
        app
    }

    fn t(&self, source: &str) -> String {
        self.translator.t(source)
    }

    fn save_settings(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = settings::save(&self.settings) {
            self.status = format!("設定儲存失敗：{error}");
        }
        cx.notify();
    }

    fn refresh_calibre_status(&mut self) {
        self.calibre_status = match CalibreRuntime::discover(&self.settings.calibre_path) {
            Ok(runtime) => format!("已找到 Calibre：{}", runtime.dir.display()),
            Err(error) => error.to_string(),
        };
    }

    fn selected_comic_indices(&self) -> Vec<usize> {
        self.selected
            .iter()
            .filter_map(|row| self.order.get(*row).copied())
            .collect()
    }

    fn selected_comics(&self) -> Vec<&ComicEntry> {
        self.selected_comic_indices()
            .into_iter()
            .filter_map(|index| self.comics.get(index))
            .collect()
    }

    fn on_row_click(
        &mut self,
        row: usize,
        event: &gpui::ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if row >= self.order.len() {
            return;
        }
        let modifiers = match event {
            gpui::ClickEvent::Mouse(event) => event.down.modifiers,
            gpui::ClickEvent::Keyboard(_) => gpui::Modifiers::default(),
        };
        if event.click_count() >= 2 {
            self.open_reader_for_row(row, cx);
            return;
        }
        if modifiers.shift {
            if let Some(anchor) = self.selection_anchor {
                let (start, end) = if anchor <= row {
                    (anchor, row)
                } else {
                    (row, anchor)
                };
                self.selected.clear();
                for row in start..=end {
                    self.selected.insert(row);
                }
            } else {
                self.selected.clear();
                self.selected.insert(row);
                self.selection_anchor = Some(row);
            }
        } else if modifiers.control {
            if !self.selected.remove(&row) {
                self.selected.insert(row);
            }
            self.selection_anchor = Some(row);
        } else {
            self.selected.clear();
            self.selected.insert(row);
            self.selection_anchor = Some(row);
        }
        self.after_selection_changed(cx);
    }

    fn after_selection_changed(&mut self, cx: &mut Context<Self>) {
        let count = self.selected.len();
        self.status = if count == 0 {
            "就緒".to_owned()
        } else {
            format!("已選取 {count} 本漫畫")
        };
        if count == 0 {
            self.info_tab_visible = false;
            if self.active_tab == Tab::Info {
                self.active_tab = Tab::About;
            }
            self.search_results.clear();
            cx.notify();
            return;
        }
        self.info_tab_visible = true;
        self.active_tab = Tab::Info;
        self.load_selected_into_editors(cx);
        cx.notify();
    }

    fn load_selected_into_editors(&mut self, cx: &mut Context<Self>) {
        let selected: Vec<ComicEntry> = self.selected_comics().into_iter().cloned().collect();
        if selected.is_empty() {
            return;
        }
        self.syncing_fields = true;

        for (_section, spec) in fields::all_fields() {
            let values: Vec<String> = selected
                .iter()
                .map(|comic| comic.metadata.get(spec.key).to_owned())
                .collect();
            let uniform = values
                .first()
                .filter(|first| values.iter().all(|value| value == *first))
                .cloned();
            match spec.kind {
                FieldKind::Choice(options) => {
                    let value = uniform.unwrap_or_else(|| "{保留}".to_owned());
                    let index = options
                        .iter()
                        .position(|option| *option == value)
                        .unwrap_or(1);
                    self.choices.insert(spec.key, index);
                }
                _ => {
                    let value = uniform.unwrap_or_else(|| "{keep}".to_owned());
                    if let Some(input) = self.editors.get(spec.key) {
                        input.update(cx, |input, cx| input.set_content(value, cx));
                    }
                }
            }
        }

        if selected.len() == 1 {
            let comic = &selected[0];
            self.search_title.update(cx, |input, cx| {
                input.set_content(comic.comic_path.clone(), cx)
            });
            self.search_results.clear();
        } else {
            self.search_results.clear();
        }

        self.syncing_fields = false;
    }

    fn editor_updates(&self, cx: &mut Context<Self>) -> BTreeMap<String, String> {
        let mut updates = BTreeMap::new();
        for (_section, spec) in fields::all_fields() {
            match spec.kind {
                FieldKind::Choice(options) => {
                    let index = self.choices.get(spec.key).copied().unwrap_or(1);
                    let value = options.get(index).copied().unwrap_or("");
                    if is_keep(value) {
                        continue;
                    }
                    updates.insert(spec.key.to_owned(), value.to_owned());
                }
                _ => {
                    if let Some(input) = self.editors.get(spec.key) {
                        let value = input.read(cx).content();
                        if is_keep(&value) {
                            continue;
                        }
                        updates.insert(spec.key.to_owned(), value);
                    }
                }
            }
        }
        updates
    }

    fn pick_library_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(self.t("選擇漫畫資料夾").into()),
        });
        let _ = window;
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    this.update(cx, |this, cx| {
                        this.library_root = path;
                        this.scan_library(cx);
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    fn scan_library(&mut self, cx: &mut Context<Self>) {
        if self.library_root.as_os_str().is_empty() {
            return;
        }
        let root = self.library_root.clone();
        let settings = self.settings.clone();
        let cache = settings::cache_dir();
        self.overlay = Some(Overlay::Loading(LoadingState {
            text: "正在掃描漫畫資料夾...".to_owned(),
            progress: None,
        }));
        self.status = "正在掃描漫畫資料夾...".to_owned();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { services::scan_library(&root, &settings, &cache) })
                .await;
            this.update(cx, |this, cx| {
                this.overlay = None;
                match result {
                    Ok(comics) => {
                        let count = comics.len();
                        this.comics = comics;
                        this.order = (0..this.comics.len()).collect();
                        this.selected.clear();
                        this.selection_anchor = None;
                        this.info_tab_visible = false;
                        this.search_results.clear();
                        this.status = format!("已載入 {count} 本漫畫");
                    }
                    Err(error) => {
                        this.status = format!("載入失敗：{error}");
                        this.overlay = Some(Overlay::Message(MessageDialog {
                            title: "載入錯誤".to_owned(),
                            text: error.to_string(),
                            critical: true,
                        }));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn sort_comics(&mut self, sort_type: usize, cx: &mut Context<Self>) {
        match sort_type {
            0 => self.order = (0..self.comics.len()).collect(),
            1 => self.order.sort_by(|left, right| {
                natural_cmp(
                    &self.comics[*left].comic_path,
                    &self.comics[*right].comic_path,
                )
            }),
            2 => self.order.sort_by_key(|index| self.comics[*index].number()),
            _ => {}
        }
        self.selected.clear();
        self.selection_anchor = None;
        self.status = format!("排序：{}", ["手動", "檔名", "集數"][sort_type.min(2)]);
        cx.notify();
    }

    fn open_reader_for_row(&mut self, row: usize, cx: &mut Context<Self>) {
        let Some(index) = self.order.get(row).copied() else {
            return;
        };
        let Some(entry) = self.comics.get(index) else {
            return;
        };
        let mut reader = ReaderState::new(index, entry, &self.settings.image_exts_normalized());
        reader.ensure_visible(entry);
        self.overlay = Some(Overlay::Reader(reader));
        cx.notify();
    }

    fn close_overlay(&mut self, cx: &mut Context<Self>) {
        self.overlay = None;
        cx.notify();
    }

    fn start_process(&mut self, cx: &mut Context<Self>) {
        let updates = self.editor_updates(cx);
        let indices = self.selected_comic_indices();
        if indices.is_empty() {
            return;
        }
        let root = self.library_root.clone();
        let all_entries: Vec<ComicEntry> = self.comics.clone();
        let display_order: Vec<usize> = self.order.clone();
        let order: Vec<usize> = indices.clone();
        let total = order.len();
        let progress = Arc::new(Mutex::new(0usize));
        let done = Arc::new(AtomicBool::new(false));
        let outcomes = Arc::new(Mutex::new(Vec::new()));

        self.overlay = Some(Overlay::Loading(LoadingState {
            text: "準備批次處理...".to_owned(),
            progress: Some((0, total)),
        }));
        self.status = format!("開始批次處理 {total} 本漫畫");

        let progress_thread = progress.clone();
        let done_thread = done.clone();
        let outcomes_thread = outcomes.clone();
        std::thread::spawn(move || {
            let mut results = Vec::new();
            for (order_index, comic_index) in order.into_iter().enumerate() {
                let mut entry = all_entries[comic_index].clone();
                let absolute_index = display_order
                    .iter()
                    .position(|index| *index == comic_index)
                    .map(|index| index + 1)
                    .unwrap_or(comic_index + 1);
                let placeholders =
                    PlaceholderData::for_entry(&entry, absolute_index, order_index + 1);
                let mut edited = ComicInfo::default();
                for (key, value) in &updates {
                    edited.set(key, value.clone());
                }
                let processed = placeholder::apply_to_metadata(&edited, &placeholders);
                entry.metadata.merge_base(processed.base());
                match services::write_comic(&root, &entry) {
                    Ok(outcome) => {
                        entry.comic_path = outcome.comic_path;
                        entry.full_path = outcome.full_path;
                        entry.comic_info_path = outcome.comic_info_path;
                        entry.is_compressed = true;
                        results.push((comic_index, Some(entry), None));
                    }
                    Err(error) => results.push((comic_index, None, Some(error.to_string()))),
                }
                *progress_thread.lock().unwrap() = order_index + 1;
            }
            *outcomes_thread.lock().unwrap() = results;
            done_thread.store(true, Ordering::SeqCst);
        });

        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(40)).await;
                let current = *progress.lock().unwrap();
                let finished = done.load(Ordering::SeqCst);
                this.update(cx, |this, cx| {
                    if let Some(Overlay::Loading(loading)) = &mut this.overlay
                        && loading.progress.is_some()
                    {
                        loading.progress = Some((current, total));
                        loading.text = format!("處理中 {current}/{total}");
                    }
                    cx.notify();
                })
                .ok();
                if finished {
                    break;
                }
            }
            let results = outcomes.lock().unwrap().drain(..).collect::<Vec<_>>();
            this.update(cx, |this, cx| {
                let mut failures = 0usize;
                for (index, entry, error) in results {
                    match (entry, error) {
                        (Some(entry), _) => {
                            if let Some(target) = this.comics.get_mut(index) {
                                *target = entry;
                            }
                        }
                        (None, Some(error)) => {
                            failures += 1;
                            eprintln!("write failed: {error}");
                        }
                        _ => failures += 1,
                    }
                }
                this.overlay = None;
                if failures > 0 {
                    this.status = format!("處理完成，{failures} 筆失敗");
                    this.overlay = Some(Overlay::Message(MessageDialog {
                        title: "處理完成".to_owned(),
                        text: format!("已完成處理，但有 {failures} 筆寫入失敗。"),
                        critical: true,
                    }));
                } else {
                    this.status = format!("成功處理 {} 本漫畫", total);
                    this.overlay = Some(Overlay::Message(MessageDialog {
                        title: "處理完成".to_owned(),
                        text: format!("成功處理 {total} 本漫畫。"),
                        critical: false,
                    }));
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_field_choice(&mut self, spec: &'static FieldSpec, cx: &mut Context<Self>) {
        let FieldKind::Choice(options) = spec.kind else {
            return;
        };
        let labels = options
            .iter()
            .map(|option| {
                if option.is_empty() {
                    "(清除)".to_owned()
                } else {
                    option.to_string()
                }
            })
            .collect();
        self.overlay = Some(Overlay::Choice(ChoiceDialog {
            title: self.t(spec.label),
            labels,
            values: options.iter().map(|value| value.to_string()).collect(),
            purpose: ChoicePurpose::Field(spec.key),
        }));
        cx.notify();
    }

    fn choose(&mut self, value: &str, purpose: &ChoicePurpose, cx: &mut Context<Self>) {
        match purpose {
            ChoicePurpose::Field(key) => {
                if let Some((_section, spec)) =
                    fields::all_fields().find(|(_section, spec)| spec.key == *key)
                    && let FieldKind::Choice(options) = spec.kind
                {
                    if let Some(index) = options.iter().position(|option| *option == value) {
                        self.choices.insert(key, index);
                    }
                }
            }
            ChoicePurpose::Language => {
                self.settings.lang = value.to_owned();
                self.translator = Translator::load(value);
                self.save_settings(cx);
            }
            ChoicePurpose::DualLayout => {
                self.settings.dual_comic_layout = value.parse().unwrap_or(0).min(2);
                self.save_settings(cx);
            }
        }
        self.overlay = None;
        cx.notify();
    }

    fn open_language_choice(&mut self, cx: &mut Context<Self>) {
        let mut labels = vec!["(預設)".to_owned()];
        let mut values = vec![String::new()];
        for language in translations::available_languages() {
            labels.push(language.code.clone());
            values.push(language.code);
        }
        self.overlay = Some(Overlay::Choice(ChoiceDialog {
            title: "語言選擇".to_owned(),
            labels,
            values,
            purpose: ChoicePurpose::Language,
        }));
        cx.notify();
    }

    fn open_dual_layout_choice(&mut self, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::Choice(ChoiceDialog {
            title: "雙列表佈局".to_owned(),
            labels: vec![self.t("關閉"), self.t("左右並排"), self.t("上下垂直")],
            values: vec!["0".into(), "1".into(), "2".into()],
            purpose: ChoicePurpose::DualLayout,
        }));
        cx.notify();
    }

    fn run_calibre_search(&mut self, cx: &mut Context<Self>) {
        let title = self.search_title.read(cx).content();
        let author = self.search_author.read(cx).content();
        let isbn = self.search_isbn.read(cx).content();
        if title.trim().is_empty() && author.trim().is_empty() && isbn.trim().is_empty() {
            return;
        }
        let custom = self.settings.calibre_path.clone();
        let allowed = self.selected_plugin_names();
        self.overlay = Some(Overlay::Loading(LoadingState {
            text: "正在搜尋元數據...".to_owned(),
            progress: None,
        }));
        self.status = "正在搜尋元數據...".to_owned();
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
                this.overlay = None;
                match result {
                    Ok(results) => {
                        this.status = if results.is_empty() {
                            "搜尋無結果".to_owned()
                        } else {
                            format!("搜尋完成，取得 {} 筆結果", results.len())
                        };
                        this.search_results = results;
                    }
                    Err(error) => {
                        this.status = "搜尋錯誤".to_owned();
                        this.overlay = Some(Overlay::Message(MessageDialog {
                            title: "搜尋錯誤".to_owned(),
                            text: error.to_string(),
                            critical: true,
                        }));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn selected_plugin_names(&self) -> Vec<String> {
        self.settings
            .selected_plugins
            .iter()
            .cloned()
            .filter(|name| !name.is_empty())
            .collect()
    }

    fn apply_metadata_result(&mut self, result: &MetadataResult, cx: &mut Context<Self>) {
        if let Some(value) = result.fields.get("Title") {
            if let Some(input) = self.editors.get("Title") {
                input.update(cx, |input, cx| input.set_content(value.clone(), cx));
            }
        }
        if let Some(value) = result.fields.get("Author(s)") {
            if let Some(input) = self.editors.get("Writer") {
                input.update(cx, |input, cx| input.set_content(value.clone(), cx));
            }
        }
        if let Some(value) = result.fields.get("Publisher") {
            if let Some(input) = self.editors.get("Publisher") {
                input.update(cx, |input, cx| input.set_content(value.clone(), cx));
            }
        }
        if let Some(value) = result.fields.get("Languages") {
            if let Some(input) = self.editors.get("Language") {
                input.update(cx, |input, cx| input.set_content(value.clone(), cx));
            }
        }
        if let Some(value) = result.fields.get("Identifiers") {
            if let Some(input) = self.editors.get("Notes") {
                input.update(cx, |input, cx| input.set_content(value.clone(), cx));
            }
        }
        if let Some(value) = result.fields.get("Tags") {
            for tag in value
                .split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
            {
                self.apply_tag(tag, cx);
            }
        }
    }

    fn apply_tag(&mut self, tag: &str, cx: &mut Context<Self>) {
        let mut current = self
            .editors
            .get("Tags")
            .map(|input| input.read(cx).content())
            .unwrap_or_default();
        if current.split(',').any(|existing| existing.trim() == tag) {
            return;
        }
        if current.trim().is_empty() {
            current = tag.to_owned();
        } else {
            current.push(',');
            current.push_str(tag);
        }
        if let Some(input) = self.editors.get("Tags") {
            input.update(cx, |input, cx| input.set_content(current, cx));
        }
        cx.notify();
    }

    fn open_plugin_manager(&mut self, cx: &mut Context<Self>) {
        self.overlay = Some(Overlay::Plugins(PluginManagerState {
            plugins: Vec::new(),
            selected: self.settings.selected_plugins.iter().cloned().collect(),
            busy: true,
            status: "正在讀取 Calibre 外掛...".to_owned(),
        }));
        self.refresh_plugins(cx);
    }

    fn refresh_plugins(&mut self, cx: &mut Context<Self>) {
        let custom = self.settings.calibre_path.clone();
        if let Some(Overlay::Plugins(manager)) = &mut self.overlay {
            manager.busy = true;
            manager.status = "正在讀取 Calibre 外掛...".to_owned();
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let runtime = CalibreRuntime::discover(&custom)?;
                    runtime.list_plugins()
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(Overlay::Plugins(manager)) = &mut this.overlay {
                    manager.busy = false;
                    match result {
                        Ok(plugins) => {
                            manager.status = format!("已載入 {} 個 Metadata 外掛", plugins.len());
                            if manager.selected.is_empty() {
                                manager.selected = plugins
                                    .iter()
                                    .filter(|plugin| plugin.enabled)
                                    .map(|plugin| plugin.name.clone())
                                    .collect();
                            }
                            manager.plugins = plugins;
                        }
                        Err(error) => manager.status = error.to_string(),
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn toggle_plugin_selection(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(Overlay::Plugins(manager)) = &mut self.overlay {
            if !manager.selected.remove(name) {
                manager.selected.insert(name.to_owned());
            }
            self.settings.selected_plugins = manager.selected.iter().cloned().collect();
        }
        self.save_settings(cx);
    }

    fn set_plugin_enabled(&mut self, name: String, enabled: bool, cx: &mut Context<Self>) {
        let custom = self.settings.calibre_path.clone();
        if let Some(Overlay::Plugins(manager)) = &mut self.overlay {
            manager.busy = true;
            manager.status = format!(
                "正在{}外掛「{name}」...",
                if enabled { "啟用" } else { "停用" }
            );
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let runtime = CalibreRuntime::discover(&custom)?;
                    runtime.set_plugin_enabled(&name, enabled)
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(Overlay::Plugins(manager)) = &mut this.overlay {
                    manager.busy = false;
                    manager.status = match result {
                        Ok(_) => "外掛狀態已更新".to_owned(),
                        Err(error) => error.to_string(),
                    };
                }
                cx.notify();
            })
            .ok();
            this.update(cx, |this, cx| this.refresh_plugins(cx)).ok();
        })
        .detach();
    }

    fn remove_plugin(&mut self, name: String, cx: &mut Context<Self>) {
        let custom = self.settings.calibre_path.clone();
        if let Some(Overlay::Plugins(manager)) = &mut self.overlay {
            manager.busy = true;
            manager.status = format!("正在移除外掛「{name}」...");
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let runtime = CalibreRuntime::discover(&custom)?;
                    runtime.remove_plugin(&name)
                })
                .await;
            this.update(cx, |this, cx| {
                if let Some(Overlay::Plugins(manager)) = &mut this.overlay {
                    manager.busy = false;
                    manager.status = match result {
                        Ok(_) => "外掛已移除".to_owned(),
                        Err(error) => error.to_string(),
                    };
                }
                cx.notify();
            })
            .ok();
            this.update(cx, |this, cx| this.refresh_plugins(cx)).ok();
        })
        .detach();
    }

    fn import_plugin(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("選擇 Calibre 外掛 ZIP".into()),
        });
        let custom = self.settings.calibre_path.clone();
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                if let Some(path) = paths.into_iter().next() {
                    this.update(cx, |this, cx| {
                        if let Some(Overlay::Plugins(manager)) = &mut this.overlay {
                            manager.busy = true;
                            manager.status = "正在匯入外掛...".to_owned();
                        }
                        cx.notify();
                    })
                    .ok();
                    let result = cx
                        .background_executor()
                        .spawn(async move {
                            let runtime = CalibreRuntime::discover(&custom)?;
                            runtime.add_plugin(&path)
                        })
                        .await;
                    this.update(cx, |this, cx| {
                        if let Some(Overlay::Plugins(manager)) = &mut this.overlay {
                            manager.busy = false;
                            manager.status = match result {
                                Ok(_) => "外掛已匯入".to_owned(),
                                Err(error) => error.to_string(),
                            };
                        }
                        cx.notify();
                    })
                    .ok();
                    this.update(cx, |this, cx| this.refresh_plugins(cx)).ok();
                }
            }
        })
        .detach();
    }

    fn open_native_calibre(&mut self, cx: &mut Context<Self>) {
        let custom = self.settings.calibre_path.clone();
        match CalibreRuntime::discover(&custom).and_then(|runtime| runtime.open_native_gui()) {
            Ok(()) => {
                if let Some(Overlay::Plugins(manager)) = &mut self.overlay {
                    manager.status =
                        "已開啟 Calibre；請到「偏好設定 → 外掛」使用外掛原生設定頁。".to_owned();
                }
            }
            Err(error) => {
                if let Some(Overlay::Plugins(manager)) = &mut self.overlay {
                    manager.status = error.to_string();
                }
            }
        }
        cx.notify();
    }

    fn on_reader_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(Overlay::Reader(reader)) = &mut self.overlay else {
            return;
        };
        match event.keystroke.key.as_str() {
            "escape" => {
                self.overlay = None;
            }
            "left" | "up" => {
                if reader.mode != ReaderMode::Scroll && reader.page > 0 {
                    reader.page -= 1;
                    if let Some(entry) = self.comics.get(reader.comic_index) {
                        reader.ensure_visible(entry);
                    }
                }
            }
            "right" | "down" => {
                if reader.mode != ReaderMode::Scroll && reader.page + 1 < reader.total() {
                    reader.page += 1;
                    if let Some(entry) = self.comics.get(reader.comic_index) {
                        reader.ensure_visible(entry);
                    }
                }
            }
            _ => return,
        }
        cx.notify();
    }

    fn render_comic_list(
        &self,
        id: &'static str,
        scroll: &ScrollHandle,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let items: Vec<AnyElement> = self
            .order
            .iter()
            .enumerate()
            .map(|(row, index)| {
                let selected = self.selected.contains(&row);
                let comic = &self.comics[*index];
                div()
                    .id((id, row))
                    .h(px(26.))
                    .px_2()
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .rounded_sm()
                    .when(selected, |this| this.bg(rgb(0x0a84ff)))
                    .when(!selected, |this| {
                        this.hover(|style| style.bg(rgb(0x2c2c2e)))
                    })
                    .text_color(if selected {
                        rgb(0xffffff)
                    } else {
                        rgb(0xf2f2f7)
                    })
                    .text_sm()
                    .truncate()
                    .child(format!("{:04}. {}", row + 1, comic.comic_path))
                    .on_click(cx.listener(move |this, event, window, cx| {
                        this.on_row_click(row, event, window, cx)
                    }))
                    .into_any_element()
            })
            .collect();
        div()
            .id(id)
            .flex_1()
            .overflow_y_scroll()
            .track_scroll(scroll)
            .p_1()
            .children(items)
    }

    fn render_left_nav(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut row = div().flex().gap_1();
        if self.info_tab_visible {
            row = row.child(
                div()
                    .id("nav-info")
                    .flex_1()
                    .py_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .text_xs()
                    .bg(rgb(ACCENT))
                    .child(self.t("資訊"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_tab = Tab::Info;
                        cx.notify();
                    })),
            );
        }
        row = row
            .child(
                div()
                    .id("nav-settings")
                    .flex_1()
                    .py_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .text_xs()
                    .bg(rgb(PANEL_2))
                    .child(self.t("設定"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_tab = Tab::Settings;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("nav-about")
                    .flex_1()
                    .py_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor_pointer()
                    .text_xs()
                    .bg(rgb(PANEL_2))
                    .child(self.t("關於"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.active_tab = Tab::About;
                        cx.notify();
                    })),
            );
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(row)
            .child(
                div()
                    .truncate()
                    .text_xs()
                    .text_color(rgb(0x8e8e93))
                    .child(self.status.clone()),
            )
            .into_any_element()
    }

    fn render_left_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let folder_label = if self.library_root.as_os_str().is_empty() {
            self.t("選擇漫畫資料夾路徑")
        } else {
            self.library_root.display().to_string()
        };
        let dual = self.settings.dual_comic_layout;
        let mut list_area = div().flex_1().flex().overflow_hidden();
        if dual == 1 {
            list_area = list_area.flex_row().gap_1();
        } else {
            list_area = list_area.flex_col().gap_1();
        }
        list_area = list_area.child(self.render_comic_list("comic-list", &self.list_scroll, cx));
        if dual != 0 {
            list_area =
                list_area.child(self.render_comic_list("comic-list-2", &self.list_scroll_2, cx));
        }

        div()
            .relative()
            .w(px(230.))
            .flex_none()
            .p_2()
            .flex()
            .flex_col()
            .gap_2()
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .id("folder-button")
                    .h(px(34.))
                    .w_full()
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded_md()
                    .bg(rgb(PANEL_2))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .cursor_pointer()
                    .text_sm()
                    .truncate()
                    .child(folder_label)
                    .hover(|style| style.bg(rgb(0x3a3a3c)))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.pick_library_folder(window, cx)),
                    ),
            )
            .child(self.render_left_nav(cx))
            .child(
                div()
                    .flex()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .id("sort-manual")
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .text_sm()
                            .bg(rgb(PANEL_2))
                            .text_color(rgb(0xf2f2f7))
                            .child(self.t("手動"))
                            .on_click(cx.listener(|this, _, _, cx| this.sort_comics(0, cx))),
                    )
                    .child(
                        div()
                            .id("sort-name")
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgb(0x8e8e93))
                            .child(self.t("檔名"))
                            .hover(|style| style.bg(rgb(0x2c2c2e)))
                            .on_click(cx.listener(|this, _, _, cx| this.sort_comics(1, cx))),
                    )
                    .child(
                        div()
                            .id("sort-number")
                            .px_2()
                            .py_1()
                            .rounded_sm()
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgb(0x8e8e93))
                            .child(self.t("集數"))
                            .hover(|style| style.bg(rgb(0x2c2c2e)))
                            .on_click(cx.listener(|this, _, _, cx| this.sort_comics(2, cx))),
                    )
                    .child(div().flex_1())
                    .child(div().text_sm().text_color(rgb(0x8e8e93)).child(format!(
                        "{} / {} 本漫畫",
                        self.selected.len(),
                        self.comics.len()
                    ))),
            )
            .child(list_area)
            .into_any_element()
    }

    fn render_field(&self, spec: &'static FieldSpec, cx: &mut Context<Self>) -> AnyElement {
        let label = div()
            .w(px(102.))
            .flex_none()
            .text_sm()
            .text_color(rgb(0x8e8e93))
            .text_right()
            .child(self.t(spec.label));
        let editor: AnyElement = match spec.kind {
            FieldKind::Choice(options) => {
                let index = self.choices.get(spec.key).copied().unwrap_or(1);
                let value = options
                    .get(index)
                    .copied()
                    .filter(|value| !value.is_empty())
                    .unwrap_or("(未設定)");
                div()
                    .id(spec.key)
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded_sm()
                    .bg(input_bg())
                    .border_1()
                    .border_color(rgb(BORDER))
                    .cursor_pointer()
                    .text_sm()
                    .child(value.to_owned())
                    .child("▾")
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
                let height = if spec.kind == FieldKind::Multiline {
                    px(64.)
                } else {
                    px(28.)
                };
                let input = self
                    .editors
                    .get(spec.key)
                    .cloned()
                    .expect("editor field exists");
                div()
                    .flex_1()
                    .h(height)
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .bg(input_bg())
                    .border_1()
                    .border_color(rgb(BORDER))
                    .child(input)
                    .into_any_element()
            }
        };
        div()
            .flex()
            .gap_2()
            .items_start()
            .py_1()
            .child(label)
            .child(editor)
            .into_any_element()
    }

    fn render_info_tab(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let selected_count = self.selected.len();
        if selected_count == 0 {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(0x8e8e93))
                .child("請先選擇漫畫")
                .into_any_element();
        }

        let mut sections = div().flex().flex_col().gap_1();
        for (section_index, section) in SECTIONS.iter().enumerate() {
            let open = self.open_sections[section_index];
            let header = div()
                .id(section.key)
                .flex()
                .items_center()
                .gap_2()
                .px_1()
                .py_1()
                .cursor_pointer()
                .text_sm()
                .text_color(rgb(0xf2f2f7))
                .child(if open { "▾" } else { "▸" })
                .child(self.t(section.label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_sections[section_index] = !this.open_sections[section_index];
                    cx.notify();
                }));
            let mut block = div().flex().flex_col().child(header);
            if open {
                let mut content = div().flex().flex_col().pl_4();
                for spec in section.fields {
                    content = content.child(self.render_field(spec, cx));
                }
                block = block.child(content);
            }
            sections = sections.child(block);
        }

        let editor = div()
            .id("info-editor-scroll")
            .flex_1()
            .min_w(px(0.))
            .overflow_y_scroll()
            .track_scroll(&self.editor_scroll)
            .p_4()
            .child(sections);

        let layout = div()
            .w_full()
            .min_w(px(0.))
            .flex_1()
            .flex()
            .overflow_hidden()
            .child(editor);
        layout.into_any_element()
    }

    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let preview = self
            .selected_comics()
            .first()
            .and_then(|comic| comic.first_image.clone());
        let preview_element: AnyElement = if let Some(path) = preview {
            img(path)
                .object_fit(ObjectFit::Contain)
                .w_full()
                .h(px(190.))
                .into_any_element()
        } else {
            div()
                .h(px(190.))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(0x111111))
                .text_color(rgb(0x8e8e93))
                .child("無法顯示圖片")
                .into_any_element()
        };

        let results = self
            .search_results
            .iter()
            .enumerate()
            .map(|(index, result)| {
                let mut card = div()
                    .id(("result", index))
                    .mb_2()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(PANEL_2))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_xs();
                for (key_index, key) in [
                    "Title",
                    "Author(s)",
                    "Publisher",
                    "Languages",
                    "Identifiers",
                ]
                .into_iter()
                .enumerate()
                {
                    if let Some(value) = result.fields.get(key) {
                        card = card.child(
                            div()
                                .id(("result-field", index * 8 + key_index))
                                .cursor_pointer()
                                .hover(|style| style.text_color(rgb(0x64d2ff)))
                                .child(format!("{key}: {value}"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(result) = this.search_results.get(index).cloned() {
                                        this.apply_metadata_result(&result, cx);
                                    }
                                })),
                        );
                    }
                }
                if !result.tags().is_empty() {
                    card = card.child(
                        div().flex().flex_wrap().gap_1().children(
                            result
                                .tags()
                                .into_iter()
                                .enumerate()
                                .map(|(tag_index, tag)| {
                                    let tag_for_click = tag.clone();
                                    div()
                                        .id(("tag", index * 64 + tag_index))
                                        .px_1()
                                        .py_0p5()
                                        .rounded_sm()
                                        .bg(rgb(0x3a3a3c))
                                        .cursor_pointer()
                                        .child(tag)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.apply_tag(&tag_for_click, cx)
                                        }))
                                }),
                        ),
                    );
                }
                card
            })
            .collect::<Vec<_>>();

        div()
            .w(px(250.))
            .flex_none()
            .border_l_1()
            .border_color(rgb(BORDER))
            .flex()
            .flex_col()
            .overflow_hidden()
            .pt(px(58.))
            .child(div().p_2().child(preview_element))
            .child(
                div()
                    .px_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xf2f2f7))
                            .child("Calibre 中繼資料"),
                    )
                    .child(
                        div()
                            .h(px(26.))
                            .px_2()
                            .rounded_sm()
                            .bg(input_bg())
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(self.search_title.clone()),
                    )
                    .child(
                        div()
                            .h(px(26.))
                            .px_2()
                            .rounded_sm()
                            .bg(input_bg())
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(self.search_author.clone()),
                    )
                    .child(
                        div()
                            .h(px(26.))
                            .px_2()
                            .rounded_sm()
                            .bg(input_bg())
                            .border_1()
                            .border_color(rgb(BORDER))
                            .child(self.search_isbn.clone()),
                    )
                    .child(
                        button("search-button", self.t("搜尋"), true)
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| this.run_calibre_search(cx))),
                    ),
            )
            .child(
                div()
                    .id("sidebar-results")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.sidebar_scroll)
                    .p_2()
                    .children(results),
            )
            .into_any_element()
    }

    fn render_settings_tab(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let font_size = self.settings.font_size;
        let lang = if self.settings.lang.is_empty() {
            "(預設)".to_owned()
        } else {
            self.settings.lang.clone()
        };
        let dual = match self.settings.dual_comic_layout {
            1 => self.t("左右並排"),
            2 => self.t("上下垂直"),
            _ => self.t("關閉"),
        };
        let calibre_status = self.calibre_status.clone();

        div()
            .id("settings-scroll")
            .flex_1()
            .overflow_y_scroll()
            .p_6()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_lg()
                    .text_color(rgb(0xf2f2f7))
                    .child(self.t("設定")),
            )
            .child(
                self.setting_row(
                    "字體大小：",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon_button("font-minus", "−").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.settings.font_size =
                                    this.settings.font_size.saturating_sub(1).max(8);
                                this.save_settings(cx);
                            },
                        )))
                        .child(
                            div()
                                .w(px(36.))
                                .text_center()
                                .text_color(rgb(0xf2f2f7))
                                .child(font_size.to_string()),
                        )
                        .child(icon_button("font-plus", "+").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.settings.font_size = (this.settings.font_size + 1).min(30);
                                this.save_settings(cx);
                            },
                        ))),
                    cx,
                ),
            )
            .child(
                self.setting_row(
                    "圖片附檔名：",
                    div()
                        .flex_1()
                        .h(px(28.))
                        .px_2()
                        .rounded_sm()
                        .bg(input_bg())
                        .border_1()
                        .border_color(rgb(BORDER))
                        .child(self.image_ext_input.clone()),
                    cx,
                ),
            )
            .child(
                self.setting_row(
                    "允許檔案：",
                    div()
                        .flex_1()
                        .h(px(28.))
                        .px_2()
                        .rounded_sm()
                        .bg(input_bg())
                        .border_1()
                        .border_color(rgb(BORDER))
                        .child(self.allow_files_input.clone()),
                    cx,
                ),
            )
            .child(self.setting_action_row(
                "語言選擇：",
                lang,
                false,
                cx.listener(|this, _, _, cx| this.open_language_choice(cx)),
                cx,
            ))
            .child(
                self.setting_row(
                    "Calibre路徑：",
                    div()
                        .flex_1()
                        .flex()
                        .gap_1()
                        .child(
                            div()
                                .flex_1()
                                .h(px(28.))
                                .px_2()
                                .rounded_sm()
                                .bg(input_bg())
                                .border_1()
                                .border_color(rgb(BORDER))
                                .child(self.calibre_path_input.clone()),
                        )
                        .child(
                            button("calibre-browse", "瀏覽", false).on_click(cx.listener(
                                |_this, _, _, cx| {
                                    let receiver = cx.prompt_for_paths(PathPromptOptions {
                                        files: false,
                                        directories: true,
                                        multiple: false,
                                        prompt: Some("選擇 Calibre 目錄".into()),
                                    });
                                    cx.spawn(async move |this, cx| {
                                        if let Ok(Ok(Some(paths))) = receiver.await
                                            && let Some(path) = paths.into_iter().next()
                                        {
                                            this.update(cx, |this, cx| {
                                                this.settings.calibre_path =
                                                    path.display().to_string();
                                                this.calibre_path_input.update(cx, |input, cx| {
                                                    input.set_content(
                                                        this.settings.calibre_path.clone(),
                                                        cx,
                                                    )
                                                });
                                                this.refresh_calibre_status();
                                                this.save_settings(cx);
                                            })
                                            .ok();
                                        }
                                    })
                                    .detach();
                                },
                            )),
                        ),
                    cx,
                ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(if self.calibre_status.starts_with("已找到") {
                        rgb(0x30d158)
                    } else {
                        rgb(0xff9f0a)
                    })
                    .child(calibre_status),
            )
            .child(self.setting_action_row(
                "雙列表佈局：",
                dual,
                false,
                cx.listener(|this, _, _, cx| this.open_dual_layout_choice(cx)),
                cx,
            ))
            .child(
                div()
                    .mt_3()
                    .pt_3()
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_base()
                            .text_color(rgb(0xf2f2f7))
                            .child("Calibre 外掛管理"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x8e8e93))
                            .child("管理內建與第三方 metadata 外掛；搜尋時可多選使用的外掛。"),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(button("plugin-manager", "開啟外掛管理", true).on_click(
                                cx.listener(|this, _, _, cx| this.open_plugin_manager(cx)),
                            ))
                            .child(
                                button("native-calibre", "開啟 Calibre 原生設定", false).on_click(
                                    cx.listener(|this, _, _, cx| this.open_native_calibre(cx)),
                                ),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn setting_row(
        &self,
        label: &str,
        content: impl IntoElement,
        _cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(px(120.))
                    .flex_none()
                    .text_sm()
                    .text_color(rgb(0x8e8e93))
                    .child(self.t(label)),
            )
            .child(div().flex_1().child(content))
            .into_any_element()
    }

    fn setting_action_row(
        &self,
        label: &str,
        value: String,
        _primary: bool,
        action: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
        _cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .w(px(120.))
                    .flex_none()
                    .text_sm()
                    .text_color(rgb(0x8e8e93))
                    .child(self.t(label)),
            )
            .child(
                div()
                    .id(("choice-setting", label.len()))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .rounded_sm()
                    .bg(input_bg())
                    .border_1()
                    .border_color(rgb(BORDER))
                    .cursor_pointer()
                    .text_sm()
                    .text_color(rgb(0xf2f2f7))
                    .child(value)
                    .child("▾")
                    .on_click(action),
            )
            .into_any_element()
    }

    fn render_about_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let author = self.t("逍遙 ( Xiao Yao )\n觀繁花而不與其爭艷\n處江湖而不染其煙塵");
        let software = self
            .t("版本: {version}\n姐姐大人永遠是對的")
            .replace("{version}", APP_VERSION);
        div()
            .id("about-scroll")
            .flex_1()
            .overflow_y_scroll()
            .p_6()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_2xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xf2f2f7))
                    .child(self.t("👻 作者資訊")),
            )
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(PANEL_2))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .text_color(rgb(0xf2f2f7))
                    .child(author),
            )
            .child(self.link("作者 Github 連結", "https://github.com/XiaoYao-Www", cx))
            .child(
                div()
                    .mt_4()
                    .text_2xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(rgb(0xf2f2f7))
                    .child(self.t("📦 軟體資訊")),
            )
            .child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(PANEL_2))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .text_color(rgb(0xf2f2f7))
                    .child(software),
            )
            .child(self.link(
                "專案 GitHub 專案連結",
                "https://github.com/XiaoYao-Www/onee_meta",
                cx,
            ))
            .into_any_element()
    }

    fn link(&self, label: &str, url: &'static str, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id(("link", label.len()))
            .cursor_pointer()
            .text_color(rgb(0x64d2ff))
            .underline()
            .child(self.t(label))
            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(url)))
            .into_any_element()
    }

    fn render_right_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut tabs = div()
            .id("tab-bar")
            .flex()
            .items_center()
            .border_b_1()
            .border_color(rgb(BORDER))
            .px_2()
            .pt(px(14.))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseUpEvent, window, cx| {
                    let scale = window.scale_factor();
                    let logical_x: f32 = event.position.x.into();
                    let logical_x = logical_x / scale;
                    let tab = if logical_x < 320.0 && this.info_tab_visible {
                        Tab::Info
                    } else if logical_x < 405.0 {
                        Tab::Settings
                    } else {
                        Tab::About
                    };
                    this.active_tab = tab;
                    cx.notify();
                }),
            );
        for (tab, label, id) in [
            (Tab::Info, self.t("資訊"), "tab-info-inline"),
            (Tab::Settings, self.t("設定"), "tab-settings-inline"),
            (Tab::About, self.t("關於"), "tab-about-inline"),
        ] {
            if tab == Tab::Info && !self.info_tab_visible {
                continue;
            }
            let active = self.active_tab == tab;
            tabs = tabs.child(
                div()
                    .id(id)
                    .px_4()
                    .py_2()
                    .cursor_pointer()
                    .text_sm()
                    .border_b_2()
                    .border_color(if active {
                        rgb(ACCENT)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if active { rgb(0xf2f2f7) } else { rgb(0x8e8e93) })
                    .when(!active, |this| {
                        this.hover(|style| style.text_color(rgb(0xf2f2f7)))
                    })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_tab = tab;
                        cx.notify();
                    })),
            );
        }

        let content = match self.active_tab {
            Tab::Info => self.render_info_tab(cx),
            Tab::Settings => self.render_settings_tab(cx),
            Tab::About => self.render_about_tab(cx),
        };
        let show_start = self.active_tab == Tab::Info;
        let mut panel = div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .p_1()
            .child(tabs)
            .child(content);
        if show_start {
            panel = panel.child(
                div().p_2().child(
                    button("start-button", self.t("儲存編輯"), true)
                        .w_full()
                        .py_2()
                        .font_weight(gpui::FontWeight::BOLD)
                        .on_click(cx.listener(|this, _, _, cx| this.start_process(cx))),
                ),
            );
        }
        panel.into_any_element()
    }

    fn render_reader(&mut self, reader: &mut ReaderState, cx: &mut Context<Self>) -> AnyElement {
        if let Some(entry) = self.comics.get(reader.comic_index) {
            reader.ensure_visible(entry);
        }
        let mut toolbar = div()
            .h(px(50.))
            .px_3()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(0x2c2c2e))
            .bg(rgb(0x1c1c1e))
            .child(
                div()
                    .max_w(px(260.))
                    .truncate()
                    .text_sm()
                    .text_color(rgb(0x8e8e93))
                    .child(reader.title.clone()),
            );
        for (mode, label) in [
            (ReaderMode::Single, "單頁"),
            (ReaderMode::Double, "雙頁"),
            (ReaderMode::Scroll, "滾動"),
        ] {
            let active = reader.mode == mode;
            toolbar = toolbar.child(
                div()
                    .id(("reader-mode", mode as usize))
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .text_sm()
                    .bg(if active {
                        rgb(0x636366)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if active { rgb(0xffffff) } else { rgb(0x8e8e93) })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(Overlay::Reader(reader)) = &mut this.overlay {
                            reader.mode = mode;
                            if let Some(entry) = this.comics.get(reader.comic_index) {
                                reader.ensure_visible(entry);
                            }
                        }
                        cx.notify();
                    })),
            );
        }
        toolbar = toolbar
            .child(div().flex_1())
            .child(
                button("reader-prev", "◀  上一頁", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(Overlay::Reader(reader)) = &mut this.overlay {
                            if reader.page > 0 {
                                reader.page -= 1;
                                if let Some(entry) = this.comics.get(reader.comic_index) {
                                    reader.ensure_visible(entry);
                                }
                            }
                        }
                        cx.notify();
                    },
                )),
            )
            .child(
                button("reader-next", "下一頁  ▶", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        if let Some(Overlay::Reader(reader)) = &mut this.overlay {
                            if reader.page + 1 < reader.total() {
                                reader.page += 1;
                                if let Some(entry) = this.comics.get(reader.comic_index) {
                                    reader.ensure_visible(entry);
                                }
                            }
                        }
                        cx.notify();
                    },
                )),
            )
            .child(div().flex_1())
            .child(div().text_sm().text_color(rgb(0x8e8e93)).child(format!(
                "{} / {}",
                if reader.total() == 0 {
                    0
                } else {
                    reader.page + 1
                },
                reader.total()
            )))
            .child(
                button("reader-close", "關閉", false)
                    .on_click(cx.listener(|this, _, _, cx| this.close_overlay(cx))),
            );

        let display: AnyElement = if reader.total() == 0 {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(0x8e8e93))
                .child("沒有可顯示的頁面")
                .into_any_element()
        } else {
            match reader.mode {
                ReaderMode::Single => {
                    if let Some(path) = reader.page_paths.get(&reader.page) {
                        img(path.clone())
                            .object_fit(ObjectFit::Contain)
                            .w_full()
                            .flex_1()
                            .h_full()
                            .into_any_element()
                    } else {
                        div()
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0x8e8e93))
                            .child("載入中…")
                            .into_any_element()
                    }
                }
                ReaderMode::Double => {
                    let left_half = div()
                        .flex_1()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center();
                    let right_half = div()
                        .flex_1()
                        .h_full()
                        .flex()
                        .items_center()
                        .justify_center();
                    let left = reader
                        .page_paths
                        .get(&reader.page)
                        .map(|path| {
                            img(path.clone())
                                .object_fit(ObjectFit::Contain)
                                .w_full()
                                .h_full()
                                .into_any_element()
                        })
                        .unwrap_or_else(|| {
                            div()
                                .text_color(rgb(0x8e8e93))
                                .child("載入中…")
                                .into_any_element()
                        });
                    let right = reader
                        .page_paths
                        .get(&(reader.page + 1))
                        .map(|path| {
                            img(path.clone())
                                .object_fit(ObjectFit::Contain)
                                .w_full()
                                .h_full()
                                .into_any_element()
                        })
                        .unwrap_or_else(|| {
                            div()
                                .text_color(rgb(0x8e8e93))
                                .child("—")
                                .into_any_element()
                        });
                    div()
                        .flex_1()
                        .h_full()
                        .flex()
                        .gap_2()
                        .child(left_half.child(left))
                        .child(right_half.child(right))
                        .into_any_element()
                }
                ReaderMode::Scroll => {
                    let pages = (0..reader.total())
                        .map(|page| {
                            let image = reader
                                .page_paths
                                .get(&page)
                                .map(|path| {
                                    img(path.clone())
                                        .object_fit(ObjectFit::Contain)
                                        .w_full()
                                        .h(px(900.))
                                        .into_any_element()
                                })
                                .unwrap_or_else(|| {
                                    div()
                                        .w_full()
                                        .h(px(900.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_color(rgb(0x8e8e93))
                                        .child(format!("第 {} 頁載入中…", page + 1))
                                        .into_any_element()
                                });
                            div().w_full().child(image).into_any_element()
                        })
                        .collect::<Vec<_>>();
                    div()
                        .id("reader-scroll")
                        .flex_1()
                        .overflow_y_scroll()
                        .track_scroll(&self.reader_scroll)
                        .children(pages)
                        .into_any_element()
                }
            }
        };

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(rgb(0x0d0d0d))
            .flex()
            .flex_col()
            .child(toolbar)
            .child(display)
            .into_any_element()
    }

    fn render_message(&self, message: &MessageDialog, cx: &mut Context<Self>) -> AnyElement {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(rgba(0x00000088))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(380.))
                    .p_5()
                    .rounded_lg()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_lg()
                            .text_color(if message.critical {
                                rgb(0xff453a)
                            } else {
                                rgb(0x30d158)
                            })
                            .child(message.title.clone()),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xf2f2f7))
                            .child(message.text.clone()),
                    )
                    .child(
                        div().flex().justify_end().child(
                            button("message-ok", "確定", true)
                                .on_click(cx.listener(|this, _, _, cx| this.close_overlay(cx))),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn render_loading(&self, loading: &LoadingState) -> AnyElement {
        let progress = loading.progress.map(|(current, total)| {
            let ratio = if total == 0 {
                0.0
            } else {
                current as f32 / total as f32
            };
            div()
                .w(px(260.))
                .h(px(8.))
                .rounded_full()
                .bg(rgba(0xffffff14))
                .child(
                    div()
                        .w(px(260. * ratio.max(0.02)))
                        .h_full()
                        .rounded_full()
                        .bg(rgb(0x7c7c80)),
                )
                .into_any_element()
        });
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(rgba(0x00000066))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(320.))
                    .p_5()
                    .rounded_lg()
                    .bg(rgba(0x1c1c1ee6))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(div().text_color(rgb(0xffffff)).child(loading.text.clone()))
                    .children(progress),
            )
            .into_any_element()
    }

    fn render_choice(&self, dialog: &ChoiceDialog, cx: &mut Context<Self>) -> AnyElement {
        let items = dialog
            .labels
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let value = dialog.values[index].clone();
                let purpose = dialog.purpose.clone();
                div()
                    .id(("choice-option", index))
                    .px_3()
                    .py_2()
                    .rounded_sm()
                    .cursor_pointer()
                    .text_sm()
                    .text_color(rgb(0xf2f2f7))
                    .hover(|style| style.bg(rgb(0x3a3a3c)))
                    .child(label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.choose(&value, &purpose, cx);
                    }))
            })
            .collect::<Vec<_>>();
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(rgba(0x00000088))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(340.))
                    .max_h(px(520.))
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .mb_2()
                            .text_lg()
                            .text_color(rgb(0xf2f2f7))
                            .child(dialog.title.clone()),
                    )
                    .child(
                        div()
                            .id("choice-list")
                            .overflow_y_scroll()
                            .max_h(px(400.))
                            .children(items),
                    )
                    .child(
                        div().mt_2().flex().justify_end().child(
                            button("choice-cancel", "取消", false)
                                .on_click(cx.listener(|this, _, _, cx| this.close_overlay(cx))),
                        ),
                    ),
            )
            .into_any_element()
    }

    fn render_plugins(
        &mut self,
        manager: &PluginManagerState,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let rows = manager
            .plugins
            .iter()
            .enumerate()
            .map(|(index, plugin)| {
                let selected = manager.selected.contains(&plugin.name);
                let name = plugin.name.clone();
                let toggle_name = plugin.name.clone();
                let remove_name = plugin.name.clone();
                let enabled = plugin.enabled;
                div()
                    .id(("plugin", index))
                    .flex()
                    .items_center()
                    .gap_2()
                    .p_2()
                    .rounded_sm()
                    .bg(rgb(PANEL_2))
                    .child(
                        div()
                            .id(("plugin-check", index))
                            .w(px(22.))
                            .cursor_pointer()
                            .child(if selected { "■" } else { "□" })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_plugin_selection(&name, cx)
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0xf2f2f7))
                                    .child(plugin.name.clone()),
                            )
                            .child(div().text_xs().text_color(rgb(0x8e8e93)).child(format!(
                                "{}  ·  {}  ·  {}",
                                plugin.version,
                                if plugin.enabled { "啟用" } else { "停用" },
                                plugin.author
                            ))),
                    )
                    .child(
                        button(
                            ("plugin-toggle", index),
                            if enabled { "停用" } else { "啟用" },
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_plugin_enabled(toggle_name.clone(), !enabled, cx)
                        })),
                    )
                    .child(
                        button(("plugin-remove", index), "移除", false).on_click(cx.listener(
                            move |this, _, _, cx| this.remove_plugin(remove_name.clone(), cx),
                        )),
                    )
            })
            .collect::<Vec<_>>();

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .occlude()
            .bg(rgba(0x00000088))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(720.))
                    .h(px(560.))
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(rgb(0xf2f2f7))
                                    .child("Calibre 外掛管理"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(button("plugins-refresh", "重新整理", false).on_click(
                                        cx.listener(|this, _, _, cx| this.refresh_plugins(cx)),
                                    ))
                                    .child(button("plugins-import", "匯入 ZIP", false).on_click(
                                        cx.listener(|this, _, _, cx| this.import_plugin(cx)),
                                    ))
                                    .child(
                                        button("plugins-native", "Calibre 設定", false).on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.open_native_calibre(cx)
                                            }),
                                        ),
                                    )
                                    .child(button("plugins-close", "關閉", true).on_click(
                                        cx.listener(|this, _, _, cx| this.close_overlay(cx)),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x8e8e93))
                            .child(manager.status.clone()),
                    )
                    .child(
                        div()
                            .id("plugin-list")
                            .flex_1()
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(rows),
                    )
                    .child(
                        div().text_xs().text_color(rgb(0x8e8e93)).child(
                            "勾選的外掛會用於下次 Calibre 搜尋；未勾選時使用全部已啟用外掛。",
                        ),
                    ),
            )
            .into_any_element()
    }

    fn render_overlay(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let mut overlay = self.overlay.take()?;
        let element = match &mut overlay {
            Overlay::Loading(loading) => self.render_loading(loading),
            Overlay::Message(message) => self.render_message(message, cx),
            Overlay::Choice(dialog) => self.render_choice(dialog, cx),
            Overlay::Reader(reader) => self.render_reader(reader, cx),
            Overlay::Plugins(manager) => self.render_plugins(manager, cx),
        };
        self.overlay = Some(overlay);
        Some(element)
    }
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

fn choice_placeholder(field: &FieldSpec) -> &'static str {
    match field.kind {
        FieldKind::Integer => "輸入{keep}保留原值",
        FieldKind::Multiline => "",
        _ => "",
    }
}

impl Render for OneeMetaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title(APP_NAME);
        let font_size = self.settings.font_size.clamp(8, 30) as f32;
        window.set_rem_size(px(font_size + 6.0));
        let root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(text_color())
            .text_size(px(font_size + 6.0))
            .on_key_down(cx.listener(|this, event, _, cx| this.on_reader_key(event, cx)));

        let sidebar_visible =
            self.active_tab == Tab::Info && self.info_tab_visible && self.selected.len() == 1;
        let right_panel = self.render_right_panel(cx);
        let mut body = div()
            .flex_1()
            .flex()
            .overflow_hidden()
            .child(self.render_left_panel(cx))
            .child(if sidebar_visible {
                div()
                    .w(px(420.))
                    .flex_none()
                    .child(right_panel)
                    .into_any_element()
            } else {
                right_panel
            });
        if sidebar_visible {
            body = body.child(self.render_sidebar(cx));
        }

        let mut root = root.child(body);
        if let Some(overlay) = self.render_overlay(cx) {
            root = root.child(overlay);
        }
        root
    }
}

pub fn run() {
    Application::new().run(|cx: &mut App| {
        crate::input::bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(900.), px(750.)), cx);
        let window = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(720.), px(520.))),
                    ..Default::default()
                },
                |_, cx| cx.new(OneeMetaApp::new),
            )
            .expect("open Onee Meta window");
        window
            .update(cx, |_, window, _| {
                window.set_window_title(APP_NAME);
                let scale = window.scale_factor();
                if (scale - 1.0).abs() > 0.01 {
                    window.resize(size(px(900. * scale), px(750. * scale)));
                }
            })
            .ok();
        cx.activate(true);
    });
}
