// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-gpui-ui-kit's Markdown (`markdown_view`) is given of the app: the blocks gasho-gpui-core read, with where
//! their links go, the numbers of issues and pull requests that are links, and what their images show; and what an
//! agent's reply has besides.

use gasho_gpui::github_refs::{self, Paragraph, Reading};
use gasho_gpui::markdown::{self, Alignment};
use gasho_gpui::media_controller::{Media, Outcome};
use gasho_gpui::reply_image::{ReplyImage, reply_image};
use gasho_gpui::reply_visual;
use gasho_gpui::state::GitHubRefKey;
use gasho_gpui_ui_kit::markdown_view::{Block, Fence, FigureTable, Inline, LinkTo, List, ListItem, Md, Picture, Table};
use gasho_gpui_ui_kit::rich_text::PeekKey;
use gpui::{AnyElement, Context, SharedString, TextAlign};

use super::super::detail::VisualTurn;
use super::super::{Detail, Root, reply_visuals};

/// What the image at an address shows as a picture: none where it is its link.
pub(in crate::ui) type FindPicture<'a> = &'a dyn Fn(&str) -> Option<Picture>;

/// `blocks` as they are drawn: their numbers of issues and pull requests read as `refs` says, their images the pictures
/// `find` finds. In a table, neither is.
pub(in crate::ui) fn shown<'a>(
    blocks: &'a [markdown::Block],
    refs: Option<&Reading>,
    find: Option<FindPicture>,
) -> Vec<Block<'a>> {
    shown_with_overrides(blocks, refs, None, find)
}

/// As [`shown`], applying optional per-number context `overrides` to bare `#number` references.
pub(in crate::ui) fn shown_with_overrides<'a>(
    blocks: &'a [markdown::Block],
    refs: Option<&Reading>,
    overrides: Option<&github_refs::Overrides>,
    find: Option<FindPicture>,
) -> Vec<Block<'a>> {
    let line = |spans: &'a [markdown::Inline]| shown_line_with_overrides(spans, refs, overrides, find);
    let cells = |row: &'a [Vec<markdown::Inline>]| {
        row.iter()
            .map(|cell| shown_line_with_overrides(cell, None, None, None))
            .collect()
    };
    blocks
        .iter()
        .map(|block| match block {
            markdown::Block::Heading { level, spans } => Block::Heading {
                level: *level,
                spans: line(spans),
            },
            markdown::Block::Paragraph(spans) => Block::Paragraph(line(spans)),
            markdown::Block::CodeBlock { lang, code, open } => Block::CodeBlock {
                lang,
                code,
                open: *open,
            },
            markdown::Block::List(list) => Block::List(List {
                ordered: list.ordered,
                start: list.start,
                loose: list.loose,
                items: (list.items.iter())
                    .map(|item| ListItem {
                        checked: item.checked,
                        mark: item.mark,
                        blocks: shown_with_overrides(&item.blocks, refs, overrides, find),
                    })
                    .collect(),
            }),
            markdown::Block::Quote(blocks) => Block::Quote(shown_with_overrides(blocks, refs, overrides, find)),
            markdown::Block::Table(table) => Block::Table(Table {
                aligns: table.aligns.iter().map(|align| align.map(text_align)).collect(),
                head: cells(&table.head),
                rows: table.rows.iter().map(|row| cells(row)).collect(),
            }),
            markdown::Block::Rule => Block::Rule,
            markdown::Block::Html(text) => Block::Html(text),
        })
        .collect()
}

fn text_align(align: Alignment) -> TextAlign {
    match align {
        Alignment::Left => TextAlign::Left,
        Alignment::Center => TextAlign::Center,
        Alignment::Right => TextAlign::Right,
    }
}

/// `spans`, the text of a paragraph, a heading or a cell, as [`shown`] gives it.
#[cfg(test)]
fn shown_line<'a>(spans: &'a [markdown::Inline], refs: Option<&Reading>, find: Option<FindPicture>) -> Vec<Inline<'a>> {
    shown_line_with_overrides(spans, refs, None, find)
}

fn shown_line_with_overrides<'a>(
    spans: &'a [markdown::Inline],
    refs: Option<&Reading>,
    overrides: Option<&github_refs::Overrides>,
    find: Option<FindPicture>,
) -> Vec<Inline<'a>> {
    let mut line = Line {
        numbers: refs.map(|r| Paragraph::with_overrides(r, overrides)),
        find,
        in_link: false,
    };
    line.spans(spans)
}

/// A line of text on its way to be drawn.
struct Line<'r> {
    /// Its numbers of issues and pull requests are read, with the text before them, and are links with their cards.
    numbers: Option<Paragraph<'r>>,
    find: Option<FindPicture<'r>>,
    in_link: bool,
}

impl Line<'_> {
    fn spans<'a>(&mut self, spans: &'a [markdown::Inline]) -> Vec<Inline<'a>> {
        let mut out = Vec::with_capacity(spans.len());
        for span in spans {
            let shown = match span {
                markdown::Inline::Text(text) if self.in_link => {
                    self.unread(text);
                    Inline::Text(text)
                }
                markdown::Inline::Text(text) => {
                    self.text(text, &mut out);
                    continue;
                }
                markdown::Inline::Break => {
                    self.unread("\n");
                    Inline::Break
                }
                markdown::Inline::Code(code) => {
                    self.unread(code);
                    Inline::Code(code)
                }
                markdown::Inline::Strong(children) => Inline::Strong(self.spans(children)),
                markdown::Inline::Emphasis(children) => Inline::Emphasis(self.spans(children)),
                markdown::Inline::Strike(children) => Inline::Strike(self.spans(children)),
                markdown::Inline::Link { label, url } => self.link(label, url),
                markdown::Inline::Image { alt, url } => self.image(alt, url),
            };
            out.push(shown);
        }
        out
    }

    /// `text` is not read for numbers, but it may name the repository of those after it.
    fn unread(&mut self, text: &str) {
        if let Some(numbers) = &mut self.numbers {
            numbers.skip(text);
        }
    }

    /// `text`, its numbers of issues and pull requests, where they are read, links with their cards.
    fn text<'a>(&mut self, text: &'a str, out: &mut Vec<Inline<'a>>) {
        let mut at = 0;
        let found = self.numbers.as_mut().map(|numbers| numbers.text(text));
        for found in found.unwrap_or_default() {
            out.push(Inline::Text(&text[at..found.range.start]));
            let written = &text[found.range.clone()];
            let to = if written.starts_with("https://") {
                to_peek(written, &found.key)
            } else {
                to_peek(&github_refs::url_of(&found.key), &found.key)
            };
            out.push(Inline::Link {
                label: vec![Inline::Text(written)],
                to: Some(to),
            });
            at = found.range.end;
        }
        out.push(Inline::Text(&text[at..]));
    }

    fn link<'a>(&mut self, label: &'a [markdown::Inline], url: &str) -> Inline<'a> {
        let in_link = std::mem::replace(&mut self.in_link, true);
        let label = self.spans(label);
        self.in_link = in_link;
        let to = markdown::safe_href(url).map(|href| {
            let numbers = self.numbers.as_mut();
            match numbers.and_then(|numbers| Some((numbers, github_refs::of_url(url)?))) {
                Some((numbers, key)) => {
                    numbers.linked(&key);
                    to_peek(&href, &key)
                }
                None => to(&href),
            }
        });
        Inline::Link { label, to }
    }

    fn image<'a>(&mut self, alt: &'a str, url: &'a str) -> Inline<'a> {
        // One in a link stays its link.
        let picture = self.find.filter(|_| !self.in_link).and_then(|find| find(url));
        let label = markdown::image_label(alt, url);
        self.unread(if picture.is_some() { "\n" } else { &label });
        Inline::Image {
            src: url,
            alt,
            label,
            to: markdown::safe_href(url).map(|href| to(&href)),
            picture,
        }
    }
}

/// Where a link to `href`, as [`markdown::safe_href`] gave it, goes.
fn to(href: &str) -> LinkTo {
    let host = markdown::host_of(href);
    let title = if host.is_empty() {
        href.to_owned()
    } else {
        format!("{host} — {href}")
    };
    LinkTo {
        href: opened(href),
        title: Some(title.into()),
        peek: None,
    }
}

/// Where a link to `key`, an issue or a pull request, goes: it has no `title`, as its card is where the `title` would be.
fn to_peek(href: &str, key: &GitHubRefKey) -> LinkTo {
    LinkTo {
        href: opened(href),
        title: None,
        peek: Some(PeekKey {
            owner: key.owner.clone(),
            repo: key.repo.clone(),
            number: key.number,
        }),
    }
}

fn opened(href: &str) -> Option<SharedString> {
    markdown::opens(href).then(|| href.to_owned().into())
}

/// The issue or pull request `key` is of, as gasho-hub names it.
pub(in crate::ui) fn ref_key(key: &PeekKey) -> GitHubRefKey {
    GitHubRefKey {
        owner: key.owner.clone(),
        repo: key.repo.clone(),
        number: key.number,
    }
}

/// The data of a figure's table, as it is drawn.
pub(in crate::ui) fn figure_data(table: &reply_visual::Table) -> FigureTable<'_> {
    FigureTable {
        head: &table.head,
        rows: &table.rows,
        numeric: &table.numeric,
        note: table.note.as_deref(),
    }
}

/// What only an agent's reply has: its `gasho-ui` blocks are figures, and its numbers of issues links.
pub(in crate::ui) struct Reply<'a> {
    pub(in crate::ui) detail: &'a Detail,
    /// Its `data-table` is a figure too (the trial feature `reply-data-table`).
    pub(in crate::ui) data_table: bool,
    /// Its numbers of issues and pull requests are links with their cards (the trial feature `github-ref-cards`, on a
    /// working server that reads GitHub).
    pub(in crate::ui) github_refs: bool,
    /// Resolved context overrides for bare `#number` references in this message.
    pub(in crate::ui) ref_overrides: Option<&'a github_refs::Overrides>,
    pub(in crate::ui) visual_turn: VisualTurn,
    /// The window is at least 640px wide (Tailwind's `sm:`): a figure's tile has `sm:p-5`.
    pub(in crate::ui) wide: bool,
    pub(in crate::ui) cx: &'a Context<'a, Root>,
}

impl<'a> Reply<'a> {
    /// How its numbers of issues and pull requests are read: none where they are not links.
    pub(in crate::ui) fn reading(&self) -> Option<&Reading> {
        self.github_refs.then_some(&self.detail.reading)
    }

    /// Context overrides for bare `#number` references when links are enabled.
    pub(in crate::ui) fn overrides(&self) -> Option<&'a github_refs::Overrides> {
        self.github_refs.then_some(self.ref_overrides).flatten()
    }

    /// Its `gasho-ui` block as a figure, one being made or one that cannot be drawn (gasho-web's `FenceView` and
    /// `ReplyVisual`); none of another code block.
    pub(in crate::ui) fn figure(&self, fence: &Fence, md: &Md) -> Option<AnyElement> {
        let &Fence { key, code, path, .. } = fence;
        if fence.lang != reply_visual::LANG {
            return None;
        }
        let read = self.detail.transcript_cache.visual(code, self.data_table);
        Some(match (&read.visual, &read.check.spec) {
            (Some(visual), Some(spec)) => reply_visuals::figure(key, visual, spec, md, self, path),
            _ if self.visual_turn == VisualTurn::Streaming && fence.open != Some(false) => {
                reply_visuals::being_made(key, read.named, md.layer)
            }
            _ => reply_visuals::not_drawn(key, &read, code, md, self, path),
        })
    }
}

/// What the image at `src` of a reply shows as a picture ([`FindPicture`]): none where it is neither on the web nor an
/// image on the working server, one on the working server while it is not connected (`online`), or one that could not be
/// read or shown.
pub(in crate::ui) fn reply_picture(detail: &Detail, src: &str, online: bool) -> Option<Picture> {
    let at = reply_image(src, detail.cwd.as_deref())?;
    let folder = matches!(at, ReplyImage::Local { rel: Some(_), .. });
    if matches!(at, ReplyImage::Local { .. }) && !online {
        return None;
    }
    let (image, unread) = match detail.media.get(at.key()) {
        None => (None, true),
        Some(Media::Reading(_)) => (None, false),
        Some(Media::Done(Outcome::Loaded(image))) => (Some(image.clone()), false),
        Some(Media::Done(Outcome::Failed | Outcome::Unsupported(_))) => return None,
    };
    Some(Picture { image, folder, unread })
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use gasho_gpui::github_refs::Home;
    use gasho_gpui::i18n;
    use gasho_gpui::markdown::{Block, Html, Inline, parse};
    use gasho_gpui_ui_kit::markdown_view::{self, Cut, Look, read_from};
    use gasho_gpui_ui_kit::rich_text::{CODE_CLOSE, CODE_OPEN, CODE_ROOM, Inlines, runs_of};
    use gasho_gpui_ui_kit::texts;
    use gpui::{FontWeight, LayoutDirection, TextStyle};

    use super::*;
    use crate::ui::theme::{FOREGROUND, MUTED_FG, SUBTLE_FG};

    /// The text of `spans`, as it is drawn outside a card.
    fn inlines(spans: &[Inline]) -> Inlines {
        inlines_in(spans, Look::Text)
    }

    fn inlines_in(spans: &[Inline], look: Look) -> Inlines {
        inlines_with(spans, look, None)
    }

    fn inlines_with(spans: &[Inline], look: Look, refs: Option<&Reading>) -> Inlines {
        markdown_view::inlines_in(&shown_line(spans, refs, None), look)
    }

    /// `spans` cut where an image is a picture, as `picture` says by its address.
    fn cut_at_pictures(spans: &[Inline], picture: &dyn Fn(&str) -> bool) -> Vec<Cut> {
        let find = |src: &str| {
            picture(src).then_some(Picture {
                image: None,
                folder: false,
                unread: true,
            })
        };
        markdown_view::cut_at_pictures(&shown_line(spans, None, Some(&find)), Look::Text)
    }

    fn spans_of(text: &str) -> Vec<Inline> {
        match parse(text, Html::Skip).as_slice() {
            [Block::Paragraph(spans)] => spans.clone(),
            other => panic!("{other:?}"),
        }
    }

    // 4rtofl/Gasho.Epic#1310: as a browser's `dir="auto"`.
    #[test]
    fn a_block_is_read_from_the_side_its_first_letter_is_read_from() {
        let sides = |text: &str| -> Vec<_> {
            shown(&parse(text, Html::Skip), None, None)
                .iter()
                .map(read_from)
                .collect()
        };
        let (left, right) = (Some(LayoutDirection::LeftToRight), Some(LayoutDirection::RightToLeft));
        assert_eq!(sides("Hello\n\nمرحبا Hello\n\n`cargo` مرحبا"), [left, right, left]);
        assert_eq!(
            sides("# שלום\n\n- 1.\n- שלום\n\n> **日本語** שלום"),
            [right, right, left]
        );
        assert_eq!(sides("| 1 | شيء |\n|--|--|\n| a | b |"), [right]);
        assert_eq!(sides("123\n\n---\n\n```\nlet a;\n```"), [None, None, None]);
    }

    // Its brackets would go to its left, as those of a word of the text's language.
    #[test]
    fn inline_code_is_from_left_to_right_in_a_text_read_from_the_right() {
        let built = inlines(&spans_of("يحذف `f()` الآن"));
        assert_eq!(built.text.as_ref(), format!("يحذف {CODE_OPEN}f(){CODE_CLOSE} الآن"));
        assert_eq!(
            &built.text[built.grounds[0].clone()],
            format!("{CODE_OPEN}f(){CODE_CLOSE}")
        );
        assert_eq!(&built.text[built.pieces[0].range.clone()], "f()");
    }

    #[test]
    fn inline_code_has_room_on_each_side_on_its_ground_in_the_monospaced_font() {
        let built = inlines(&spans_of("前`x`後"));
        assert_eq!(built.text.as_ref(), format!("前{CODE_ROOM}x{CODE_ROOM}後"));
        let start = "前".len();
        assert_eq!(built.grounds.len(), 1);
        assert_eq!(built.grounds[0], start..start + 2 * CODE_ROOM.len() + 1);
        let code = &built.pieces[0];
        assert_eq!(&built.text[code.range.clone()], "x");
        assert!(code.mono);
        assert_eq!(code.style.color, Some(FOREGROUND().into()));
        // 6px at 14px: a thin and a four-per-em space of Gen Interface JP.
        assert_eq!(CODE_ROOM, "\u{2009}\u{2005}");
    }

    #[test]
    fn links_open_only_what_is_safe_and_are_drawn_as_gasho_web_draws_them() {
        let built = inlines(&spans_of(
            "[安全](HTTPS://Example.com/a) [相対](/docs) [危ない](javascript:alert(1)) ![図](https://example.com/x.png)",
        ));
        let text = |range: &Range<usize>| built.text[range.clone()].to_owned();
        let links: Vec<_> = built
            .links
            .iter()
            .map(|link| {
                (
                    text(&link.range),
                    link.href.as_ref().map(|h| h.to_string()),
                    link.hover_underline,
                )
            })
            .collect();
        assert_eq!(
            links,
            [
                ("安全".into(), Some("https://example.com/a".into()), true),
                ("相対".into(), None, true),
                ("画像：図".into(), Some("https://example.com/x.png".into()), false),
            ]
        );
        assert_eq!(built.dotted.iter().map(text).collect::<Vec<_>>(), ["危ない"]);
        let underline = |s: &str| {
            built
                .pieces
                .iter()
                .find(|piece| text(&piece.range) == s)
                .and_then(|piece| piece.style.underline)
        };
        // `decoration-neutral-500`, and the image's in the text's color.
        assert_eq!(underline("安全").and_then(|u| u.color), Some(SUBTLE_FG().into()));
        assert_eq!(underline("画像：図").map(|u| u.color), Some(None));
        assert_eq!(underline("危ない"), None);
    }

    #[test]
    fn a_link_under_the_pointer_is_underlined_in_the_text_s_color() {
        let built = inlines(&spans_of("前 [a](https://a.test) [b](https://b.test)"));
        let colors = |over| {
            runs_of(&built, &TextStyle::default(), over)
                .iter()
                .filter_map(|run| run.underline.map(|u| u.color.unwrap_or(run.color)))
                .collect::<Vec<_>>()
        };
        let subtle = SUBTLE_FG().into();
        let text_color = TextStyle::default().color;
        assert_eq!(colors(None), [subtle, subtle]);
        assert_eq!(colors(Some(1)), [subtle, text_color]);
    }

    #[test]
    fn struck_text_is_muted_and_strong_text_semibold() {
        let built = inlines(&spans_of("~~旧~~ **太**"));
        assert_eq!(built.pieces[0].style.color, Some(MUTED_FG().into()));
        assert!(built.pieces[0].style.strikethrough.is_some());
        assert_eq!(built.pieces[1].style.font_weight, Some(FontWeight::SEMIBOLD));
    }

    /// What `text` is cut into where each image is a picture: the texts as written, and the pictures' addresses.
    fn cut(text: &str) -> Vec<String> {
        cut_at_pictures(&spans_of(text), &|url| !url.ends_with(".md"))
            .into_iter()
            .map(|cut| match cut {
                Cut::Text(text) => text.text.to_string(),
                Cut::Picture(url, _) => format!("<{url}>"),
                Cut::Break => "↵".into(),
            })
            .collect()
    }

    // gasho-web's pictures are in the line of text; here each starts a line, beside the pictures right before it. A line
    // break parts them as it does there.
    // A card's `Link`: `title={host ? `${host} — ${safe}` : safe}`, and over one not opened 「安全のためリンクを無効にしました」;
    // gasho-web's other Markdown gives its links none.
    #[test]
    fn in_a_card_a_link_says_where_it_goes_and_one_not_opened_why_once_the_pointer_rests_on_it() {
        texts::find_with(i18n::text);
        let card = |text: &str| match markdown::card::parse(text).as_slice() {
            [Block::Paragraph(spans)] => inlines_in(spans, Look::Card),
            other => panic!("{other:?}"),
        };
        let titles = |inlines: &Inlines| -> Vec<(String, String)> {
            inlines
                .titles
                .iter()
                .map(|title| (inlines.text[title.range.clone()].to_owned(), title.text.to_string()))
                .collect()
        };
        let links = card("[文書](https://www.example.com/a) と [メモ](./notes.md) と [悪い](javascript:alert(1))");
        assert_eq!(
            titles(&links),
            [
                ("文書".to_owned(), "example.com — https://www.example.com/a".to_owned()),
                ("メモ".to_owned(), "./notes.md".to_owned()),
                ("悪い".to_owned(), "安全のためリンクを無効にしました".to_owned()),
            ]
        );
        let images = card("![図](https://example.com/a.png) ![x](javascript:alert(1))");
        assert_eq!(
            titles(&images),
            [
                (
                    "画像：図".to_owned(),
                    "example.com — https://example.com/a.png".to_owned()
                ),
                ("画像：x".to_owned(), "安全のためリンクを無効にしました".to_owned()),
            ]
        );
        assert!(inlines(&spans_of("[文書](https://example.com/a)")).titles.is_empty());
    }

    /// The links of `inlines`: each as it is written, where it goes and the number it peeks at.
    fn links_of(inlines: &Inlines) -> Vec<(String, Option<String>, Option<String>)> {
        inlines
            .links
            .iter()
            .map(|link| {
                (
                    inlines.text[link.range.clone()].to_owned(),
                    link.href.as_ref().map(|href| href.to_string()),
                    link.peek
                        .as_ref()
                        .map(|key| format!("{}/{}#{}", key.owner, key.repo, key.number)),
                )
            })
            .collect()
    }

    fn peeking(written: &str, href: &str, named: &str) -> (String, Option<String>, Option<String>) {
        (written.to_owned(), Some(href.to_owned()), Some(named.to_owned()))
    }

    // 4rtofl/Gasho.Epic#1156: in a reply, the numbers are links that open GitHub and peek at their card, without a
    // `title` (the card is where it would be); in code, they stay as written; without the trial feature, as before.
    #[test]
    fn in_a_reply_the_numbers_are_links_that_peek_and_in_code_they_are_not() {
        let reading = Reading {
            home: Some(Home {
                owner: "4rtofl".into(),
                name: "Gasho.Epic".into(),
            }),
            repos: vec![],
        };
        let card = |text: &str| match markdown::card::parse(text).as_slice() {
            [Block::Paragraph(spans)] => spans.clone(),
            other => panic!("{other:?}"),
        };
        let text = "#1122 と Gasho.Web#377 と 4rtofl/Gasho.Epic#1117 と https://github.com/4rtofl/Gasho.GPUI/pull/581 \
                    と [Gasho.GPUI の PR](https://github.com/4rtofl/Gasho.GPUI/pull/596) と `#1122` と [文書](https://example.com/a)";
        let inlines = inlines_with(&card(text), Look::Card, Some(&reading));
        assert_eq!(
            links_of(&inlines),
            [
                peeking(
                    "#1122",
                    "https://github.com/4rtofl/Gasho.Epic/issues/1122",
                    "4rtofl/Gasho.Epic#1122"
                ),
                peeking(
                    "Gasho.Web#377",
                    "https://github.com/4rtofl/Gasho.Web/issues/377",
                    "4rtofl/Gasho.Web#377"
                ),
                peeking(
                    "4rtofl/Gasho.Epic#1117",
                    "https://github.com/4rtofl/Gasho.Epic/issues/1117",
                    "4rtofl/Gasho.Epic#1117"
                ),
                peeking(
                    "https://github.com/4rtofl/Gasho.GPUI/pull/581",
                    "https://github.com/4rtofl/Gasho.GPUI/pull/581",
                    "4rtofl/Gasho.GPUI#581"
                ),
                peeking(
                    "Gasho.GPUI の PR",
                    "https://github.com/4rtofl/Gasho.GPUI/pull/596",
                    "4rtofl/Gasho.GPUI#596"
                ),
                ("文書".to_owned(), Some("https://example.com/a".to_owned()), None),
            ]
        );
        // Only the link that does not peek says where it goes once the pointer rests on it.
        let titled: Vec<_> = inlines
            .titles
            .iter()
            .map(|title| inlines.text[title.range.clone()].to_owned())
            .collect();
        assert_eq!(titled, ["文書"]);
        // Underlined as the reply's other links are, in the muted color.
        let number = &inlines.pieces[0];
        assert_eq!(number.range, 0.."#1122".len());
        assert!(number.style.underline.is_some());

        // In CommonMark's reading of a reply, the same; in code, a number is no link.
        let inlines = inlines_with(&spans_of("#1122 と `#1122`"), Look::Text, Some(&reading));
        assert_eq!(links_of(&inlines).len(), 1);
        let block = parse("```\n#1122\n```", Html::Skip);
        assert!(matches!(block.as_slice(), [Block::CodeBlock { .. }]));

        // Without the trial feature, `#1122` is text and an address the link it was.
        let inlines = inlines_with(&card(text), Look::Card, None);
        assert_eq!(
            links_of(&inlines)
                .into_iter()
                .map(|(written, _, peek)| (written, peek.is_some()))
                .collect::<Vec<_>>(),
            [
                ("https://github.com/4rtofl/Gasho.GPUI/pull/581".to_owned(), false),
                ("Gasho.GPUI の PR".to_owned(), false),
                ("文書".to_owned(), false),
            ]
        );
    }

    // 4rtofl/Gasho.GPUI#905: a repository's name before a number is read also where it is bold, inline code or a link's
    // text, which are drawn as pieces of their own; the numbers in inline code stay as written.
    #[test]
    fn a_repository_s_name_in_a_piece_of_its_own_names_the_number_after_it() {
        let repo = |name: &str| Home {
            owner: "4rtofl".into(),
            name: name.into(),
        };
        let reading = Reading {
            home: Some(repo("Gasho.Epic")),
            repos: vec![repo("Gasho.Hub")],
        };
        let peeks = |text: &str| -> Vec<(String, Option<String>)> {
            links_of(&inlines_with(&spans_of(text), Look::Text, Some(&reading)))
                .into_iter()
                .map(|(written, _, peek)| (written, peek))
                .collect()
        };
        let link = |written: &str, named: &str| (written.to_owned(), Some(named.to_owned()));
        for text in [
            "**Hub** の #73",
            "`Hub` の #73",
            "*Gasho.Hub* の **#73**",
            "**Hub の PR** #73",
            "**Hub**#73",
        ] {
            assert_eq!(peeks(text), [link("#73", "4rtofl/Gasho.Hub#73")], "{text}");
        }
        assert_eq!(
            peeks("**Hub** の **#73**・**#74** と #75"),
            [
                link("#73", "4rtofl/Gasho.Hub#73"),
                link("#74", "4rtofl/Gasho.Hub#74"),
                link("#75", "4rtofl/Gasho.Epic#75"),
            ]
        );
        assert_eq!(
            peeks("[Hub](https://github.com/4rtofl/Gasho.Hub) の #73"),
            [("Hub".to_owned(), None), link("#73", "4rtofl/Gasho.Hub#73")]
        );
        assert_eq!(
            peeks("[#1](https://github.com/rust-lang/rust/issues/1)、#2"),
            [link("#1", "rust-lang/rust#1"), link("#2", "rust-lang/rust#2")]
        );
        assert_eq!(peeks("**Bug**#73"), [link("#73", "4rtofl/Gasho.Epic#73")]);
        assert!(peeks("`Hub の #73`").is_empty());
        // A line's end ends what a name is of.
        assert_eq!(peeks("Hub\n#73"), [link("#73", "4rtofl/Gasho.Epic#73")]);
    }

    #[test]
    fn a_text_is_cut_where_its_images_are_pictures_without_the_breaks_before_them() {
        assert_eq!(cut("前\n![図](a.png)\n後"), ["前", "<a.png>", "↵", "後"]);
        assert_eq!(
            cut("![a](1.png) ![b](2.png)\n![c](3.png)"),
            ["<1.png>", "<2.png>", "↵", "<3.png>"]
        );
        assert_eq!(cut("見て ![a](1.png) ここ"), ["見て ", "<1.png>", " ここ"]);
        assert_eq!(
            cut("[リンク](https://example.test)\n![a](1.png)"),
            ["リンク", "<1.png>"]
        );
        // Not a picture, or in a link: its link, as before.
        assert_eq!(cut("前 ![メモ](notes.md) 後"), ["前 画像：メモ 後"]);
        assert_eq!(cut("[![a](1.png)](https://example.test)"), ["画像：a"]);
    }

    #[test]
    fn the_text_after_a_picture_keeps_how_it_is_drawn_from_its_own_start() {
        let cuts = cut_at_pictures(&spans_of("**太![a](1.png)字**"), &|_| true);
        let [Cut::Text(before), Cut::Picture(..), Cut::Text(after)] = cuts.as_slice() else {
            panic!("{cuts:?}");
        };
        assert_eq!(before.text.as_ref(), "太");
        assert_eq!(after.text.as_ref(), "字");
        assert_eq!(after.pieces.len(), 1);
        assert_eq!(after.pieces[0].range, 0.."字".len());
        assert_eq!(after.pieces[0].style.font_weight, Some(FontWeight::SEMIBOLD));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gasho_gpui::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};
    use gasho_gpui_ui_kit::markdown_view::{Look, inlines_in};
    use gpui::{Modifiers, TestAppContext};

    use crate::ui::parts::window_for_test;
    use crate::ui::tests::root_for_test;

    const REPLY: &str = "# 見出し\n\n段落の `code` と [リンク](https://example.com) と [危ない](javascript:x) と [相対](/docs)\n\n\
        - [x] 済んだ\n- [ ] まだ\n\n1. 一\n2. 二\n   - 入れ子\n\n> 引用\n\n| 名前 | 説明 |\n|:--|--:|\n| `a` | 長い説明の文 |\n\n\
        ---\n\n```rust\nfn main() {\n\tprintln!(\"x\");\n}\n```\n\n脚注[^1]\n\n[^1]: 注";

    fn said(uuid: &str, role: TranscriptRole, text: &str) -> TranscriptEntry {
        TranscriptEntry {
            uuid: uuid.into(),
            ts: None,
            role,
            blocks: vec![TranscriptBlock::Text {
                text: text.into(),
                cards: Vec::new(),
            }]
            .into(),
            interrupted: false,
            is_sidechain: false,
            compaction: None,
            queued: false,
            stop_blocked: false,
            unreadable: false,
        }
    }

    // 4rtofl/Gasho.Epic#1156: only an agent's reply has its numbers read, not what the user said; and only with the trial
    // feature and a gasho-daemon that reads GitHub (`Files::github_refs`).
    #[test]
    fn only_a_reply_has_its_numbers_read() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            if let Some(detail) = root.detail_mut() {
                detail.reading.home = Some(gasho_gpui::github_refs::Home {
                    owner: "4rtofl".into(),
                    name: "Gasho.Epic".into(),
                });
            }
            let detail = root.detail_ref().expect("the session is open");
            let spans = vec![gasho_gpui::markdown::Inline::Text("#1122 を見て".into())];
            let links = |reply: bool, github_refs: bool, look: Look| {
                let reply = reply.then_some(super::Reply {
                    detail,
                    data_table: false,
                    github_refs,
                    ref_overrides: None,
                    visual_turn: super::VisualTurn::Past,
                    wide: false,
                    cx: &*cx,
                });
                let refs = reply.as_ref().and_then(super::Reply::reading);
                inlines_in(&super::shown_line(&spans, refs, None), look).links.len()
            };
            assert_eq!(links(true, true, Look::Card), 1, "a reply's card");
            assert_eq!(links(true, true, Look::Text), 1, "a reply drawn as CommonMark reads it");
            assert_eq!(links(false, true, Look::Text), 0, "what the user said");
            assert_eq!(links(true, false, Look::Card), 0, "without the trial feature");
        });
    }

    // 4rtofl/Gasho.GPUI#1166 conditions 1, 2, 4: shown_with_overrides applies Haiku overrides to bare `#number`,
    // drops null overrides to plain text, and resolves user messages when reading is provided.
    #[test]
    fn user_message_numbers_become_links_when_github_refs_is_on() {
        use gasho_gpui::github_refs::{Home, Reading};
        let reading = Reading {
            home: Some(Home {
                owner: "4rtofl".into(),
                name: "Gasho.Epic".into(),
            }),
            ..Reading::default()
        };
        let blocks = gasho_gpui::markdown::parse("#123 と #1 と 4rtofl/Gasho.Hub#73", gasho_gpui::markdown::Html::Text);
        let mut overrides = gasho_gpui::github_refs::Overrides::new();
        overrides.insert(
            123,
            Some(Home {
                owner: "4rtofl".into(),
                name: "Gasho.GPUI".into(),
            }),
        );
        overrides.insert(1, None);
        let shown = super::shown_with_overrides(&blocks, Some(&reading), Some(&overrides), None);
        let super::Block::Paragraph(inlines) = &shown[0] else {
            panic!("expected paragraph");
        };
        let peeks: Vec<_> = inlines
            .iter()
            .filter_map(|inline| match inline {
                super::Inline::Link { to: Some(to), .. } => to.peek.as_ref().map(|p| (&p.owner, &p.repo, p.number)),
                _ => None,
            })
            .collect();
        assert_eq!(
            peeks,
            vec![
                (&"4rtofl".to_string(), &"Gasho.GPUI".to_string(), 123),
                (&"4rtofl".to_string(), &"Gasho.Hub".to_string(), 73),
            ]
        );
    }

    #[test]
    fn a_conversation_of_every_kind_of_block_is_drawn_and_its_code_copied_from_its_button() {
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            let entries = vec![
                said("u", TranscriptRole::User, "<b>太字</b> と **太字**"),
                said("a", TranscriptRole::Assistant, REPLY),
                said("s", TranscriptRole::System, "\nそのまま *出す*\n"),
            ];
            detail
                .transcript_mut()
                .apply_page("m1", "s1", entries, 0, 3, None, false);
            detail.transcript_mut().loaded = true;
            cx.notify();
        });
        cx.run_until_parked();

        let button = cx
            .debug_bounds("code-copy")
            .expect("the code block's copy button is drawn");
        cx.simulate_mouse_move(button.center(), None, Modifiers::none());
        cx.simulate_click(button.center(), Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("fn main() {\n\tprintln!(\"x\");\n}")
        );
        let copied = root.read_with(cx, |root, _| root.detail_ref().and_then(|detail| detail.copied.clone()));
        assert!(copied.is_some(), "the button says it copied");
    }
}
