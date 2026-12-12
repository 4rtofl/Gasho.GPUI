//! gasho-web's dark theme (`.dark` of `apps/web/src/index.css`, its oklch values in sRGB) and the few pieces every
//! screen is drawn with: neutral grounds, white text, a white primary button, and amber, emerald, sky and violet only
//! for the states of sessions.

use gpui::{
    AnyElement, ClipboardItem, ElementId, Hsla, IntoElement, ParentElement, Rgba, SharedString, Styled, div,
    prelude::*, px, rgb, rgba,
};

use super::anim::{self, Slots};
use super::fonts::mono_text;
use super::icons::icon;

/// oklch(0.145 0 0)
pub const BACKGROUND: u32 = 0x0a0a0a;
/// oklch(0.985 0 0)
pub const FOREGROUND: u32 = 0xfafafa;
/// oklch(0.18 0 0)
pub const SURFACE: u32 = 0x121212;
/// oklch(0.205 0 0)
pub const CARD: u32 = 0x171717;
pub const POPOVER: u32 = CARD;
/// oklch(0.22 0 0)
pub const SURFACE_RAISED: u32 = 0x1b1b1b;
/// oklch(0.26 0 0)
pub const SURFACE_HOVER: u32 = 0x242424;
/// oklch(0.269 0 0)
pub const SECONDARY: u32 = 0x262626;
// gasho-web names the same gray by what it is the ground of; the session screen of the next phase uses them.
#[allow(dead_code)]
pub const MUTED: u32 = SECONDARY;
#[allow(dead_code)]
pub const ACCENT_BG: u32 = SECONDARY;
/// oklch(0.708 0 0)
pub const MUTED_FG: u32 = 0xa1a1a1;
/// neutral-500: text dimmer than [`MUTED_FG`] (the line under a row, a hint).
pub const SUBTLE_FG: u32 = 0x737373;
/// oklch(0.922 0 0)
pub const PRIMARY: u32 = 0xe5e5e5;
pub const PRIMARY_FG: u32 = 0x171717;
/// oklch(0.704 0.191 22.216)
pub const DESTRUCTIVE: u32 = 0xff6467;
#[allow(dead_code)]
pub const RING: u32 = 0x737373;
/// `dark:bg-neutral-950`
pub const SIDEBAR_BG: u32 = 0x0a0a0a;
/// `dark:border-neutral-800`
pub const SIDEBAR_BORDER: u32 = 0x262626;

/// Working, waiting for an answer.
pub const AMBER: u32 = 0xf59e0b;
/// Idle, online.
pub const EMERALD: u32 = 0x10b981;
/// A question (AskUserQuestion), work in the background.
pub const SKY: u32 = 0x0ea5e9;
/// A plan (ExitPlanMode).
pub const VIOLET: u32 = 0x8b5cf6;
/// No session (neutral-500).
pub const NEUTRAL_DOT: u32 = 0x737373;
/// A state not known, as while its working server is offline (neutral-700).
pub const UNKNOWN_DOT: u32 = 0x404040;

pub const RADIUS_SM: f32 = 6.0;
pub const RADIUS_MD: f32 = 8.0;
pub const RADIUS_LG: f32 = 10.0;
pub const RADIUS_XL: f32 = 14.0;
pub const RADIUS_2XL: f32 = 18.0;
/// The message box of the session screen.
pub const RADIUS_COMPOSER: f32 = 24.0;

/// White at 10%.
pub fn border() -> Rgba {
    rgba(0xffffff1a)
}

/// White at 22%.
pub fn border_hover() -> Rgba {
    rgba(0xffffff38)
}

/// White at 15%.
pub fn input_border() -> Rgba {
    rgba(0xffffff26)
}

/// A color at about 10%, for the ground of a mark in it.
pub fn soft(color: u32) -> Rgba {
    rgba((color << 8) | 0x1a)
}

/// A color at about 40%, for the border of a card in it.
pub fn edge(color: u32) -> Rgba {
    rgba((color << 8) | 0x66)
}

/// A monospace font each platform has; GPUI falls back to its own when it is missing.
pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "Liberation Mono"
};

fn button_base(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
) -> gpui::Stateful<gpui::Div> {
    let marked = mark.is_some();
    div()
        .id(id)
        .h_8()
        .px_3()
        .flex()
        .flex_none()
        .whitespace_nowrap()
        .items_center()
        .justify_center()
        .gap_1()
        .when(marked, |b| b.gap(px(6.)))
        .rounded(px(RADIUS_MD))
        .text_sm()
        .font_weight(gpui::FontWeight::MEDIUM)
        .children(mark)
        .child(label.into())
}

pub(super) fn command_line(id: impl Into<ElementId>, command: String) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .w_full()
        .px_2()
        .py_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(border())
        .cursor_pointer()
        .hover(|b| b.border_color(border_hover()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(MONO)
                .text_size(px(11.))
                .child(mono_text(command.clone())),
        )
        .child(icon("copy", 14., rgb(MUTED_FG)))
        .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(command.clone())))
}

/// The primary button: white, with black text.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, enabled: bool) -> gpui::Stateful<gpui::Div> {
    button_marked(id, label, None, enabled)
}

/// [`button`] with `mark` before its label, 6px from it as gasho-web puts an icon there (`mr-1.5`, `gap-1.5`).
pub(super) fn button_marked(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    button_base(id, label, mark)
        .bg(rgb(PRIMARY))
        .text_color(rgb(PRIMARY_FG))
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(0xd4d4d4))))
}

/// A secondary button, for what is less often pressed.
pub fn quiet_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    button_base(id, label, None)
        .bg(rgb(SECONDARY))
        .text_color(rgb(FOREGROUND))
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(rgb(0x303030))))
}

/// A button that removes or stops something, in red text.
pub fn danger_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    button_base(id, label, None)
        .text_color(rgb(DESTRUCTIVE))
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer().hover(|b| b.bg(soft(DESTRUCTIVE))))
}

/// A small round mark of a state.
pub fn dot(color: u32) -> impl IntoElement {
    div().flex_none().size(px(8.)).rounded_full().bg(rgb(color))
}

/// Whether the dot of a state pings: while the state is one of work (gasho-web's `StatusDot` while busy or waiting,
/// `Badge`'s `pulse`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ping {
    Still,
    Pinging,
}

impl Ping {
    pub(super) fn if_working(working: bool) -> Self {
        if working { Self::Pinging } else { Self::Still }
    }
}

/// The round mark of a state, `size` across, pinging or still. A pinging one is laid out `over` the layer of the cached
/// view it is drawn in, where there is one, as [`anim::Motion::over`]; `id` names its ping there among the layer's.
pub(super) fn state_dot(
    id: impl Into<ElementId>,
    color: u32,
    size: f32,
    ping: Ping,
    over: Option<&Slots>,
) -> AnyElement {
    match (ping, over) {
        (Ping::Still, _) => div()
            .flex_none()
            .size(px(size))
            .rounded_full()
            .bg(rgb(color))
            .into_any_element(),
        (Ping::Pinging, Some(layer)) => anim::pinging_dot(id, color, size).over(layer).into_any_element(),
        (Ping::Pinging, None) => anim::pinging_dot(id, color, size).into_any_element(),
    }
}

/// What stands for a state where gasho-web shows its `StatusDot`: a dot of the state's color, pinging or still, or a
/// bell in its place while a response or a question has not been seen yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StatusDot {
    Dot { color: u32, ping: Ping },
    Bell,
}

/// `dot`, `size` across (a bell spills out of it), laid out `over` the layer of the cached view it is drawn in, where
/// there is one, when it moves. `id` names its ping among the layer's parts; its bell is named apart from it, for the
/// bell that comes in place of a pinging dot to shake as it comes.
pub(super) fn status_dot(id: impl Into<ElementId>, dot: StatusDot, size: f32, over: Option<&Slots>) -> AnyElement {
    match dot {
        StatusDot::Dot { color, ping } => state_dot(id, color, size, ping, over),
        StatusDot::Bell => {
            let bell = anim::shaking_bell(ElementId::NamedChild(Box::new(id.into()), "bell".into()), size);
            match over {
                Some(layer) => bell.over(layer).into_any_element(),
                None => bell.into_any_element(),
            }
        }
    }
}

/// `animate-spin` on the Lucide icon `name`, `size` across, in what is drawn at `opacity`. It is laid out `over` the
/// layer of the cached view it is drawn in, which draws it apart from what it is in: the opacity is put in its color.
pub(super) fn spinning(
    id: impl Into<ElementId>,
    name: &'static str,
    size: f32,
    color: impl Into<Hsla>,
    opacity: f32,
    over: &Slots,
) -> AnyElement {
    anim::spinner(id, name, size, color.into().opacity(opacity))
        .over(over)
        .into_any_element()
}

/// A key of a shortcut, as a keycap.
pub fn kbd(label: impl Into<SharedString>) -> impl IntoElement {
    div()
        .flex_none()
        .whitespace_nowrap()
        .px(px(4.))
        .rounded(px(4.))
        .border_1()
        .border_color(rgb(SIDEBAR_BORDER))
        .text_size(px(10.))
        .text_color(rgb(SUBTLE_FG))
        .child(label.into())
}

/// `text` cut to at most `max` characters, marked where it was cut.
pub fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

/// The modifier the shortcuts are pressed with, as a keycap shows it.
pub fn shortcut(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{key}")
    } else {
        format!("Ctrl+{key}")
    }
}
