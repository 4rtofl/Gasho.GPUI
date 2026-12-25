// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! code-highlight (4rtofl/Gasho.Epic#1274): a code in the files panel and in the conversation, its comments, its
//! strings, its keywords and so on each in a color. A code is drawn at once in one color; it is read away from the
//! screens from its top, and what shows it is drawn again with the colors read so far.

use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::rc::Rc;

use gpui::{Context, Hsla, Priority, SharedString, Task};

use super::Root;
use super::pick_text::PickText;
use super::theme::{
    CODE_COMMENT, CODE_CONSTANT, CODE_DELETED, CODE_FUNCTION, CODE_INSERTED, CODE_KEYWORD, CODE_STRING, CODE_TAG,
    CODE_TYPE,
};
use parse::{Colors, Kind, Language};

mod parse;
#[cfg(all(test, target_os = "linux"))]
mod tests;

impl Kind {
    fn color(self) -> Hsla {
        match self {
            Self::Comment => CODE_COMMENT(),
            Self::String => CODE_STRING(),
            Self::Keyword => CODE_KEYWORD(),
            Self::Constant => CODE_CONSTANT(),
            Self::Function => CODE_FUNCTION(),
            Self::Type => CODE_TYPE(),
            Self::Tag => CODE_TAG(),
            Self::Inserted => CODE_INSERTED(),
            Self::Deleted => CODE_DELETED(),
        }
        .into()
    }
}

fn in_color((range, kind): (Range<usize>, Kind)) -> (Range<usize>, Hsla) {
    (range, kind.color())
}

/// A code with its colors, which are read while it is drawn.
struct Coloring {
    colors: Rc<RefCell<Colors>>,
    reading: Rc<Cell<bool>>,
    /// Reads the code; it ends with this.
    task: Option<Task<()>>,
}

impl Coloring {
    fn new(colors: Colors) -> Self {
        Self {
            colors: Rc::new(RefCell::new(colors)),
            reading: Rc::default(),
            task: None,
        }
    }

    /// `text` is drawn: reads what is left of it, telling `drawn_again` of each few lines read.
    fn go_on(&mut self, text: &SharedString, drawn_again: fn(&mut Root, &mut Context<Root>), cx: &Context<Root>) {
        self.colors.borrow_mut().set_text(text.clone());
        // One that is reading goes on with the new text by itself.
        if self.reading.get() || self.colors.borrow().next_step().is_none() {
            return;
        }
        self.reading.set(true);
        let (colors, reading) = (self.colors.clone(), self.reading.clone());
        self.task = Some(cx.spawn(async move |root, cx| {
            loop {
                let step = colors.borrow().next_step();
                let Some(step) = step else {
                    break;
                };
                let read = cx
                    .background_executor()
                    .spawn_with_priority(Priority::Low, async move { step.run() })
                    .await;
                let changed = colors.borrow_mut().take(read);
                if changed && root.update(cx, drawn_again).is_err() {
                    return;
                }
            }
            reading.set(false);
        }));
    }

    /// It is not drawn now: its reading ends, and goes on from there once it is drawn again.
    fn pause(&mut self) {
        if self.reading.replace(false) {
            self.task = None;
        }
    }
}

/// How many files keep their colors, for the one shown again to have them at once.
const KEPT_FILES: usize = 4;

/// The colors of the files the files panel shows as text, and those of the code blocks of every session.
#[derive(Default)]
pub(super) struct FileColors {
    /// The one drawn last first.
    files: RefCell<Vec<Coloring>>,
    pub(super) blocks: Rc<BlockColors>,
}

impl FileColors {
    /// `text`, of the file at `path`, is drawn. Read again after a change, its lines that are as before keep their colors.
    pub(super) fn draw(&self, path: &str, text: &SharedString, cx: &Context<Root>) {
        let mut files = self.files.borrow_mut();
        let of_path =
            |coloring: &Coloring| matches!(coloring.colors.borrow().language(), Language::OfFile(p) if p == path);
        let at = files.iter().position(of_path).unwrap_or_else(|| {
            files.insert(
                0,
                Coloring::new(Colors::new(Language::OfFile(path.to_owned()), text.clone())),
            );
            files.truncate(KEPT_FILES);
            0
        });
        files[..=at].rotate_right(1);
        files[0].go_on(text, |_, cx| cx.notify(), cx);
    }

    /// The line `line` (from 0) of the text drawn, `drawn`, in its colors.
    pub(super) fn line(&self, line: usize, drawn: PickText) -> PickText {
        drawn.colored(self.line_colors(line))
    }

    fn line_colors(&self, line: usize) -> Vec<(Range<usize>, Hsla)> {
        let files = self.files.borrow();
        let colors = files.first().map(|coloring| coloring.colors.borrow());
        colors.map_or_else(Vec::new, |colors| colors.line(line).map(in_color).collect())
    }

    /// The whole of the text drawn, `drawn`, with the lines of it in view in their colors.
    pub(super) fn whole(&self, drawn: PickText) -> PickText {
        let Some(colors) = self.files.borrow().first().map(|coloring| coloring.colors.clone()) else {
            return drawn;
        };
        drawn.colored_in_view(Rc::new(move |line: usize| -> Vec<(Range<usize>, Hsla)> {
            colors.borrow().line(line).map(in_color).collect()
        }))
    }

    /// The panel shows another file, or none.
    pub(super) fn pause(&self) {
        self.files.borrow_mut().iter_mut().for_each(Coloring::pause);
    }
}

/// How many bytes of the code blocks not drawn keep their colors, for those shown again to have them at once.
const KEPT_BLOCKS: usize = 1024 * 1024;

/// The colors of the code blocks drawn ([`TranscriptCache`](super::detail::TranscriptCache)), and of those drawn last
/// before them.
#[derive(Default)]
pub(super) struct BlockColors {
    hasher: RandomState,
    /// By the length of the code, and the hash of it and its language.
    blocks: RefCell<HashMap<(usize, u64), Block>>,
    frame: Cell<u64>,
}

struct Block {
    coloring: Coloring,
    /// The frame it was last drawn in.
    drawn: u64,
    /// More of it was written: another has its colors.
    went_on: bool,
}

impl BlockColors {
    /// The colors read so far of `text`, a code block's as it is drawn, in the language `lang` it is said to be in.
    pub(super) fn draw(&self, lang: &str, text: &SharedString, cx: &Context<Root>) -> Vec<(Range<usize>, Hsla)> {
        let mut blocks = self.blocks.borrow_mut();
        let lang = parse::language_of(lang);
        let key = (text.len(), self.hasher.hash_one((lang, text.as_ref())));
        if !blocks.contains_key(&key) {
            let coloring = written_on(&mut blocks, lang, text)
                .unwrap_or_else(|| Coloring::new(Colors::new(Language::Named(lang.to_owned()), text.clone())));
            blocks.insert(
                key,
                Block {
                    coloring,
                    drawn: 0,
                    went_on: false,
                },
            );
        }
        let Some(block) = blocks.get_mut(&key) else {
            return Vec::new();
        };
        block.drawn = self.frame.get();
        block.went_on = false;
        block.coloring.go_on(text, Root::code_read, cx);
        block.coloring.colors.borrow().all().map(in_color).collect()
    }

    /// Once a frame, before anything is drawn in it. The blocks drawn in the last frame, or in one of the `held` before
    /// it, are shown still: of the others, those that more was written of are forgotten, and those drawn the longest ago
    /// past [`KEPT_BLOCKS`].
    pub(super) fn sweep(&self, held: u64) {
        let last = self.frame.get();
        self.frame.set(last + 1);
        let shown_from = last.saturating_sub(held);
        let mut blocks = self.blocks.borrow_mut();
        blocks.retain(|_, block| block.drawn >= shown_from || !block.went_on);
        let mut hidden: Vec<_> = blocks
            .iter_mut()
            .filter(|(_, block)| block.drawn < shown_from)
            .map(|(key, block)| {
                block.coloring.pause();
                (block.drawn, *key)
            })
            .collect();
        hidden.sort_unstable_by_key(|(drawn, _)| Reverse(*drawn));
        let mut bytes = 0;
        for (_, key) in hidden {
            bytes += key.0;
            if bytes > KEPT_BLOCKS {
                blocks.remove(&key);
            }
        }
    }
}

/// The colors of the block `text` was until more of it was written, or until the fence that closes it was, which the
/// line break before it goes with.
fn written_on(blocks: &mut HashMap<(usize, u64), Block>, lang: &str, text: &SharedString) -> Option<Coloring> {
    let before = blocks
        .iter()
        .filter(|(_, block)| {
            let colors = block.coloring.colors.borrow();
            let written = colors.text().trim_end_matches('\n');
            !written.is_empty()
                && text.starts_with(written)
                && matches!(colors.language(), Language::Named(name) if name == lang)
        })
        .max_by_key(|((len, _), _)| *len)
        .map(|(key, _)| *key)?;
    let block = blocks.get_mut(&before)?;
    if block.coloring.reading.get() {
        // Taken as it reads: begun anew each time more is written, a reading would never end.
        return blocks.remove(&before).map(|block| block.coloring);
    }
    block.went_on = true;
    let colors = block.coloring.colors.borrow().clone();
    Some(Coloring::new(colors))
}

impl Root {
    /// More of a code block is read. The conversation is not drawn again for what [`Root`] is.
    fn code_read(&mut self, cx: &mut Context<Self>) {
        self.parts.conversation.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
}
