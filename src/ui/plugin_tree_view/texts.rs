// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a plugin's view that are read: its texts, Markdown and code as an agent's reply draws them, images,
//! times that go on by themselves, and progress.

use std::rc::Rc;

use gasho_gpui::hub::Media;
use gasho_gpui::markdown::Block;
use gasho_gpui::plugin_host::asset_of;
use gasho_gpui::plugin_tree::{self, Part, TextStyle, Tone, folded, time_changes, time_text};
use gpui::{AnyElement, App, FontWeight, SharedString, div, prelude::*, px, relative};

use super::super::MediaEntry;
use super::super::anim::{self, HoverColorsExt};
use super::super::conversation_pick::{Kind, TextPicks};
use super::super::detail::place;
use super::super::markdown_view::{self, CopyCode, Look, Md, Picture, Pictures, ReadPicture};
use super::super::theme::*;
use super::super::tooltip;
use super::{Act, Drawing, NodeId, framed, icon_color, markdown_key, plugin_icon, tone_color};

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

/// Whether a view shows the image at `src`: one on the web, one it holds itself, or one the host of plugins gave.
fn shown(src: &str) -> bool {
    let starts = |with: &str| {
        src.get(..with.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(with))
    };
    starts("https://") || starts("data:image/") || asset_of(src).is_some()
}

impl Drawing {
    /// What the image at `src` shows as a picture: none where it is not one, or could not be read.
    fn picture(&self, src: &str) -> Option<Picture> {
        if !shown(src) {
            return None;
        }
        let (image, unread) = match self.kept.images.borrow().get(src) {
            None => (None, true),
            Some(MediaEntry::Loading(_)) => (None, false),
            Some(MediaEntry::Loaded(image)) => (Some(image.clone()), false),
            Some(MediaEntry::Failed | MediaEntry::Unsupported(_)) => return None,
        };
        Some(Picture {
            image,
            folder: false,
            unread,
        })
    }

    /// The picks of the texts of the node `id`, in what scrolls around it.
    fn picks(&self, id: NodeId) -> TextPicks {
        let mut scrolls = self.kept.scrolls_around(&self.tree, id);
        // The view's own is what the picks are over ([`TextPicks::over`]).
        scrolls.pop();
        (scrolls.iter().rev()).fold(self.kept.picks.clone(), |picks, scroll| picks.within(scroll))
    }

    /// `blocks`, those of the node `id`, as an agent's reply draws them. A code block of theirs copies `whole` where it
    /// shows only the start of that.
    fn blocks(&self, id: NodeId, blocks: &[Block], whole: Option<&str>, cx: &App) -> AnyElement {
        self.blocks_of(id, self.tree.state_key(id), blocks, whole, cx)
    }

    /// [`Self::blocks`] of one of the texts of the node `id`: `key` is its own, and starts with the node's.
    pub(super) fn blocks_of(
        &self,
        id: NodeId,
        key: &str,
        blocks: &[Block],
        whole: Option<&str>,
        cx: &App,
    ) -> AnyElement {
        let picks = self.picks(id);
        let find = |src: &str| self.picture(src);
        let act = self.act.clone();
        let read: ReadPicture = Rc::new(move |src: &str, cx: &mut App| act(Act::ReadImage(src.to_owned()), cx));
        let (act, whole) = (self.act.clone(), whole.map(str::to_owned));
        let copy_code: CopyCode = Rc::new(move |key: &str, code: &str, cx: &mut App| {
            let code = whole.as_deref().unwrap_or(code);
            act(Act::CopyCode(key.to_owned(), code.to_owned()), cx);
        });
        let copied = self.kept.copied.borrow();
        let md = Md {
            scale: 1.,
            look: Look::Text,
            stops: &self.kept.stops,
            copied: copied.as_deref(),
            copy_code,
            reply: None,
            pictures: Some(Pictures {
                find: &find,
                read: &read,
                window_height: self.window_height,
            }),
            layer: Some(&self.kept.moving),
            picks: &picks,
            cx,
        };
        div()
            .min_w_0()
            .w_full()
            .text_color(FOREGROUND())
            .child(markdown_view::body(&markdown_key(key), blocks, &md))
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
                    TextStyle::Normal | TextStyle::Muted => shown.tw_text_sm(),
                    TextStyle::Strong => shown.tw_text_sm().font_weight(FontWeight::SEMIBOLD),
                    TextStyle::Small => shown.tw_text_xs(),
                    TextStyle::Heading => shown.text_size(px(16.)).font_weight(FontWeight::SEMIBOLD),
                    TextStyle::Mono => shown.tw_text_xs().font_family(MONO),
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
            Part::Markdown { text, .. } => {
                let blocks = self
                    .kept
                    .blocks_of((key.to_owned(), String::new()), text, &self.act, cx);
                self.blocks(id, &blocks, None, cx)
            }
            Part::Code {
                text,
                language,
                max_lines,
                ..
            } => {
                let fold = folded(text, *max_lines).filter(|_| !self.state.is_open(&self.tree, id));
                let (code, more) = fold.map_or((text.as_str(), None), |(code, more)| (code, Some(more)));
                let block = Block::CodeBlock {
                    lang: language.clone().unwrap_or_default(),
                    code: code.to_owned(),
                    open: None,
                };
                let drawn = self.blocks(id, &[block], more.map(|_| text.as_str()), cx);
                let Some(more) = more else { return drawn };
                let rest = div()
                    .id(self.id("more", id))
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(RADIUS_SM))
                    .cursor_pointer()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .hover_now(|s| s.text_color(FOREGROUND()))
                    .child(format!("残り {more} 行を表示"));
                div()
                    .min_w_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(4.))
                    .child(drawn)
                    .child(self.changes(rest, ("more", id), move || Act::Toggle(id), cx))
                    .into_any_element()
            }
            Part::Image {
                src, alt, max_width, ..
            } => match self.picture(src) {
                Some(picture) => {
                    let find = |src: &str| self.picture(src);
                    let act = self.act.clone();
                    let read: ReadPicture =
                        Rc::new(move |src: &str, cx: &mut App| act(Act::ReadImage(src.to_owned()), cx));
                    let pictures = Pictures {
                        find: &find,
                        read: &read,
                        window_height: self.window_height,
                    };
                    // No wider than the image, for what is beside it in a row.
                    let widest = (picture.image.as_ref()).map(|image| markdown_view::widest(image, self.window_height));
                    let widest = widest.into_iter().chain(max_width.map(|w| w as f32)).reduce(f32::min);
                    div()
                        .min_w_0()
                        .w_full()
                        .when_some(widest, |b, w| b.max_w(px(w)))
                        .child(markdown_view::draw_picture(
                            self.id("image", id).to_string(),
                            src,
                            picture,
                            pictures,
                            Some(&self.kept.moving),
                        ))
                        .into_any_element()
                }
                None => div()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(alt.clone())
                    .into_any_element(),
            },
            Part::Badge { label, tone, icon, .. } => {
                let color = match tone {
                    Tone::Neutral => MUTED_FG(),
                    tone => tone_color(*tone),
                };
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.))
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(4.))
                    .bg(match tone {
                        Tone::Neutral => SURFACE_RAISED(),
                        _ => soft(color),
                    })
                    .text_size(px(11.))
                    .line_height(relative(1.))
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .text_color(color)
                    .children(icon.as_deref().and_then(|i| plugin_icon(i, 12., color)))
                    .child(label.clone())
                    .into_any_element()
            }
            Part::Icon(icon) => {
                let color = icon_color(icon.tone);
                match plugin_icon(&icon.name, 16., color) {
                    Some(drawn) => div()
                        .id(self.id("icon", id))
                        .flex()
                        .flex_none()
                        .child(drawn)
                        .when_some(icon.label.clone(), |b, label| b.tooltip(tooltip::text(label)))
                        .into_any_element(),
                    None => div().into_any_element(),
                }
            }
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
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(time_text(*at, *format, self.now, self.offset))
                    .tooltip(tooltip::text(whole))
                    .into_any_element()
            }
            Part::Progress { label, value: None, .. } => {
                let spin = anim::spinner(self.id("spin", id), "loader-circle", 14., MUTED_FG());
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(8.))
                    .py(px(4.))
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(div().flex_none().child(place(spin, Some(&self.kept.moving))))
                    .children(label.clone())
                    .into_any_element()
            }
            Part::Progress {
                label,
                value: Some(value),
                ..
            } => div()
                .min_w_0()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children((label.clone()).map(|label| div().tw_text_xs().text_color(MUTED_FG()).child(label)))
                .child(
                    div().h(px(6.)).w_full().rounded_full().bg(SURFACE_RAISED()).child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(PRIMARY())
                            .w(relative(value.clamp(0., 1.))),
                    ),
                )
                .into_any_element(),
            Part::Empty {
                title, body, actions, ..
            } => div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .px(px(12.))
                .py(px(24.))
                .text_center()
                .child(
                    div()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(FOREGROUND())
                        .child(title.clone()),
                )
                .children((body.clone()).map(|body| div().tw_text_xs().text_color(MUTED_FG()).child(body)))
                .when(!actions.is_empty(), |b| {
                    b.child(
                        div()
                            .mt(px(8.))
                            .flex()
                            .flex_wrap()
                            .justify_center()
                            .gap(px(8.))
                            .children(self.children(actions, cx)),
                    )
                })
                .into_any_element(),
            Part::Callout {
                tone,
                title,
                body,
                actions,
                ..
            } => framed()
                .min_w_0()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.))
                .px(px(12.))
                .rounded(px(RADIUS_XL))
                .map(|b| match tone {
                    Tone::Neutral => b.bg(alpha(SURFACE_RAISED(), 0x80)),
                    _ => b.border_color(edge(tone_color(*tone))).bg(soft(tone_color(*tone))),
                })
                .children((title.clone()).map(|title| {
                    div()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tone_color(*tone))
                        .child(title)
                }))
                .children((body.clone()).map(|body| {
                    div()
                        .tw_text_sm()
                        .text_color(FOREGROUND())
                        .child(SharedString::from(body))
                }))
                .when(!actions.is_empty(), |b| {
                    b.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(6.))
                            .mt(px(4.))
                            .children(self.children(actions, cx)),
                    )
                })
                .into_any_element(),
            _ => div().into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
