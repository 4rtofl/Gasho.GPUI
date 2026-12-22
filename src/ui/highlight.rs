// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! code-highlight (4rtofl/Gasho.Epic#1274): a code in the files panel and in the conversation, its comments, its
//! strings, its keywords and so on each in a color. A code is drawn at once in one color; it is read away from the
//! screens from its top, and what shows it is drawn again with the colors read so far.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::rc::Rc;

use gpui::{Context, Hsla, Priority, SharedString, Task};

use super::Root;
use super::pick_text::PickText;
use super::theme::{CODE_COMMENT, CODE_CONSTANT, CODE_FUNCTION, CODE_KEYWORD, CODE_STRING, CODE_TAG, CODE_TYPE};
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
}

/// The colors of the file the files panel shows as text.
#[derive(Default)]
pub(super) struct FileColors(RefCell<Option<Coloring>>);

impl FileColors {
    /// `text`, of the file at `path`, is drawn. Read again after a change, it keeps its colors above the change.
    pub(super) fn draw(&self, path: &str, text: &SharedString, cx: &Context<Root>) {
        let mut shown = self.0.borrow_mut();
        let of_path =
            |coloring: &Coloring| matches!(coloring.colors.borrow().language(), Language::OfFile(p) if p == path);
        if !shown.as_ref().is_some_and(of_path) {
            *shown = None;
        }
        shown
            .get_or_insert_with(|| Coloring::new(Colors::new(Language::OfFile(path.to_owned()), text.clone())))
            .go_on(text, |_, cx| cx.notify(), cx);
    }

    /// The line `line` (from 0) of the text drawn, `drawn`, in its colors.
    pub(super) fn line(&self, line: usize, drawn: PickText) -> PickText {
        drawn.colored(self.line_colors(line))
    }

    fn line_colors(&self, line: usize) -> Vec<(Range<usize>, Hsla)> {
        let shown = self.0.borrow();
        let colors = shown.as_ref().map(|coloring| coloring.colors.borrow());
        colors.map_or_else(Vec::new, |colors| colors.line(line).map(in_color).collect())
    }

    /// The panel shows another file, or none.
    pub(super) fn forget(&self) {
        *self.0.borrow_mut() = None;
    }
}

/// The colors of the code blocks drawn, kept as long as the Markdown they are in
/// ([`TranscriptCache`](super::detail::TranscriptCache)).
#[derive(Default)]
pub(super) struct BlockColors {
    hasher: RandomState,
    /// By the length of the code, and the hash of it and its language: its colors, and the frame it was last drawn in.
    blocks: RefCell<HashMap<(usize, u64), (Coloring, u64)>>,
    frame: Cell<u64>,
}

impl BlockColors {
    /// The colors read so far of `text`, a code block's as it is drawn, in the language `lang` it is said to be in.
    pub(super) fn draw(&self, lang: &str, text: &SharedString, cx: &Context<Root>) -> Vec<(Range<usize>, Hsla)> {
        let mut blocks = self.blocks.borrow_mut();
        let key = (text.len(), self.hasher.hash_one((lang, text.as_ref())));
        let frame = self.frame.get();
        if !blocks.contains_key(&key) {
            let coloring = written_on(&mut blocks, lang, text)
                .unwrap_or_else(|| Coloring::new(Colors::new(Language::Named(lang.to_owned()), text.clone())));
            blocks.insert(key, (coloring, frame));
        }
        let Some((coloring, drawn)) = blocks.get_mut(&key) else {
            return Vec::new();
        };
        *drawn = frame;
        coloring.go_on(text, Root::code_read, cx);
        coloring.colors.borrow().all().map(in_color).collect()
    }

    /// Forgets the blocks last drawn before the frame `kept_from`; the next one is `frame`.
    pub(super) fn sweep(&self, kept_from: u64, frame: u64) {
        self.blocks.borrow_mut().retain(|_, (_, drawn)| *drawn >= kept_from);
        self.frame.set(frame);
    }
}

/// The colors of the block `text` was until more of it was written.
fn written_on(
    blocks: &mut HashMap<(usize, u64), (Coloring, u64)>,
    lang: &str,
    text: &SharedString,
) -> Option<Coloring> {
    let before = blocks
        .iter()
        .filter(|(_, (coloring, _))| {
            let colors = coloring.colors.borrow();
            !colors.text().is_empty()
                && text.starts_with(colors.text().as_ref())
                && matches!(colors.language(), Language::Named(name) if name == lang)
        })
        .max_by_key(|((len, _), _)| *len)
        .map(|(key, _)| *key)?;
    if blocks.get(&before)?.0.reading.get() {
        // Taken as it reads: begun anew each time more is written, a reading would never end.
        return blocks.remove(&before).map(|(coloring, _)| coloring);
    }
    let colors = blocks.get(&before)?.0.colors.borrow().clone();
    Some(Coloring::new(colors))
}

impl Root {
    /// More of a code block is read. The conversation is not drawn again for what [`Root`] is.
    fn code_read(&mut self, cx: &mut Context<Self>) {
        self.parts.conversation.update(cx, |_, cx| cx.notify());
        cx.notify();
    }
}
