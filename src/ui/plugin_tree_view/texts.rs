// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a plugin's view that are read: its texts, Markdown and code as an agent's reply draws them, images,
//! times that go on by themselves, and progress.

use std::rc::Rc;

use gasho_gpui::hub::Media;
use gasho_gpui::i18n;
use gasho_gpui::markdown::Block;
use gasho_gpui::plugin_host::asset_of;
use gasho_gpui::plugin_tree::{
    self, Align, Icon, Part, TextStyle, Tone, folded, folded_start, time_changes, time_text,
};
use gpui::{AnyElement, App, FontWeight, ObjectFit, Rgba, SharedString, canvas, div, img, prelude::*, px, relative};

use super::super::MediaEntry;
use super::super::anim::{self, HoverColorsExt};
use super::super::conversation_pick::{Kind, TextPicks};
use super::super::detail::chat_px;
use super::super::fonts::mono_text;
use super::super::icons::icon;
use super::super::markdown_view::{self, CheckTask, CopyCode, Look, Md, OfPlugin, Picture, Pictures, ReadPicture};
use super::super::theme::*;
use super::super::tooltip;
use super::kept::link_of;
use super::{Act, Drawing, NodeId, framed, hugged, icon_color, markdown_key, plugin_icon, tone_color};

/// The image a `data:` URL holds: a PNG, a JPEG, a GIF or a WebP.
pub(in crate::ui) fn data_image(src: &str) -> Option<Media> {
    let rest = src.get(5..).filter(|_| src[..5].eq_ignore_ascii_case("data:"))?;
    let (head, data) = rest.split_once(',')?;
    let mut said = head.split(';');
    let mime = said.next()?.trim().to_ascii_lowercase();
    if !["image/png", "image/jpeg", "image/gif", "image/webp"].contains(&mime.as_str()) {
        return None;
    }
    let base64 = said.any(|said| said.trim().eq_ignore_ascii_case("base64"));
    let bytes = if base64 {
        gasho_gpui::file_text::decode_base64(data)?
    } else {
        percent_decoded(data)
    };
    Some(Media { mime, bytes })
}

fn percent_decoded(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        out.push(hex.unwrap_or(bytes[at]));
        at += if hex.is_some() { 3 } else { 1 };
    }
    out
}

/// `text` on one line, with 「…」 where there are more: gpui, which cuts text short by its width, leaves its other lines
/// under a clamp of one.
fn first_line(text: &str) -> String {
    match text.split_once('\n') {
        Some((first, rest)) if !rest.trim().is_empty() => format!("{}…", first.trim_end()),
        _ => text.trim_end().to_owned(),
    }
}

/// Whether a view, of parts of `revision`, shows the image at `src`: one on the web, one it holds itself, or, of
/// revision 2, one of the plugin's own.
fn shown(src: &str, revision: u32) -> bool {
    let starts = |with: &str| {
        src.get(..with.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(with))
    };
    starts("https://") || starts("data:image/") || revision >= 2 && asset_of(src).is_some()
}

/// The color `named` ("#d73a4a"), and that of the text that reads better on it, by WCAG's contrast.
pub(super) fn on_color(named: &str) -> Option<(Rgba, Rgba)> {
    let hex = named.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let number = u32::from_str_radix(hex, 16).ok()?;
    let part = |shift: u32| {
        let c = f64::from(number >> shift & 0xff) / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let light = 0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0);
    let white = 1.05 / (light + 0.05) >= (light + 0.05) / 0.05;
    Some((rgb(number), rgb(if white { 0xffffff } else { 0x000000 })))
}

/// The icon of a callout of `tone` that names none.
fn callout_icon(tone: Tone) -> &'static str {
    match tone {
        Tone::Neutral | Tone::Accent => "info",
        Tone::Success => "circle-check",
        Tone::Warning => "triangle-alert",
        Tone::Danger => "circle-alert",
        Tone::Merged => "git-merge",
    }
}

/// What is said of the lines of the code of a node: those set off, and what is copied of it where it shows only some.
#[derive(Default)]
struct CodeShown<'a> {
    tones: &'a [(usize, Rgba, Rgba)],
    whole: Option<&'a str>,
}

impl Drawing {
    /// What the image at `src` shows as a picture: none where it is not one, or could not be read.
    fn picture(&self, src: &str) -> Option<Picture> {
        if !shown(src, self.tree.revision) {
            return None;
        }
        let (image, unread) = match self.kept.images.borrow().get(src) {
            None => (None, true),
            Some(MediaEntry::Loading(_)) => (None, false),
            Some(MediaEntry::Loaded(image)) => (Some(image.clone()), false),
            Some(MediaEntry::Failed | MediaEntry::Unsupported) => return None,
        };
        Some(Picture {
            image,
            folder: false,
            unread,
        })
    }

    /// Has the image at `src` read, if it was not yet, once this is drawn.
    fn asks_for(&self, src: &str, picture: &Picture) -> Option<impl IntoElement + use<>> {
        picture.unread.then(|| {
            let (act, src) = (self.act.clone(), src.to_owned());
            canvas(
                move |_, _, cx| cx.defer(move |cx| act(Act::ReadImage(src), cx)),
                |_, (), _, _| {},
            )
            .absolute()
            .size_0()
        })
    }

    /// The image at `src` as a round picture of this size before a word: none where it cannot be shown.
    pub(super) fn small_picture(&self, src: Option<&str>, size: f32) -> Option<AnyElement> {
        let src = src?;
        let picture = self.picture(src)?;
        let asks = self.asks_for(src, &picture);
        Some(
            div()
                .flex_none()
                .size(px(size))
                .children(
                    (picture.image).map(|image| img(image).size(px(size)).rounded_full().object_fit(ObjectFit::Cover)),
                )
                .children(asks)
                .into_any_element(),
        )
    }

    /// The picks of the texts of the node `id`, in what scrolls around it.
    fn picks(&self, id: NodeId) -> TextPicks {
        let mut scrolls = self.kept.scrolls_around(&self.tree, id);
        // The view's own is what the picks are over ([`TextPicks::over`]).
        scrolls.pop();
        (scrolls.iter().rev()).fold(self.kept.picks.clone(), |picks, scroll| picks.within(scroll))
    }

    /// `blocks`, one of the texts of the node `id`, as an agent's reply draws them: `key` is its own, and starts with the
    /// node's.
    pub(super) fn blocks_of(&self, id: NodeId, key: &str, blocks: &[Block], cx: &App) -> AnyElement {
        self.blocks(id, key, blocks, &CodeShown::default(), cx)
    }

    /// [`Self::blocks_of`], with the code as `code` says.
    fn blocks(&self, id: NodeId, key: &str, blocks: &[Block], code: &CodeShown, cx: &App) -> AnyElement {
        let picks = self.picks(id);
        let find = |src: &str| self.picture(src);
        let act = self.act.clone();
        let read: ReadPicture = Rc::new(move |src: &str, cx: &mut App| act(Act::ReadImage(src.to_owned()), cx));
        let (act, whole) = (self.act.clone(), code.whole.map(str::to_owned));
        let copy_code: CopyCode = Rc::new(move |key: &str, code: &str, cx: &mut App| {
            let code = whole.as_deref().unwrap_or(code);
            act(Act::CopyCode(key.to_owned(), code.to_owned()), cx);
        });
        let copied = self.kept.copied.borrow();
        let act = self.act.clone();
        let follow = move |href: &str, cx: &mut App| {
            let link = link_of(href);
            if let Some(link) = link {
                act(Act::Follow(id, link), cx);
            }
            link.is_some()
        };
        let checks = matches!(self.tree.nodes[id].part, Part::Markdown { on_task: Some(_), .. }) && !self.waits(id);
        let task = checks.then(|| {
            let act = self.act.clone();
            Rc::new(move |mark: usize, checked: bool, cx: &mut App| act(Act::CheckTask(id, mark, checked), cx))
                as CheckTask
        });
        let md = Md {
            scale: self.scale,
            look: Look::Text,
            stops: &self.kept.stops,
            copied: copied.as_deref(),
            copy_code,
            code: &|_, text| mono_text(text),
            fence: None,
            paragraph: None,
            peeks: None,
            pictures: Some(Pictures {
                read: &read,
                window_height: self.window_height,
            }),
            layer: Some(&self.kept.moving),
            picks: &picks,
            on_viewer: None,
            of_book: false,
            plugin: Some(OfPlugin {
                follow: Rc::new(follow),
                task,
                tones: code.tones,
            }),
            cx,
        };
        div()
            .min_w_0()
            .w_full()
            .text_color(FOREGROUND())
            .child(markdown_view::body(
                &markdown_key(key),
                &markdown_view::shown(blocks, None, Some(&find)),
                &md,
            ))
            .into_any_element()
    }

    pub(super) fn text_part(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let key = self.tree.state_key(id);
        match part {
            Part::Text {
                text,
                style,
                tone,
                max_lines,
                selectable,
            } => {
                let muted = matches!(style, TextStyle::Muted | TextStyle::Small) && *tone == Tone::Neutral;
                let shown = div()
                    .min_w_0()
                    .text_color(if muted { MUTED_FG() } else { tone_color(*tone) });
                let shown = match style {
                    TextStyle::Normal | TextStyle::Muted => shown.tw_text_sm_by(self.scale),
                    TextStyle::Strong => shown.tw_text_sm_by(self.scale).font_weight(FontWeight::SEMIBOLD),
                    TextStyle::Small => shown.tw_text_xs_by(self.scale),
                    TextStyle::Heading => shown
                        .text_size(chat_px(16., self.scale))
                        .font_weight(FontWeight::SEMIBOLD),
                    TextStyle::Mono => shown.tw_text_xs_by(self.scale).font_family(MONO),
                };
                let shown = shown.when_some(*max_lines, |b, n| b.line_clamp(n as usize).text_ellipsis());
                let text = match max_lines {
                    Some(1) => first_line(text),
                    _ => text.clone(),
                };
                if *selectable {
                    let piece = (self.picks(id)).text_in(Kind::Block, markdown_key(key), text);
                    shown.cursor_text().child(piece).into_any_element()
                } else {
                    shown.child(text).into_any_element()
                }
            }
            Part::Markdown {
                text,
                images,
                links,
                on_task,
            } => {
                let of = (key.to_owned(), String::new());
                let blocks = if on_task.is_some() {
                    (self.kept).blocks_of(of, &self.state.text(&self.tree, id), &self.act, cx)
                } else {
                    self.kept.blocks_of(of, text, &self.act, cx)
                };
                let blocks = if images.is_empty() && links.is_empty() {
                    blocks
                } else {
                    (self.kept).in_place(key, &blocks, &(images.clone(), links.clone()))
                };
                self.blocks_of(id, key, &blocks, cx)
            }
            Part::Code { .. } => self.code(id, part, cx),
            Part::Image { .. } => self.image(id, part, cx),
            Part::Badge { .. } => self.badge(id, part, cx),
            Part::Icon(icon) => (self.tone_icon(id, icon, 16.)).unwrap_or_else(|| div().into_any_element()),
            Part::Time { at, format } => {
                // The view waits for the first of its times drawn to change.
                if let Some(changes) = time_changes(*at, *format, self.now, self.offset) {
                    let next = self.kept.next.get().map_or(changes, |next| next.min(changes));
                    self.kept.next.set(Some(next));
                }
                let whole = time_text(*at, plugin_tree::TimeFormat::DateTime, self.now, self.offset);
                div()
                    .id(self.id("time", id))
                    .flex_none()
                    .tw_text_xs_by(self.scale)
                    .text_color(MUTED_FG())
                    .child(time_text(*at, *format, self.now, self.offset))
                    .tooltip(tooltip::text(whole))
                    .into_any_element()
            }
            Part::Progress {
                label,
                value: None,
                tone,
            } => {
                let color = icon_color(*tone);
                let spin = anim::spinner(self.id("spin", id), "loader-circle", 14., color);
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(4.))
                    .tw_text_sm_by(self.scale)
                    .text_color(color)
                    .child(div().flex_none().child(self.moves(id, spin)))
                    .children(label.clone())
                    .into_any_element()
            }
            Part::Progress {
                label,
                value: Some(value),
                tone,
            } => div()
                .min_w_0()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(
                    (label.clone()).map(|label| div().tw_text_xs_by(self.scale).text_color(MUTED_FG()).child(label)),
                )
                .child(
                    div().h(px(6.)).w_full().rounded_full().bg(SURFACE_RAISED()).child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(match tone {
                                Tone::Neutral => PRIMARY(),
                                tone => tone_color(*tone),
                            })
                            .w(relative(value.clamp(0., 1.))),
                    ),
                )
                .into_any_element(),
            Part::Empty {
                title,
                body,
                icon,
                actions,
            } => div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .px(px(12.))
                .py(px(24.))
                .text_center()
                .children(
                    (icon.as_ref())
                        .and_then(|icon| self.tone_icon(id, icon, 24.))
                        .map(|icon| div().mb(px(4.)).child(icon)),
                )
                .child(
                    div()
                        .tw_text_sm_by(self.scale)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .child(title.clone()),
                )
                .children((body.clone()).map(|body| div().tw_text_xs_by(self.scale).text_color(MUTED_FG()).child(body)))
                .when(!actions.is_empty(), |b| {
                    b.child(
                        div()
                            .mt(px(8.))
                            .flex()
                            .flex_wrap()
                            .justify_center()
                            .gap(px(if self.tree.revision >= 2 { 6. } else { 8. }))
                            .children(self.children(actions, cx)),
                    )
                })
                .into_any_element(),
            Part::Callout { .. } => self.callout(id, part, cx),
            _ => div().into_any_element(),
        }
    }

    fn callout(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Callout {
            tone,
            icon,
            title,
            body,
            children,
            actions,
        } = part
        else {
            return div().into_any_element();
        };
        let mark = match icon {
            Some(icon) => self.tone_icon(id, icon, 16.),
            None => {
                let icon = Icon {
                    name: callout_icon(*tone).into(),
                    tone: *tone,
                    label: None,
                };
                self.tone_icon(id, &icon, 16.)
            }
        };
        let words = div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .children((title.clone()).map(|title| {
                div()
                    .tw_text_sm_by(self.scale)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tone_color(*tone))
                    .child(title)
            }))
            .children((body.clone()).map(|body| {
                div()
                    .tw_text_sm_by(self.scale)
                    .text_color(FOREGROUND())
                    .child(SharedString::from(body))
            }))
            .when(!children.is_empty(), |b| {
                b.child(self.column(id, children, 4., Align::Stretch, cx))
            })
            .when(!actions.is_empty(), |b| {
                b.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .mt(px(4.))
                        .children(self.children(actions, cx)),
                )
            });
        framed()
            .min_w_0()
            .w_full()
            .flex()
            .gap(px(8.))
            .px(px(12.))
            .rounded(px(RADIUS_XL))
            .map(|b| match tone {
                Tone::Neutral => b.bg(alpha(SURFACE_RAISED(), 0x80)),
                _ => b.border_color(edge(tone_color(*tone))).bg(soft(tone_color(*tone))),
            })
            .children(mark.map(|mark| div().flex_none().mt(px(2.)).child(mark)))
            .child(words.flex_1())
            .into_any_element()
    }

    fn code(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Code {
            text,
            language,
            max_lines,
            from_end,
            tones,
        } = part
        else {
            return div().into_any_element();
        };
        let fold = if self.state.is_open(&self.tree, id) {
            None
        } else if *from_end {
            folded_start(text, *max_lines)
        } else {
            folded(text, *max_lines)
        };
        let (code, more) = fold.map_or((text.as_str(), None), |(code, more)| (code, Some(more)));
        // The place in the whole text of its first line.
        let first = more.filter(|_| *from_end).unwrap_or(0);
        let lines = code.split('\n').count();
        let tones: Vec<_> = (tones.iter())
            .filter(|(_, tone)| *tone != Tone::Neutral)
            .filter_map(|&(line, tone)| {
                let line = usize::try_from(line).ok()?.checked_sub(first)?;
                let color = tone_color(tone);
                (line < lines).then(|| (line, color, soft(color)))
            })
            .collect();
        let block = Block::CodeBlock {
            lang: language.clone().unwrap_or_default(),
            code: code.to_owned(),
            open: None,
        };
        let shown = CodeShown {
            tones: &tones,
            whole: more.map(|_| text.as_str()),
        };
        let drawn = self.blocks(id, self.tree.state_key(id), &[block], &shown, cx);
        let Some(more) = more else { return drawn };
        let says = if *from_end {
            "plugins-view-lines-before"
        } else {
            "plugins-view-lines-after"
        };
        let rest = div()
            .id(self.id("more", id))
            .flex_none()
            .px(px(6.))
            .py(px(2.))
            .rounded(px(RADIUS_SM))
            .cursor_pointer()
            .tw_text_xs_by(self.scale)
            .text_color(MUTED_FG())
            .hover_now(|s| s.text_color(FOREGROUND()))
            .child(i18n::text_with(says, [("count", i18n::plain(more))]));
        let rest = self.changes(rest, ("more", id), move || Act::Toggle(id), cx);
        let (over, under) = if *from_end {
            (Some(rest), None)
        } else {
            (None, Some(rest))
        };
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.))
            .children(over)
            .child(drawn)
            .children(under)
            .into_any_element()
    }

    fn image(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Image {
            src,
            alt,
            max_width,
            round,
            press,
        } = part
        else {
            return div().into_any_element();
        };
        let picture = self.picture(src);
        // No wider than the image, for what is beside it in a row.
        let widest = (picture.as_ref()).and_then(|picture| {
            let image = picture.image.as_ref()?;
            Some(if *round {
                image.size(0).width.0 as f32
            } else {
                markdown_view::widest(image, self.window_height)
            })
        });
        let widest = widest.into_iter().chain(max_width.map(|w| w as f32)).reduce(f32::min);
        let there = picture.is_some();
        let drawn = match picture {
            Some(picture) if *round => {
                let asks = self.asks_for(src, &picture);
                let name = self.id("image", id);
                div()
                    .relative()
                    .w_full()
                    .children((picture.image).map(|image| {
                        div()
                            .debug_selector(move || format!("{name}-round"))
                            .w_full()
                            .aspect_ratio(1.)
                            .child(img(image).size_full().rounded_full().object_fit(ObjectFit::Cover))
                    }))
                    .children(asks)
                    .into_any_element()
            }
            Some(picture) => {
                let act = self.act.clone();
                let read: ReadPicture = Rc::new(move |src: &str, cx: &mut App| act(Act::ReadImage(src.to_owned()), cx));
                let pictures = Pictures {
                    read: &read,
                    window_height: self.window_height,
                };
                markdown_view::draw_picture(
                    self.id("image", id).to_string(),
                    src,
                    picture,
                    pictures,
                    Some(&self.kept.moving),
                )
            }
            None => div()
                .tw_text_xs_by(self.scale)
                .text_color(MUTED_FG())
                .child(alt.clone())
                .into_any_element(),
        };
        let room = div()
            .min_w_0()
            .when(there, |b| b.w_full().when_some(widest, |b, w| b.max_w(px(w))))
            .child(drawn);
        match press {
            Some(press) => {
                let pressed = (room.id(self.id("picture", id))).cursor_pointer().map(|b| {
                    if *round {
                        b.rounded_full()
                    } else {
                        b.rounded(px(RADIUS_LG))
                    }
                });
                self.pressing(pressed, ("image", id), press, cx)
            }
            None => room.into_any_element(),
        }
    }

    fn badge(self: &Rc<Self>, id: NodeId, part: &Part, cx: &App) -> AnyElement {
        let Part::Badge {
            label,
            tone,
            icon: named,
            image,
            color,
            tooltip,
            press,
            on_remove,
        } = part
        else {
            return div().into_any_element();
        };
        let own = color.as_deref().and_then(on_color);
        let (ground, ink) = own.unwrap_or_else(|| match tone {
            Tone::Neutral => (SURFACE_RAISED(), MUTED_FG()),
            tone => (soft(tone_color(*tone)), tone_color(*tone)),
        });
        let words = div()
            .id(self.id("words", id))
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(4.))
            .children((named.as_deref()).and_then(|name| plugin_icon(self.icon_name(name), 12., ink)))
            .children(self.small_picture(image.as_deref(), 12.))
            .child(div().min_w_0().child(label.clone()))
            .when_some(tooltip.clone(), |b, says| b.tooltip(tooltip::text(says)));
        let words = match press {
            Some(press) => {
                let words = (words.rounded(px(4.)).cursor_pointer()).hover_now(|b| b.underline());
                self.pressing(words, ("badge", id), press, cx)
            }
            None => words.into_any_element(),
        };
        let remove = on_remove.as_ref().map(|_| {
            let ready = !self.waits(id);
            let remove = div()
                .id(self.id("remove", id))
                .flex_none()
                .mr(px(-4.))
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .opacity(if ready { 0.7 } else { 0.4 })
                .when(ready, |b| b.cursor_pointer())
                .tooltip(tooltip::text(i18n::text_with(
                    "plugins-view-remove",
                    [("name", label.as_str().into())],
                )))
                .hover_now(move |b| if ready { b.opacity(1.) } else { b })
                .child(icon("x", 12., ink));
            self.sends(remove, ("remove", id), move || Act::Remove(id), cx)
        });
        let new = self.tree.revision >= 2;
        let badge = div()
            .debug_selector({
                let name = self.id("badge", id);
                move || name.to_string()
            })
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(6.))
            .py(px(2.))
            .rounded(px(4.))
            .bg(ground)
            .text_size(chat_px(11., self.scale))
            .line_height(relative(1.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .when_else(new, |b| b.max_w_full(), |b| b.flex_none().whitespace_nowrap())
            .child(words)
            .children(remove);
        // As wide as its words, also in a column.
        if new {
            hugged(badge).into_any_element()
        } else {
            badge.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4rtofl/Gasho.GPUI#851 (4): the text of a badge of a color of its own is that of the more contrast.
    #[test]
    fn the_text_on_a_color_is_the_one_that_reads_better() {
        let (white, black) = (rgb(0xffffff), rgb(0x000000));
        for (color, ground, ink) in [
            ("#d73a4a", 0xd73a4a, black),
            ("#0E8A16", 0x0e8a16, black),
            ("#fbca04", 0xfbca04, black),
            ("#5319e7", 0x5319e7, white),
            ("#000000", 0, white),
        ] {
            assert_eq!(on_color(color), Some((rgb(ground), ink)), "{color}");
        }
        for none in ["d73a4a", "#d73a4", "#d73a4a0", "#+73a4a", "#赤色"] {
            assert_eq!(on_color(none), None, "{none}");
        }
    }

    #[test]
    fn a_data_url_holds_an_image_of_a_kind_any_screen_draws() {
        let read = |src: &str| data_image(src).map(|media| (media.mime, media.bytes));
        assert_eq!(
            read("data:image/png;base64,AQID"),
            Some(("image/png".into(), vec![1, 2, 3]))
        );
        assert_eq!(
            read("data:image/gif,GIF%38x"),
            Some(("image/gif".into(), b"GIF8x".to_vec()))
        );
        for other in [
            "data:image/svg+xml,<svg/>",
            "data:text/html,x",
            "https://a.example/a.png",
            "デ",
        ] {
            assert_eq!(read(other), None, "{other}");
        }
    }
}
