use gpui::{
    App, Application, Bounds, Context, IntoElement, Render, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, rgb, size,
};
use onee_meta::domain::ComicInfo;

pub fn run() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1200.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| OneeMetaWindow::default()),
        )
        .expect("open Onee Meta window");
        cx.activate(true);
    });
}

#[derive(Default)]
struct OneeMetaWindow {
    library_hint: String,
    metadata: ComicInfo,
}

impl Render for OneeMetaWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let field = |label: &str, value: &str| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(0x9ca3af))
                        .child(label.to_owned()),
                )
                .child(
                    div()
                        .h(px(34.))
                        .px_3()
                        .flex()
                        .items_center()
                        .rounded_md()
                        .bg(rgb(0x252a35))
                        .border_1()
                        .border_color(rgb(0x3b4354))
                        .text_color(rgb(0xe5e7eb))
                        .child(if value.is_empty() {
                            "保留原值".to_owned()
                        } else {
                            value.to_owned()
                        }),
                )
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x111318))
            .text_color(rgb(0xf3f4f6))
            .child(
                div()
                    .h(px(64.))
                    .px_6()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(0x2b303b))
                    .child(
                        div()
                            .text_xl()
                            .font_weight(gpui::FontWeight::BOLD)
                            .child("Onee Meta"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x9ca3af))
                            .child("Windows preview · GPUI"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .overflow_hidden()
                    .child(
                        div()
                            .w(px(360.))
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .border_r_1()
                            .border_color(rgb(0x2b303b))
                            .child(
                                div()
                                    .flex()
                                    .justify_between()
                                    .items_center()
                                    .child(div().text_lg().child("漫畫庫"))
                                    .child(
                                        div()
                                            .px_3()
                                            .py_2()
                                            .rounded_md()
                                            .bg(rgb(0x2563eb))
                                            .child("選擇資料夾"),
                                    ),
                            )
                            .child(div().text_sm().text_color(rgb(0x9ca3af)).child(
                                if self.library_hint.is_empty() {
                                    "尚未選擇資料夾。Windows 原生選擇器將在下一個互動迭代接入。"
                                        .to_owned()
                                } else {
                                    self.library_hint.clone()
                                },
                            ))
                            .child(
                                div()
                                    .mt_3()
                                    .p_4()
                                    .rounded_lg()
                                    .bg(rgb(0x191d25))
                                    .border_1()
                                    .border_color(rgb(0x2b303b))
                                    .text_sm()
                                    .text_color(rgb(0x9ca3af))
                                    .child(
                                        "掃描結果會顯示於此，支援資料夾式漫畫與 ComicInfo.xml。",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .p_6()
                            .child(
                                div()
                                    .mb_5()
                                    .child(
                                        div()
                                            .text_2xl()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .child("批次編輯中繼資料"),
                                    )
                                    .child(div().mt_1().text_sm().text_color(rgb(0x9ca3af)).child(
                                        "空白代表保留原值；核心層可供 Linux 與 Android 重用。",
                                    )),
                            )
                            .child(
                                div()
                                    .grid()
                                    .grid_cols(2)
                                    .gap_4()
                                    .child(field("標題", &self.metadata.title))
                                    .child(field("系列", &self.metadata.series))
                                    .child(field("集數", &self.metadata.number))
                                    .child(field("作者", &self.metadata.writer))
                                    .child(field("類型", &self.metadata.genre))
                                    .child(field("標籤", &self.metadata.tags))
                                    .child(
                                        div()
                                            .col_span(2)
                                            .child(field("簡介", &self.metadata.summary)),
                                    ),
                            )
                            .child(
                                div().mt_6().flex().justify_end().child(
                                    div()
                                        .px_5()
                                        .py_3()
                                        .rounded_md()
                                        .bg(rgb(0x16a34a))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .child("開始處理"),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .h(px(30.))
                    .px_5()
                    .flex()
                    .items_center()
                    .border_t_1()
                    .border_color(rgb(0x2b303b))
                    .text_sm()
                    .text_color(rgb(0x9ca3af))
                    .child("就緒 · Rust core / GPUI Windows shell"),
            )
    }
}
