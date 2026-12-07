//! The few colors and pieces every screen is drawn with: neutral grounds, three shades of text, one accent, and
//! orange and red only for what waits on a person and what went wrong.

use gpui::{ElementId, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px, rgb};

pub const CANVAS: u32 = 0xf5f5f5;
pub const SURFACE: u32 = 0xffffff;
pub const BORDER: u32 = 0xe2e4e8;
pub const TEXT: u32 = 0x1f2328;
pub const SECONDARY: u32 = 0x57606a;
pub const MUTED: u32 = 0x8b949e;
pub const ACCENT: u32 = 0x2f6fde;
/// The accent's ground: the selected session, what the user wrote.
pub const ACCENT_SOFT: u32 = 0xeaf1fc;
pub const WAITING: u32 = 0xd35400;
pub const WAITING_SOFT: u32 = 0xfdf3ec;
pub const ERROR: u32 = 0xc0392b;
pub const ERROR_SOFT: u32 = 0xfbeceb;
pub const ONLINE: u32 = 0x2da44e;
/// Inline code, set apart from the text around it.
pub const CODE: u32 = 0xa3365a;

/// A monospace font each platform has; GPUI falls back to its own when it is missing.
pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "DejaVu Sans Mono"
};

/// A filled button in the accent, or an outlined one for what is less often pressed.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, enabled: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h_8()
        .px_3()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_md()
        .text_sm()
        .bg(rgb(ACCENT))
        .text_color(rgb(SURFACE))
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(0x2a63c7))))
        .child(label.into())
}

pub fn quiet_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h_8()
        .px_3()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(SURFACE))
        .text_sm()
        .text_color(rgb(TEXT))
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(CANVAS))))
        .child(label.into())
}

/// A box of monospace text, scrolled within `max_height` when it is taller.
pub fn mono_box(id: impl Into<ElementId>, text: impl Into<SharedString>, max_height: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .max_h(px(max_height))
        .overflow_y_scroll()
        .px_2()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(BORDER))
        .bg(rgb(CANVAS))
        .font_family(MONO)
        .text_xs()
        .child(text.into())
}

/// A small round mark of a state.
pub fn dot(color: u32) -> impl IntoElement {
    div().flex_none().size(px(8.)).rounded_full().bg(rgb(color))
}

/// A short label in a color on a light ground of it.
pub fn badge(label: impl Into<SharedString>, color: u32, ground: u32) -> impl IntoElement {
    div()
        .flex_none()
        .px_2()
        .rounded_md()
        .text_xs()
        .text_color(rgb(color))
        .bg(rgb(ground))
        .child(label.into())
}

/// `text` cut to at most `max` characters, marked where it was cut.
pub fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}
