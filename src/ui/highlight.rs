// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! code-highlight (4rtofl/Gasho.Epic#1274): a code in the files panel and in the conversation, its comments, its
//! strings, its keywords and so on each in a color. A code is drawn at once in one color; it is read away from the
//! screens from its top, and what shows it is drawn again once the lines in view have their colors.

use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::rc::Rc;

use gpui::{App, Context, Hsla, Priority, SharedString, Task, WeakEntity};

use super::Root;
use super::fonts::LineColors;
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

/// A code with its colors, which are read while it is drawn; a clone is of the same.
#[derive(Clone)]
struct Coloring {
    colors: Rc<RefCell<Colors>>,
    /// The first of its lines painted since what shows it was last told to be drawn again, and the line after the last of
    /// them: it can be in view in two places, one of which is drawn without the other.
    in_view: Rc<Cell<(usize, usize)>>,
    /// Whether it is read once it is in view, and not as it is drawn.
    waits: bool,
    reading: Rc<Cell<bool>>,
    /// Reads the code; it ends with this.
    task: Rc<RefCell<Option<Task<()>>>>,
    root: WeakEntity<Root>,
    /// Tells what shows it to be drawn again.
    drawn_again: fn(&mut Root, &mut Context<Root>),
}

/// The lines in view while none is.
const NONE_IN_VIEW: (usize, usize) = (usize::MAX, 0);

impl Coloring {
    fn new(
        colors: Colors,
        waits: bool,
        root: WeakEntity<Root>,
        drawn_again: fn(&mut Root, &mut Context<Root>),
    ) -> Self {
        Self {
            colors: Rc::new(RefCell::new(colors)),
            in_view: Rc::new(Cell::new(NONE_IN_VIEW)),
            waits,
            reading: Rc::default(),
            task: Rc::default(),
            root,
            drawn_again,
        }
    }

    /// `text` is drawn.
    fn draw(&self, text: &SharedString, cx: &App) {
        self.colors.borrow_mut().set_text(text.clone());
        if !self.waits {
            self.read_on(cx);
        }
    }

    /// Reads what is left of it. A code in view comes before those that are not.
    fn read_on(&self, cx: &App) {
        // One that is reading goes on with a new text by itself.
        if self.reading.get() || self.colors.borrow().next_step().is_none() {
            return;
        }
        self.reading.set(true);
        let Self {
            colors,
            in_view,
            waits,
            reading,
            root,
            drawn_again,
            ..
        } = self.clone();
        let task = cx.spawn(async move |cx| {
            loop {
                let out_of_view = in_view.get() == NONE_IN_VIEW;
                // Painted again, it is read on.
                if waits && out_of_view {
                    break;
                }
                let step = colors.borrow().next_step();
                let Some(step) = step else {
                    break;
                };
                let priority = if out_of_view { Priority::Low } else { Priority::Medium };
                let read = cx
                    .background_executor()
                    .spawn_with_priority(priority, async move { step.run() })
                    .await;
                let lines = read.lines();
                let changed = colors.borrow_mut().take(read);
                let (first, end) = in_view.get();
                if changed && lines.start < end && first < lines.end {
                    in_view.set(NONE_IN_VIEW);
                    if root.update(cx, drawn_again).is_err() {
                        return;
                    }
                }
            }
            reading.set(false);
        });
        *self.task.borrow_mut() = Some(task);
    }

    /// The colors of the lines of a text drawn, the first of which is its line `first` (from 0).
    fn lines_from(&self, first: usize) -> LineColors {
        let coloring = self.clone();
        Rc::new(move |line: usize, cx: &mut App| {
            let line = first + line;
            let (start, end) = coloring.in_view.get();
            coloring.in_view.set((start.min(line), end.max(line + 1)));
            if coloring.waits {
                coloring.read_on(cx);
            }
            coloring.colors.borrow().line(line).map(in_color).collect()
        })
    }

    /// It is not drawn now: its reading ends, and goes on from there once it is drawn again.
    fn pause(&self) {
        if self.reading.replace(false) {
            *self.task.borrow_mut() = None;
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
            let colors = Colors::new(Language::OfFile(path.to_owned()), text.clone());
            files.insert(0, Coloring::new(colors, false, cx.weak_entity(), |_, cx| cx.notify()));
            files.truncate(KEPT_FILES);
            0
        });
        files[..=at].rotate_right(1);
        files[0].draw(text, cx);
    }

    /// The lines of the text drawn from its line `first` (from 0) on, `drawn`, in their colors.
    pub(super) fn lines_from(&self, first: usize, drawn: PickText) -> PickText {
        match self.files.borrow().first() {
            Some(coloring) => drawn.colored(coloring.lines_from(first)),
            None => drawn,
        }
    }

    /// The panel shows another file, or none.
    pub(super) fn pause(&self) {
        self.files.borrow().iter().for_each(Coloring::pause);
    }
}

/// How many bytes of the code blocks not drawn keep their colors, for those shown again to have them at once.
const KEPT_BLOCKS: usize = 1024 * 1024;

/// The colors of the code blocks drawn ([`TranscriptCache`](super::detail::TranscriptCache)), and of those drawn last
/// before them.
pub(super) struct BlockColors {
    /// Whether those out of view, which are drawn with the rest of a conversation, wait to be read until they are in
    /// view.
    wait: bool,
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

impl Default for BlockColors {
    fn default() -> Self {
        Self {
            // On the web, the first lines read in each language keep the one thread, which draws the screens, for long.
            wait: cfg!(target_family = "wasm"),
            hasher: RandomState::default(),
            blocks: RefCell::default(),
            frame: Cell::default(),
        }
    }
}

impl BlockColors {
    /// The colors of the lines of `text`, a code block's as it is drawn, in the language `lang` it is said to be in.
    pub(super) fn draw(&self, lang: &str, text: &SharedString, cx: &Context<Root>) -> LineColors {
        let mut blocks = self.blocks.borrow_mut();
        let lang = parse::language_of(lang);
        let key = (text.len(), self.hasher.hash_one((lang, text.as_ref())));
        let coloring = match blocks.remove(&key) {
            Some(block) => block.coloring,
            None => written_on(&mut blocks, lang, text).unwrap_or_else(|| {
                let colors = Colors::new(Language::Named(lang.to_owned()), text.clone());
                Coloring::new(colors, self.wait, cx.weak_entity(), Root::code_read)
            }),
        };
        coloring.draw(text, cx);
        let colors = coloring.lines_from(0);
        let block = Block {
            coloring,
            drawn: self.frame.get(),
            went_on: false,
        };
        blocks.insert(key, block);
        colors
    }

    /// Once a frame, before anything is drawn in it. The blocks drawn in the last frame, or in one of the `held` before
    /// it, are shown still: of the others, those that more was written of are forgotten, and those drawn the longest ago
    /// past [`KEPT_BLOCKS`]. The rest are read on: one can be in the side panel, drawn from gpui's cache since.
    pub(super) fn sweep(&self, held: u64) {
        let last = self.frame.get();
        self.frame.set(last + 1);
        let shown_from = last.saturating_sub(held);
        let mut blocks = self.blocks.borrow_mut();
        blocks.retain(|_, block| block.drawn >= shown_from || !block.went_on);
        let mut hidden: Vec<_> = blocks
            .iter()
            .filter(|(_, block)| block.drawn < shown_from)
            .map(|(key, block)| (block.drawn, *key))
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
/// line break before it goes with, and what came of the fence before the rest of it. A blank one has none, and does not
/// tell how a PHP block is to be read yet.
fn written_on(blocks: &mut HashMap<(usize, u64), Block>, lang: &str, text: &SharedString) -> Option<Coloring> {
    let before = blocks
        .iter()
        .filter(|(_, block)| {
            let colors = block.coloring.colors.borrow();
            let written = colors.text().trim_end().trim_end_matches(['`', '~']).trim_end();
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
    let Coloring {
        colors,
        waits,
        root,
        drawn_again,
        ..
    } = &block.coloring;
    Some(Coloring::new(
        colors.borrow().clone(),
        *waits,
        root.clone(),
        *drawn_again,
    ))
}

impl Root {
    /// More of a code block is read. The conversation is not drawn again for what [`Root`] is.
    fn code_read(&mut self, cx: &mut Context<Self>) {
        self.parts.conversation.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
}
