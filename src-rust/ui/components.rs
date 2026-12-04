#![allow(dead_code)]
//! Shared visual components. All colors and dimensions come from `theme.rs`.

use super::theme::{
    CONTROL, HIT_MIN, PRIMARY_CONTROL, RADIUS_LG, RADIUS_MD, RADIUS_SM, SPACE_2, SPACE_3, SPACE_4,
    Theme,
};
use gpui::{Div, SharedString, div, prelude::*, px, rgb};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(
    theme: &Theme,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    enabled: bool,
) -> Div {
    let label: SharedString = label.into();
    let (bg, fg, border) = match kind {
        ButtonKind::Primary => (
            if enabled {
                theme.accent
            } else {
                theme.surface_pressed
            },
            if enabled {
                if theme.dark { 0xFFFFFF } else { 0xFFFFFF }
            } else {
                theme.text_faint
            },
            if enabled { theme.accent } else { theme.border },
        ),
        ButtonKind::Danger => (
            if enabled {
                theme.danger
            } else {
                theme.surface_pressed
            },
            if enabled { 0xFFFFFF } else { theme.text_faint },
            if enabled { theme.danger } else { theme.border },
        ),
        ButtonKind::Secondary => (
            theme.surface_raised,
            if enabled {
                theme.text
            } else {
                theme.text_faint
            },
            theme.border,
        ),
        ButtonKind::Ghost => (
            theme.surface,
            if enabled {
                theme.text_muted
            } else {
                theme.text_faint
            },
            theme.surface,
        ),
    };

    let height = if kind == ButtonKind::Primary {
        PRIMARY_CONTROL
    } else {
        CONTROL
    };
    let mut button = div()
        .h(px(height))
        .px(px(SPACE_3))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(SPACE_2))
        .rounded(px(RADIUS_MD))
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .border_1()
        .border_color(rgb(border));
    if enabled {
        button = button
            .cursor_pointer()
            .hover(move |style| style.bg(rgb(hover_color(theme, kind))));
    } else {
        button = button.opacity(0.72);
    }
    button.child(label)
}

fn hover_color(theme: &Theme, kind: ButtonKind) -> u32 {
    match kind {
        ButtonKind::Primary => theme.accent_hover,
        ButtonKind::Danger => {
            if theme.dark {
                0xEA6B60
            } else {
                0xC94A42
            }
        }
        ButtonKind::Secondary => theme.surface_hover,
        ButtonKind::Ghost => theme.surface_hover,
    }
}

fn active_color(theme: &Theme, kind: ButtonKind) -> u32 {
    match kind {
        ButtonKind::Primary => theme.accent_pressed,
        ButtonKind::Danger => theme.accent_pressed,
        ButtonKind::Secondary | ButtonKind::Ghost => theme.surface_pressed,
    }
}

pub fn icon_button(theme: &Theme, label: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    div()
        .size(px(HIT_MIN))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_MD))
        .text_color(rgb(theme.text_muted))
        .text_sm()
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(rgb(theme.surface_hover))
                .text_color(rgb(theme.text))
        })
        .child(label)
}

pub fn field_shell(theme: &Theme, height: f32) -> Div {
    div()
        .h(px(height))
        .w_full()
        .px(px(SPACE_2))
        .rounded(px(RADIUS_SM))
        .bg(rgb(theme.canvas))
        .border_1()
        .border_color(rgb(theme.border))
        .flex()
        .items_center()
}

pub fn chip(theme: &Theme, label: impl Into<SharedString>, active: bool) -> Div {
    let label: SharedString = label.into();
    let mut chip = div()
        .h(px(24.))
        .px(px(SPACE_2))
        .flex()
        .items_center()
        .rounded(px(RADIUS_SM))
        .text_xs()
        .border_1()
        .border_color(rgb(if active { theme.accent } else { theme.border }))
        .bg(rgb(if active { theme.accent } else { theme.surface }))
        .text_color(rgb(if active {
            if theme.dark { 0xFFFFFF } else { 0xFFFFFF }
        } else {
            theme.text_muted
        }))
        .child(label);
    if !active {
        chip = chip.hover(move |style| style.bg(rgb(theme.surface_hover)));
    }
    chip
}

pub fn section_label(theme: &Theme, label: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    div()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(theme.text_faint))
        .child(label)
}

pub fn panel(theme: &Theme) -> Div {
    div()
        .rounded(px(RADIUS_LG))
        .bg(rgb(theme.surface_raised))
        .border_1()
        .border_color(rgb(theme.border))
}

pub fn empty_state(
    theme: &Theme,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Div {
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    div()
        .w_full()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(SPACE_2))
        .px(px(SPACE_4))
        .child(
            div()
                .text_lg()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(theme.text))
                .child(title),
        )
        .child(
            div()
                .max_w(px(360.))
                .text_sm()
                .text_center()
                .text_color(rgb(theme.text_muted))
                .child(description),
        )
}

pub fn divider(theme: &Theme) -> Div {
    div().h(px(1.)).w_full().bg(rgb(theme.border))
}

pub fn tag(theme: &Theme, label: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    div()
        .px(px(SPACE_2))
        .py(px(2.))
        .rounded(px(RADIUS_SM))
        .bg(rgb(theme.surface_pressed))
        .text_xs()
        .text_color(rgb(theme.text_muted))
        .child(label)
}
