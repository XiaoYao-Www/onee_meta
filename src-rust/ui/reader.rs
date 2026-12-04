use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
};

use gpui::{
    App, Context, Focusable, IntoElement, KeyDownEvent, ObjectFit, Render, ScrollHandle, Styled,
    Window, div, img, prelude::*, px, rgb, rgba,
};
use onee_meta::{
    domain::ComicEntry,
    services,
    settings::{self, Settings},
    translations::Translator,
};

use super::{
    components::{ButtonKind, button},
    theme::{RADIUS_MD, SPACE_2, SPACE_3},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ReaderMode {
    Single,
    Double,
    Scroll,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Zoom {
    FitWidth,
    FitPage,
    Percent(u32),
}

pub struct ReaderWindow {
    entry: ComicEntry,
    focus_handle: gpui::FocusHandle,
    files: Vec<String>,
    page: usize,
    mode: ReaderMode,
    zoom: Zoom,
    page_paths: HashMap<usize, PathBuf>,
    loading: BTreeSet<usize>,
    error: Option<String>,
    scroll: ScrollHandle,
}

impl Focusable for ReaderWindow {
    fn focus_handle(&self, _: &App) -> gpui::FocusHandle {
        self.focus_handle.clone()
    }
}

impl ReaderWindow {
    pub fn new(
        entry: ComicEntry,
        settings: Settings,
        _translator: Translator,
        cx: &mut Context<Self>,
    ) -> Self {
        let files =
            services::page_names(&entry, &settings.image_exts_normalized()).unwrap_or_default();
        let mode = match settings.reader.mode.as_str() {
            "double" => ReaderMode::Double,
            "scroll" => ReaderMode::Scroll,
            _ => ReaderMode::Single,
        };
        let mut reader = Self {
            entry,
            focus_handle: cx.focus_handle(),
            files,
            page: 0,
            mode,
            zoom: Zoom::FitWidth,
            page_paths: HashMap::new(),
            loading: BTreeSet::new(),
            error: None,
            scroll: ScrollHandle::new(),
        };
        reader.ensure_page(0, cx);
        reader.ensure_page(1, cx);
        reader
    }

    fn total(&self) -> usize {
        self.files.len()
    }

    fn ensure_page(&mut self, page: usize, cx: &mut Context<Self>) {
        if page >= self.files.len()
            || self.page_paths.contains_key(&page)
            || self.loading.contains(&page)
        {
            return;
        }
        self.loading.insert(page);
        let entry = self.entry.clone();
        let page_name = self.files[page].clone();
        let cache = settings::cache_dir().join("reader-v3");
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { services::extract_page(&entry, &page_name, &cache) })
                .await;
            this.update(cx, |this, cx| {
                this.loading.remove(&page);
                match result {
                    Ok(path) => {
                        this.page_paths.insert(page, path);
                    }
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn ensure_visible(&mut self, cx: &mut Context<Self>) {
        match self.mode {
            ReaderMode::Single => self.ensure_page(self.page, cx),
            ReaderMode::Double => {
                self.ensure_page(self.page, cx);
                self.ensure_page(self.page + 1, cx);
            }
            ReaderMode::Scroll => {
                let height = 900.0;
                let offset: f32 = self.scroll.offset().y.into();
                let start = (offset / height).floor().max(0.0) as usize;
                let count = 3;
                for page in
                    start.saturating_sub(1)..=(start + count).min(self.total().saturating_sub(1))
                {
                    self.ensure_page(page, cx);
                }
            }
        }
    }

    fn go(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.mode == ReaderMode::Scroll {
            if let Some(next) = self.page.checked_add_signed(delta) {
                self.page = next.min(self.total().saturating_sub(1));
                self.scroll.scroll_to_item(self.page);
                self.ensure_visible(cx);
            }
            return;
        }
        let next = if delta < 0 {
            self.page.saturating_sub(delta.unsigned_abs())
        } else {
            (self.page + delta as usize).min(self.total().saturating_sub(1))
        };
        self.page = next;
        self.ensure_visible(cx);
    }

    fn set_mode(&mut self, mode: ReaderMode, cx: &mut Context<Self>) {
        self.mode = mode;
        self.page = self.page.min(self.total().saturating_sub(1));
        self.ensure_visible(cx);
    }

    fn toolbar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let button_theme = super::theme::Theme::resolve(
            onee_meta::settings::ThemeMode::Dark,
            gpui::WindowAppearance::Dark,
        );
        let mut toolbar = div()
            .h(px(48.))
            .flex_none()
            .px(px(SPACE_3))
            .flex()
            .items_center()
            .gap(px(SPACE_2))
            .border_b_1()
            .border_color(rgb(0x2C2D33))
            .bg(rgb(0x16171A));
        for (mode, label) in [
            (ReaderMode::Single, "單頁"),
            (ReaderMode::Double, "雙頁"),
            (ReaderMode::Scroll, "滾動"),
        ] {
            let active = self.mode == mode;
            toolbar = toolbar.child(
                div()
                    .id(("reader-mode", mode as usize))
                    .px(px(SPACE_3))
                    .py(px(6.))
                    .rounded(px(RADIUS_MD))
                    .cursor_pointer()
                    .text_sm()
                    .bg(if active {
                        rgb(0x2C2D33)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if active { rgb(0xE9E5DC) } else { rgb(0x9B968D) })
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_mode(mode, cx);
                        cx.notify();
                    })),
            );
        }
        toolbar
            .child(div().w(px(1.)).h(px(20.)).bg(rgb(0x2C2D33)))
            .child(
                div()
                    .id("zoom-cycle")
                    .px(px(SPACE_2))
                    .py(px(6.))
                    .rounded(px(RADIUS_MD))
                    .cursor_pointer()
                    .text_sm()
                    .text_color(rgb(0x9B968D))
                    .child(match self.zoom {
                        Zoom::FitWidth => "符合寬度",
                        Zoom::FitPage => "符合頁面",
                        Zoom::Percent(_value) => "自訂",
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.zoom = match this.zoom {
                            Zoom::FitWidth => Zoom::FitPage,
                            Zoom::FitPage => Zoom::Percent(100),
                            Zoom::Percent(_) => Zoom::FitWidth,
                        };
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .child(
                button(&button_theme, "◀", ButtonKind::Ghost, self.page > 0)
                    .id("reader-prev")
                    .on_click(cx.listener(|this, _, _, cx| this.go(-1, cx))),
            )
            .child(
                div()
                    .min_w(px(86.))
                    .text_sm()
                    .text_center()
                    .text_color(rgb(0x9B968D))
                    .child(format!(
                        "{} / {}",
                        if self.total() == 0 { 0 } else { self.page + 1 },
                        self.total()
                    )),
            )
            .child(
                button(
                    &button_theme,
                    "▶",
                    ButtonKind::Ghost,
                    self.page + 1 < self.total(),
                )
                .id("reader-next")
                .on_click(cx.listener(|this, _, _, cx| this.go(1, cx))),
            )
            .child(div().w(px(1.)).h(px(20.)).bg(rgb(0x2C2D33)))
            .child(
                button(&button_theme, "關閉", ButtonKind::Secondary, true)
                    .id("reader-close")
                    .on_click(cx.listener(|_, _, window, _| window.remove_window())),
            )
    }

    fn image_page(&self, page: usize) -> impl IntoElement {
        let path = self.page_paths.get(&page).cloned();
        let loading = path.is_none();
        div()
            .w_full()
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .when_some(path, |this, path| {
                this.child(img(path).object_fit(ObjectFit::Contain).w_full().h_full())
            })
            .when(loading, |this| {
                this.child(div().text_sm().text_color(rgb(0x77736B)).child("載入中…"))
            })
    }

    fn render_content(&self) -> impl IntoElement {
        if self.total() == 0 {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(rgb(0x9B968D))
                .child("此漫畫沒有可顯示的頁面")
                .into_any_element();
        }
        match self.mode {
            ReaderMode::Single => div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(0x0D0E10))
                .child(self.image_page(self.page))
                .into_any_element(),
            ReaderMode::Double => div()
                .flex_1()
                .min_h(px(0.))
                .flex()
                .gap(px(SPACE_2))
                .bg(rgb(0x0D0E10))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(self.image_page(self.page)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(self.image_page(self.page + 1)),
                )
                .into_any_element(),
            ReaderMode::Scroll => {
                let mut pages = div().flex().flex_col().w_full();
                for page in 0..self.total() {
                    pages = pages.child(
                        div()
                            .w_full()
                            .h(px(900.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.image_page(page)),
                    );
                }
                div()
                    .id("reader-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .bg(rgb(0x0D0E10))
                    .child(pages)
                    .into_any_element()
            }
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => window.remove_window(),
            "left" | "up" => {
                self.go(-1, cx);
                cx.notify();
            }
            "right" | "down" | "pagedown" => {
                self.go(1, cx);
                cx.notify();
            }
            "pageup" => {
                self.go(-1, cx);
                cx.notify();
            }
            "home" => {
                self.page = 0;
                self.ensure_visible(cx);
                cx.notify();
            }
            "end" => {
                self.page = self.total().saturating_sub(1);
                self.ensure_visible(cx);
                cx.notify();
            }
            "+" => {
                self.zoom = Zoom::Percent(125);
                cx.notify();
            }
            "-" => {
                self.zoom = Zoom::Percent(75);
                cx.notify();
            }
            "f" => {
                self.zoom = match self.zoom {
                    Zoom::FitWidth => Zoom::FitPage,
                    _ => Zoom::FitWidth,
                };
                cx.notify();
            }
            _ => {}
        }
    }
}

impl Render for ReaderWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title(&format!("閱讀器 — {}", self.entry.comic_path));
        self.ensure_visible(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0D0E10))
            .text_color(rgb(0xE9E5DC))
            .key_context("reader")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event, window, cx| this.on_key(event, window, cx)))
            .child(self.toolbar(cx))
            .child(self.render_content())
            .when_some(self.error.clone(), |this, error| {
                this.child(
                    div()
                        .absolute()
                        .bottom(px(16.))
                        .left(px(16.))
                        .right(px(16.))
                        .p(px(SPACE_3))
                        .rounded(px(RADIUS_MD))
                        .bg(rgb(0x3A1E1E))
                        .text_sm()
                        .text_color(rgb(0xF0A8A0))
                        .child(error),
                )
            })
    }
}
