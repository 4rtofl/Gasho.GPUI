//! The terminal component of built-in plugins, as the `Terminal` of gasho-web's plugin SDK (`plugins/terminal.tsx`):
//! the shell of the session's folder in the side panel, drawn from [`Terminal`]'s screen. Keys go to the shell as they
//! are typed (IME commits through the platform's input handler); those with ⌘ (the platform key) stay the window's.

use std::{ops::Range, time::Duration};

use gasho_gpui::{
    plugin::{PluginInfo, installed_builtin},
    state::{ClientToHub, HubToClient},
    terminal::{REQUEST_PREFIX, Size, Status, Terminal},
};
use gpui::{
    AnyElement, App, Bounds, Context, CursorStyle, ElementInputHandler, EntityInputHandler, FontStyle, FontWeight,
    KeyDownEvent, Keystroke, MouseButton, Pixels, Point, TextRun, UTF16Selection, UnderlineStyle, Window, canvas, div,
    fill, font, point, prelude::*, px, rgb, size,
};

use super::theme::TwText;
use super::{
    Link, Root, Screen, SidePanel,
    builtin_plugins::Plugin,
    dock_panel::Heading,
    fonts::cjk_in_sans,
    theme::{FOREGROUND, MONO, MUTED_FG, border, quiet_button},
};

const BG: u32 = 0x16171b;
const FG: u32 = 0xe5e5e5;
const FONT_SIZE: Pixels = px(13.);
const ROW_HEIGHT: Pixels = px(18.);

pub(super) struct Panel {
    /// The built-in plugin that opened it: gasho-hub checks its permission `terminal`.
    plugin: &'static dyn Plugin,
    terminal: Terminal,
    /// Drawn once: it opens at the size it is drawn at.
    measured: bool,
    /// Reconnected, and the machines and plugins not known again yet.
    awaiting_snapshot: bool,
    /// What the IME is converting, drawn at the cursor.
    composing: String,
}

impl Panel {
    fn new(plugin: &'static dyn Plugin) -> Self {
        Self {
            plugin,
            terminal: Terminal::default(),
            measured: false,
            awaiting_snapshot: false,
            composing: String::new(),
        }
    }
}

/// Whether gasho-hub has the plugin, usable or not: when it cannot open a terminal, its component says why.
pub(super) fn added(plugin: &dyn Plugin, plugins: &[PluginInfo]) -> bool {
    plugins.iter().any(|p| p.id == plugin.id())
}

impl Root {
    pub(super) fn open_terminal(&mut self, plugin: &'static dyn Plugin, window: &mut Window, cx: &mut Context<Self>) {
        if self.panel_session().is_none() {
            return;
        }
        if self
            .terminal
            .as_ref()
            .is_none_or(|panel| panel.plugin.id() != plugin.id())
        {
            self.close_panel(cx);
            self.terminal = Some(Panel::new(plugin));
            self.open_panel(SidePanel::Terminal, cx);
        }
        window.focus(&self.terminal_focus, cx);
    }

    fn terminal_problem(&self, panel: &Panel) -> Option<String> {
        let Screen::Connected(live) = &self.screen else {
            return Some("Gasho サーバーにつながっていません。".into());
        };
        if !matches!(live.link, Link::Online) || panel.awaiting_snapshot {
            return Some("Gasho サーバーにつなぎ直しています…".into());
        }
        let hub_supports_terminal = live
            .machines
            .server
            .as_ref()
            .and_then(|server| server.plugin_api.as_deref())
            .and_then(|api| api.strip_prefix("1."))
            .and_then(|minor| minor.parse::<u32>().ok())
            .is_some_and(|minor| minor >= 22);
        if !hub_supports_terminal {
            return Some("この gasho-hub はターミナルに対応していません。gasho-hub を更新してください。".into());
        }
        let info = match installed_builtin(&live.machines.plugins, panel.plugin.id(), panel.plugin.api()) {
            Ok(info) => info,
            Err(error) => return Some(error.into()),
        };
        if !info
            .manifest
            .permissions
            .iter()
            .any(|permission| permission == "terminal")
        {
            return Some(format!(
                "{} には、ターミナルを開く権限がありません（gasho-plugin.json の permissions）。",
                info.manifest.name
            ));
        }
        let (machine, session) = self.panel_session()?;
        let Some(machine) = live.machines.list.iter().find(|m| m.id == machine) else {
            return Some("この working server のことが分かりません。".into());
        };
        if !machine.connected {
            return Some("working server がオフラインです。".into());
        }
        if !machine.can_terminal {
            return Some("この working server の gasho-daemon は古いため、ターミナルを開けません。gasho-daemon を更新してください。".into());
        }
        if !machine.sessions.iter().any(|s| s.session_id == session) {
            return Some("このセッションは working server にありません。".into());
        }
        None
    }

    pub(super) fn sync_terminal(&mut self, cx: &mut Context<Self>) {
        let Some(panel) = &self.terminal else { return };
        if !panel.measured || panel.terminal.status != Status::Waiting || self.terminal_problem(panel).is_some() {
            return;
        }
        let request = format!("{REQUEST_PREFIX}{}", self.request_id());
        let Some((machine, session)) = self.panel_session().map(|(m, s)| (m.to_owned(), s.to_owned())) else {
            return;
        };
        let panel = self.terminal.as_mut().unwrap();
        let message = panel
            .terminal
            .open(request.clone(), panel.plugin.id().into(), machine, session);
        if let Err(error) = self.send_terminal(&message) {
            self.terminal.as_mut().unwrap().terminal.fail(error.to_string());
        } else {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(20)).await;
                this.update(cx, |this, cx| {
                    if let Some(panel) = &mut this.terminal
                        && panel.terminal.pending(&request)
                    {
                        panel.terminal.fail("応答がありませんでした。".into());
                        this.terminal_changed(cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        self.terminal_changed(cx);
    }

    /// The terminal is drawn again, apart from the rest of the window's state.
    fn terminal_changed(&self, cx: &mut Context<Self>) {
        self.parts.terminal.update(cx, |_, cx| cx.notify());
    }

    fn send_terminal(&self, message: &ClientToHub) -> Result<(), gasho_gpui::hub::Error> {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            return live.send(message);
        }
        Err(gasho_gpui::hub::Error::Other(
            "Gasho サーバーにつながっていません。".into(),
        ))
    }

    pub(super) fn terminal_message(&mut self, message: HubToClient, cx: &mut Context<Self>) {
        if let HubToClient::TerminalOpened {
            request_id,
            machine,
            terminal,
            error,
        } = &message
        {
            if !request_id.starts_with(REQUEST_PREFIX) {
                return;
            }
            if !self.terminal.as_ref().is_some_and(|p| p.terminal.pending(request_id))
                || self.panel_session().is_none_or(|(current, _)| current != machine)
            {
                // Hub assigns the attachment ID only when it replies, so a closed panel may still have one to detach.
                if let (Some(terminal), None) = (terminal, error) {
                    self.send_terminal(&ClientToHub::TerminalClose {
                        terminal: terminal.clone(),
                    })
                    .ok();
                }
                return;
            }
        }
        if let Some(panel) = &mut self.terminal {
            for reply in panel.terminal.receive(message) {
                if self.send_terminal(&reply).is_err() {
                    break;
                }
            }
            self.terminal_changed(cx);
        }
    }

    pub(super) fn terminal_disconnected(&mut self) {
        if let Some(panel) = &mut self.terminal {
            panel.awaiting_snapshot = true;
            panel.composing.clear();
            panel.terminal.disconnected();
        }
    }

    pub(super) fn terminal_snapshot(&mut self) {
        if let Some(panel) = &mut self.terminal {
            panel.awaiting_snapshot = false;
        }
    }

    pub(super) fn detach_terminal(&mut self) {
        if let Some(panel) = self.terminal.take()
            && let Some(terminal) = panel.terminal.id()
        {
            self.send_terminal(&ClientToHub::TerminalClose {
                terminal: terminal.into(),
            })
            .ok();
        }
    }

    fn terminal_resize(&mut self, size: Size, cx: &mut Context<Self>) {
        let Some(panel) = &mut self.terminal else { return };
        panel.measured = true;
        if let Some(message) = panel.terminal.resize(size) {
            self.send_terminal(&message).ok();
            self.terminal_changed(cx);
        }
        self.sync_terminal(cx);
    }

    fn terminal_input(&mut self, data: &str, cx: &mut Context<Self>) {
        if let Some(panel) = &mut self.terminal {
            panel.terminal.scroll(-isize::MAX);
            for message in panel.terminal.type_keys(data) {
                if self.send_terminal(&message).is_err() {
                    break;
                }
            }
            self.terminal_changed(cx);
        }
    }

    pub(super) fn terminal_focused(&self, window: &Window) -> bool {
        self.terminal.is_some()
            && self.palette.is_none()
            && !self.modal_open()
            && self.detail_ref().is_none_or(|detail| !detail.viewing())
            && self.terminal_focus.is_focused(window)
    }
}

const TITLE: &str = "ターミナル";

/// The button that ends the shell, while one is open.
fn end_button(open: bool, cx: &Context<Root>) -> Option<impl IntoElement + use<>> {
    open.then(|| {
        quiet_button("terminal-end", "シェルを終了", true).on_click(cx.listener(|root, _, _, _| {
            if let Some(terminal) = root.terminal.as_ref().and_then(|p| p.terminal.id()) {
                root.send_terminal(&ClientToHub::TerminalEnd {
                    terminal: terminal.into(),
                })
                .ok();
            }
        }))
    })
}

/// The panel's title, and the button that ends the shell.
pub(super) fn heading(root: &Root, cx: &Context<Root>) -> Heading {
    let open = root
        .terminal
        .as_ref()
        .is_some_and(|panel| panel.terminal.id().is_some());
    Heading {
        title: TITLE.into(),
        subtitle: None,
        actions: end_button(open, cx).map(IntoElement::into_any_element),
    }
}

/// `alone`: it takes the conversation's place (a narrow window), whose top bar has its heading.
pub(super) fn render(root: &Root, alone: bool, cx: &Context<Root>) -> AnyElement {
    let Some(panel) = &root.terminal else {
        return div().into_any_element();
    };
    let problem = root.terminal_problem(panel);
    let status = problem.or_else(|| match &panel.terminal.status {
        Status::Waiting | Status::Opening { .. } => Some("開いています…".into()),
        Status::Failed(error) | Status::Exited(error) => Some(error.clone()),
        Status::Open(_) => None,
    });
    let retry = matches!(panel.terminal.status, Status::Failed(_) | Status::Exited(_));
    let open = panel.terminal.id().is_some();
    let previous_size = panel.measured.then(|| panel.terminal.size());
    let weak = cx.weak_entity();
    let entity = cx.entity();
    let surface = canvas(
        move |bounds, window, cx| {
            let font_id = window.text_system().resolve_font(&font(MONO));
            let cell_width = window.text_system().em_width(font_id, FONT_SIZE).unwrap_or(px(8.));
            let size = Size::new(
                (bounds.size.width / cell_width).floor() as u16,
                (bounds.size.height / ROW_HEIGHT).floor() as u16,
            );
            if previous_size != Some(size) && bounds.size.width > px(0.) && bounds.size.height > px(0.) {
                cx.defer(move |cx| {
                    weak.update(cx, |root, cx| root.terminal_resize(size, cx)).ok();
                });
            }
            cell_width
        },
        move |bounds, cell_width, window, cx| {
            let root = entity.read(cx);
            let Some(panel) = &root.terminal else { return };
            let focus = root.terminal_focus.clone();
            let focused = root.terminal_focused(window);
            let screen = panel.terminal.screen();
            let cursor = cursor_bounds(screen, bounds, cell_width);
            let spans = screen_spans(screen, bounds, cell_width);
            let show_cursor = focused && !screen.hide_cursor() && screen.scrollback() == 0 && open;
            let composing = show_cursor
                .then(|| panel.composing.clone())
                .filter(|text| !text.is_empty());
            for span in spans {
                if span.style.bg != BG {
                    window.paint_quad(fill(span.bounds, rgb(span.style.bg)));
                }
                paint_text(&span.text, span.bounds.origin, span.style, window, cx);
            }
            if focused {
                window.handle_input(&focus, ElementInputHandler::new(cursor, entity.clone()), cx);
            }
            if let Some(text) = composing {
                window.paint_quad(fill(cursor, rgb(BG)));
                paint_text(&text, cursor.origin, CellStyle::default(), window, cx);
            } else if show_cursor {
                let underline = Bounds::new(
                    point(cursor.origin.x, cursor.bottom() - px(2.)),
                    size(cell_width, px(2.)),
                );
                window.paint_quad(fill(underline, rgb(FG)));
            }
        },
    )
    .size_full();
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .h_full()
        .relative()
        .when(!alone, |b| {
            b.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .p_2()
                    .border_b_1()
                    .border_color(border())
                    .child(div().flex_1().tw_text_sm().text_color(rgb(FOREGROUND)).child(TITLE))
                    .children(end_button(open, cx))
                    .child(
                        quiet_button("terminal-close", "閉じる", true)
                            .on_click(cx.listener(|root, _, _, cx| root.close_panel(cx))),
                    ),
            )
        })
        .child(
            div()
                .id("terminal-surface")
                .track_focus(&root.terminal_focus)
                .cursor(CursorStyle::IBeam)
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .p_2()
                .bg(rgb(BG))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|root, _, window, cx| {
                        window.focus(&root.terminal_focus, cx);
                        cx.stop_propagation();
                    }),
                )
                .on_key_down(cx.listener(key_down))
                .on_scroll(cx.listener(|root, event: &gpui::ScrollEvent, _, cx| {
                    if let Some(panel) = &mut root.terminal {
                        let rows = event.delta.pixel_delta(ROW_HEIGHT).y / ROW_HEIGHT;
                        panel.terminal.scroll(rows.round() as isize);
                        cx.stop_propagation();
                        root.terminal_changed(cx);
                    }
                }))
                .child(surface),
        )
        .when_some(status, |b, status| {
            b.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .bg(rgb(BG))
                    .occlude()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .p_2()
                    .border_t_1()
                    .border_color(border())
                    .child(div().tw_text_sm().text_color(rgb(MUTED_FG)).child(status))
                    .when(retry, |b| {
                        b.child(quiet_button("terminal-retry", "開き直す", true).on_click(cx.listener(
                            |root, _, window, cx| {
                                if let Some(panel) = &mut root.terminal {
                                    panel.terminal.retry();
                                    window.focus(&root.terminal_focus, cx);
                                    root.sync_terminal(cx);
                                    root.terminal_changed(cx);
                                }
                            },
                        )))
                    }),
            )
        })
        .into_any_element()
}

fn key_down(root: &mut Root, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Root>) {
    if !root.terminal_focused(window) {
        return;
    }
    let key = &event.keystroke;
    let modifiers = key.modifiers;
    let panel = root.terminal.as_ref().unwrap();
    let screen = panel.terminal.screen();
    if key.key == "v" && modifiers.secondary(cx) && !modifiers.alt && (modifiers.platform || modifiers.shift) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = text.replace('\x1b', "").replace("\r\n", "\r").replace('\n', "\r");
            let text = if screen.bracketed_paste() {
                format!("\x1b[200~{text}\x1b[201~")
            } else {
                text
            };
            root.terminal_input(&text, cx);
        }
        cx.stop_propagation();
    } else if !modifiers.platform && panel.composing.is_empty() {
        if let Some(data) = key_sequence(key, screen.application_cursor()) {
            root.terminal_input(&data, cx);
        } else if key.key_char.is_some() {
            // GPUI's platform input handler delivers printable text and IME commits.
            return;
        }
        cx.stop_propagation();
    }
}

fn key_sequence(key: &Keystroke, application_cursor: bool) -> Option<String> {
    let m = key.modifiers;
    let name = key.key.as_str();
    let modifier = 1 + u8::from(m.shift) + 2 * u8::from(m.alt) + 4 * u8::from(m.control);
    let cursor = match name {
        "up" => Some('A'),
        "down" => Some('B'),
        "right" => Some('C'),
        "left" => Some('D'),
        "home" => Some('H'),
        "end" => Some('F'),
        _ => None,
    };
    if let Some(code) = cursor {
        return Some(if modifier > 1 {
            format!("\x1b[1;{modifier}{code}")
        } else if application_cursor {
            format!("\x1bO{code}")
        } else {
            format!("\x1b[{code}")
        });
    }
    let numbered = match name {
        "insert" => 2,
        "delete" => 3,
        "pageup" => 5,
        "pagedown" => 6,
        "f5" => 15,
        "f6" => 17,
        "f7" => 18,
        "f8" => 19,
        "f9" => 20,
        "f10" => 21,
        "f11" => 23,
        "f12" => 24,
        _ => 0,
    };
    if numbered != 0 {
        return Some(if modifier > 1 {
            format!("\x1b[{numbered};{modifier}~")
        } else {
            format!("\x1b[{numbered}~")
        });
    }
    let data = match name {
        "f1" => "\x1bOP",
        "f2" => "\x1bOQ",
        "f3" => "\x1bOR",
        "f4" => "\x1bOS",
        "enter" => "\r",
        "escape" => "\x1b",
        "backspace" if m.control => "\x08",
        "backspace" => "\x7f",
        "tab" if m.shift => "\x1b[Z",
        "tab" => "\t",
        _ if m.control => {
            let byte = match name.as_bytes() {
                [c @ b'a'..=b'z'] => c - b'a' + 1,
                b"space" | b"@" => 0,
                b"[" => 27,
                b"\\" => 28,
                b"]" => 29,
                b"^" => 30,
                b"_" => 31,
                _ => return None,
            };
            return Some(if m.alt {
                format!("\x1b{}", char::from(byte))
            } else {
                char::from(byte).to_string()
            });
        }
        _ if m.alt && key.key_char.is_none() && name.len() == 1 => return Some(format!("\x1b{name}")),
        _ => return None,
    };
    Some(if m.alt { format!("\x1b{data}") } else { data.into() })
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CellStyle {
    fg: u32,
    bg: u32,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            fg: FG,
            bg: BG,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
        }
    }
}

impl From<&vt100::Cell> for CellStyle {
    fn from(cell: &vt100::Cell) -> Self {
        let mut fg = color(cell.fgcolor(), FG);
        let mut bg = color(cell.bgcolor(), BG);
        if cell.inverse() {
            std::mem::swap(&mut fg, &mut bg);
        }
        Self {
            fg,
            bg,
            bold: cell.bold(),
            dim: cell.dim(),
            italic: cell.italic(),
            underline: cell.underline(),
        }
    }
}

fn color(color: vt100::Color, default: u32) -> u32 {
    const ANSI: [u32; 16] = [
        0x000000, 0xcd3131, 0x0dbc79, 0xe5b93c, 0x4779d1, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666, 0xf14c4c, 0x23d18b,
        0xf5e052, 0x77aaff, 0xd670d6, 0x29b8db, 0xffffff,
    ];
    let pack = |r: u32, g: u32, b: u32| (r << 16) | (g << 8) | b;
    match color {
        vt100::Color::Default => default,
        vt100::Color::Rgb(r, g, b) => pack(r.into(), g.into(), b.into()),
        vt100::Color::Idx(i @ 0..=15) => ANSI[usize::from(i)],
        vt100::Color::Idx(i @ 16..=231) => {
            let n = u32::from(i) - 16;
            let level = |n| if n == 0 { 0 } else { 55 + 40 * n };
            pack(level(n / 36), level(n / 6 % 6), level(n % 6))
        }
        vt100::Color::Idx(i) => {
            let gray = 8 + 10 * (u32::from(i) - 232);
            pack(gray, gray, gray)
        }
    }
}

fn cursor_bounds(screen: &vt100::Screen, bounds: Bounds<Pixels>, cell_width: Pixels) -> Bounds<Pixels> {
    let (row, col) = screen.cursor_position();
    Bounds::new(
        point(
            bounds.origin.x + cell_width * f32::from(col.min(screen.size().1.get() - 1)),
            bounds.origin.y + ROW_HEIGHT * f32::from(row),
        ),
        size(cell_width, ROW_HEIGHT),
    )
}

struct Span {
    bounds: Bounds<Pixels>,
    style: CellStyle,
    text: String,
}

fn screen_spans(screen: &vt100::Screen, bounds: Bounds<Pixels>, width: Pixels) -> Vec<Span> {
    let (rows, cols) = screen.size();
    let mut spans: Vec<Span> = Vec::new();
    for row in 0..rows.get() {
        let y = bounds.origin.y + ROW_HEIGHT * f32::from(row);
        let row_start = spans.len();
        for col in 0..cols.get() {
            let Some(cell) = screen.cell(row, col) else { continue };
            if cell.is_wide_continuation() {
                continue;
            }
            let style = CellStyle::from(cell);
            let text = cell.contents();
            if text.is_empty() && style == CellStyle::default() {
                continue;
            }
            let text = if text.is_empty() { " " } else { text };
            let x = bounds.origin.x + width * f32::from(col);
            if spans.len() > row_start
                && let Some(last) = spans.last_mut()
                && last.style == style
                && last.bounds.right() == x
                && text.is_ascii()
                && last.text.is_ascii()
            {
                last.bounds.size.width += width;
                last.text.push_str(text);
            } else {
                let width = if cell.is_wide() { width * 2. } else { width };
                spans.push(Span {
                    bounds: Bounds::new(point(x, y), size(width, ROW_HEIGHT)),
                    style,
                    text: text.into(),
                });
            }
        }
    }
    spans
}

fn paint_text(text: &str, origin: Point<Pixels>, style: CellStyle, window: &mut Window, cx: &mut App) {
    let mut font = font(MONO);
    if style.bold {
        font.weight = FontWeight::BOLD;
    }
    if style.italic {
        font.style = FontStyle::Italic;
    }
    let opacity = if style.dim { 0.65 } else { 1. };
    let color = gpui::Hsla::from(rgb(style.fg)).opacity(opacity);
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: style.underline.then_some(UnderlineStyle {
            thickness: px(1.),
            ..Default::default()
        }),
        strikethrough: None,
    };
    let runs = cjk_in_sans(text, vec![run]);
    window
        .text_system()
        .shape_line(text.to_owned().into(), FONT_SIZE, &runs, None)
        .paint(origin, ROW_HEIGHT, gpui::TextAlign::Left, None, window, cx)
        .ok();
}

impl EntityInputHandler for Root {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let text = &self.terminal.as_ref()?.composing;
        let units: Vec<_> = text.encode_utf16().collect();
        Some(String::from_utf16_lossy(units.get(range)?))
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let end = self.terminal.as_ref()?.composing.encode_utf16().count();
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let text = &self.terminal.as_ref()?.composing;
        (!text.is_empty()).then(|| 0..text.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(panel) = &mut self.terminal {
            panel.composing.clear();
            self.terminal_changed(cx);
        }
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.unmark_text(window, cx);
        self.terminal_input(text, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(panel) = &mut self.terminal {
            panel.composing = text.into();
            self.terminal_changed(cx);
        }
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        None
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gasho_gpui::terminal::Status;
    use gpui::{App, AppContext, Entity, Subscription};
    use serde_json::json;

    use super::super::builtin_plugins::TERMINAL_TEST;
    use super::super::tests::{hub_event, root_for_test};
    use super::Panel;

    fn notified<T: 'static>(entity: &Entity<T>, cx: &mut App) -> (Rc<Cell<u32>>, Subscription) {
        let count = Rc::new(Cell::new(0));
        let counting = cx.observe(entity, {
            let count = count.clone();
            move |_, _| count.set(count.get() + 1)
        });
        (count, counting)
    }

    #[test]
    fn the_terminal_s_output_draws_the_terminal_and_not_the_conversation() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, _| {
                let mut panel = Panel::new(TERMINAL_TEST);
                panel.terminal.status = Status::Open("t1".into());
                root.terminal = Some(panel);
            });
            let (terminal, _counting) = notified(&root.read(cx).parts.terminal.clone(), cx);
            let (conversation, _counting) = notified(&root.read(cx).parts.conversation.clone(), cx);
            let (window_state, _counting) = notified(&root, cx);

            let output = hub_event(json!({"type": "terminal.output", "terminal": "t1", "data": "$ ls"}));
            root.update(cx, |root, cx| root.ws_event(output, cx));
            let screen = root.read(cx).terminal.as_ref().unwrap().terminal.screen().contents();
            assert_eq!(screen.trim_end(), "$ ls");
            assert_eq!(terminal.get(), 1);
            assert_eq!(conversation.get(), 0);
            assert_eq!(window_state.get(), 0, "the window's state is not looked over");
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }
}
