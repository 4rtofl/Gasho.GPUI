// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! code-highlight (4rtofl/Gasho.Epic#1274): a code in the files panel and in the conversation, its comments, its
//! strings, its keywords and so on each in a color. A code is drawn at once in one color; it is read away from the
//! screens from its top, and what shows it is drawn again once the lines in view have their colors.

use std::cell::{Cell, LazyCell, RefCell};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::rc::{Rc, Weak};

use gpui::{App, Context, Hsla, Priority, SharedString, Task};

use super::Root;
use super::desktop_notices::ON_WEB;
use super::fonts::LineColors;
use super::pick_text::PickText;
use super::theme::{
    CODE_COMMENT, CODE_CONSTANT, CODE_DELETED, CODE_FUNCTION, CODE_INSERTED, CODE_KEYWORD, CODE_STRING, CODE_TAG,
    CODE_TYPE,
};
use parse::{Colors, Kind, Language, Step};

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

/// A code with its colors.
struct Coloring {
    colors: RefCell<Colors>,
    /// The first of its lines painted since what shows it was last told to be drawn again, and the line after the last of
    /// them: it can be in view in two places, one of which is drawn without the other.
    in_view: Cell<(usize, usize)>,
    /// A step of it is being read.
    reading: Cell<bool>,
}

/// The lines in view while none is.
const NONE_IN_VIEW: (usize, usize) = (usize::MAX, 0);

impl Coloring {
    fn new(colors: Colors) -> Rc<Self> {
        Rc::new(Self {
            colors: RefCell::new(colors),
            in_view: Cell::new(NONE_IN_VIEW),
            reading: Cell::default(),
        })
    }

    /// The colors of its lines `in_view`.
    fn colors_in_view(&self) -> Vec<Vec<(Range<usize>, Kind)>> {
        let (first, end) = self.in_view.get();
        let colors = self.colors.borrow();
        (first..end).map(|line| colors.line(line).collect()).collect()
    }
}

/// How many codes are read at a time, for each in view not to wait for the others.
const AT_A_TIME: usize = 4;

/// Reads the codes drawn a step at a time: first the lines in view of that painted last, so that what is in view does not
/// wait for what was scrolled past.
#[derive(Default)]
struct Reading {
    /// Those left to read, that painted last at the end.
    left: Rc<RefCell<Vec<Weak<Coloring>>>>,
    /// Read them; they end with this.
    tasks: RefCell<Vec<Task<()>>>,
}

impl Reading {
    /// `text`, that of `code`, is drawn: reads what is left of it, telling `drawn_again` of the lines in view as they are.
    /// Where the codes `wait`, each is read once it is painted, one at a time.
    fn draw(
        &self,
        code: &Rc<Coloring>,
        text: &SharedString,
        wait: bool,
        drawn_again: fn(&mut Root, &mut Context<Root>),
        cx: &Context<Root>,
    ) {
        code.colors.borrow_mut().set_text(text.clone());
        if code.colors.borrow().is_read() {
            return;
        }
        if !wait {
            let (mut left, code) = (self.left.borrow_mut(), Rc::downgrade(code));
            if !left.iter().any(|one| one.ptr_eq(&code)) {
                left.push(code);
            }
        }
        let mut tasks = self.tasks.borrow_mut();
        tasks.retain(|task| !task.is_ready());
        let at_a_time = if wait { 1 } else { AT_A_TIME };
        for _ in tasks.len()..at_a_time {
            let left = self.left.clone();
            // It starts once this frame is painted, which may leave it some.
            tasks.push(cx.spawn(async move |root, cx| {
                while let Some((code, step)) = next_step(&left) {
                    code.reading.set(true);
                    let read = cx
                        .background_executor()
                        .spawn_with_priority(Priority::Low, async move { step.run() })
                        .await;
                    code.reading.set(false);
                    let lines = read.lines();
                    let changed = code.colors.borrow_mut().take(read);
                    let (first, end) = code.in_view.get();
                    if changed && lines.start < end && first < lines.end {
                        code.in_view.set(NONE_IN_VIEW);
                        if root.update(cx, drawn_again).is_err() {
                            return;
                        }
                    }
                }
            }));
        }
    }

    /// The colors of the lines of a text of `code` drawn, the first of which is its line `first` (from 0).
    fn lines_from(&self, code: &Rc<Coloring>, first: usize) -> LineColors {
        let (left, code) = (self.left.clone(), code.clone());
        Rc::new(move |line: usize| {
            let line = first + line;
            let (start, end) = code.in_view.get();
            code.in_view.set((start.min(line), end.max(line + 1)));
            let colors = code.colors.borrow();
            if !colors.is_read() {
                let (mut left, code) = (left.borrow_mut(), Rc::downgrade(&code));
                if !left.last().is_some_and(|last| last.ptr_eq(&code)) {
                    left.retain(|one| !one.ptr_eq(&code));
                    left.push(code);
                }
            }
            colors.line(line).map(in_color).collect()
        })
    }

    /// Fast path for a code block whose colors are already completely read: skips queue tracking and `in_view` updates.
    fn read_lines_from(code: &Rc<Coloring>, first: usize) -> LineColors {
        let code = code.clone();
        Rc::new(move |line: usize| code.colors.borrow().line(first + line).map(in_color).collect())
    }

    /// None of its `codes` is drawn now: those left are read on once they are again.
    fn stop(&self, codes: &[Rc<Coloring>]) {
        self.tasks.borrow_mut().clear();
        self.left.borrow_mut().clear();
        codes.iter().for_each(|code| code.reading.set(false));
    }
}

/// The next step of one of the codes `left`, from which those read or no longer kept are taken: of those with no step
/// being read, the last with lines in view to read, or else the last.
fn next_step(left: &RefCell<Vec<Weak<Coloring>>>) -> Option<(Rc<Coloring>, Step)> {
    let mut codes: Vec<_> = left.borrow().iter().filter_map(Weak::upgrade).collect();
    codes.retain(|code| !code.colors.borrow().is_read());
    *left.borrow_mut() = codes.iter().map(Rc::downgrade).collect();
    codes.retain(|code| !code.reading.get());
    let in_view = |code: &&Rc<Coloring>| code.in_view.get().1 > code.colors.borrow().lines_read();
    let code = codes.iter().rev().find(in_view).or(codes.last())?;
    let step = code.colors.borrow().next_step()?;
    Some((code.clone(), step))
}

/// How many files keep their colors, for the one shown again to have them at once.
const KEPT_FILES: usize = 4;

/// The colors of the files the files panel shows as text, and those of the code blocks of every session.
#[derive(Default)]
pub(super) struct FileColors {
    /// The one drawn last first.
    files: RefCell<Vec<Rc<Coloring>>>,
    reading: Reading,
    pub(super) blocks: Rc<BlockColors>,
}

impl FileColors {
    /// `text`, of the file at `path`, is drawn. Read again after a change, its lines that are as before keep their colors.
    pub(super) fn draw(&self, path: &str, text: &SharedString, cx: &Context<Root>) {
        let mut files = self.files.borrow_mut();
        let of_path =
            |coloring: &Rc<Coloring>| matches!(coloring.colors.borrow().language(), Language::OfFile(p) if p == path);
        let at = files.iter().position(of_path).unwrap_or_else(|| {
            let colors = Colors::new(Language::OfFile(path.to_owned()), text.clone());
            files.insert(0, Coloring::new(colors));
            files.truncate(KEPT_FILES);
            0
        });
        files[..=at].rotate_right(1);
        let drawn_again = |root: &mut Root, cx: &mut Context<Root>| App::notify(cx, root.dock.entity_id());
        self.reading.draw(&files[0], text, false, drawn_again, cx);
    }

    /// The lines of the text drawn from its line `first` (from 0) on, `drawn`, in their colors.
    pub(super) fn lines_from(&self, first: usize, drawn: PickText) -> PickText {
        match self.files.borrow().first() {
            Some(coloring) => drawn.colored(self.reading.lines_from(coloring, first)),
            None => drawn,
        }
    }

    /// The panel shows another file, or none.
    pub(super) fn pause(&self) {
        self.reading.stop(&self.files.borrow());
    }
}

/// How many bytes of the code blocks not drawn keep their colors, for those shown again to have them at once.
const KEPT_BLOCKS: usize = 1024 * 1024;

/// How many bytes of the blocks drawn last are compared line by line with one not drawn before.
const COMPARED_BY_LINE: usize = 64 * 1024;

/// The colors of the code blocks drawn ([`TranscriptCache`](super::detail::TranscriptCache)), and of those drawn last
/// before them.
pub(super) struct BlockColors {
    /// Whether those out of view, which are drawn with the rest of a conversation, wait to be read until they are in
    /// view.
    wait: bool,
    reading: Reading,
    hasher: RandomState,
    /// By the length of the code, and the hash of it and its language.
    blocks: RefCell<HashMap<(usize, u64), Block>>,
    frame: Cell<u64>,
}

struct Block {
    coloring: Rc<Coloring>,
    /// The frame it was last drawn in.
    drawn: u64,
    /// The last frame it was drawn in with some of it left to read, or the first.
    read_in: u64,
    /// More of it was written: another has its colors.
    went_on: bool,
}

impl Default for BlockColors {
    fn default() -> Self {
        Self {
            // On the web, the first lines read in each language keep the one thread, which draws the screens, for long.
            wait: ON_WEB,
            reading: Reading::default(),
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
        let frame = self.frame.get();
        if let Some(same) = blocks.get_mut(&key) {
            let colors = same.coloring.colors.borrow();
            if colors.is_read() && colors.text() == text {
                drop(colors);
                same.drawn = frame;
                same.went_on = false;
                return Reading::read_lines_from(&same.coloring, 0);
            }
        }
        let (coloring, read_in) = match blocks.remove(&key) {
            Some(same) if same.coloring.colors.borrow().is_read() => (same.coloring, same.read_in),
            // Another of the same code may not be read as far as this one was while it was written: out of view on the
            // web, it is not read at all.
            same => {
                let shown = same.as_ref().map(|same| same.coloring.colors_in_view());
                let coloring = colors_before(&mut blocks, lang, text, same, frame, &self.reading.left);
                // The rest of the window can show them as they were, from gpui's cache.
                if shown.is_some_and(|shown| shown != coloring.colors_in_view()) {
                    cx.spawn(async move |root, cx| root.update(cx, Root::code_read))
                        .detach();
                }
                (coloring, frame)
            }
        };
        self.reading.draw(&coloring, text, self.wait, Root::code_read, cx);
        let colors = self.reading.lines_from(&coloring, 0);
        let block = Block {
            coloring,
            drawn: frame,
            read_in,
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

/// The colors of `text`, a block not drawn before, or not read yet when the `same` was: those of the block it was until
/// more of it was written, or until the fence that closes it was, which the line break before it goes with, and what came
/// of the fence before the rest of it. A blank one has none, and does not tell how a PHP block is to be read yet. Of
/// several, and of those that start with `text`, the ones that go the furthest; with the `same` one, only those that go
/// further than its own.
///
/// Its other lines are in the colors they have in the blocks that are alike for the most part, of which it may be one
/// with a part changed, as in a file read again: in the one drawn last that has each.
fn colors_before(
    blocks: &mut HashMap<(usize, u64), Block>,
    lang: &str,
    text: &SharedString,
    same: Option<Block>,
    frame: u64,
    left: &RefCell<Vec<Weak<Coloring>>>,
) -> Rc<Coloring> {
    // One read further than another goes has no more to be given: its color there may be of a word cut short. Nor is it
    // read anew for what another only has the colors of.
    let own = same.as_ref().map(|same| {
        let colors = same.coloring.colors.borrow();
        (colors.colored_to(text.len()).max(colors.read_to()), colors.read_to())
    });
    let mut furthest: Option<(usize, bool, (usize, u64))> = None;
    let mut others = Vec::new();
    for (key, block) in blocks.iter() {
        // The others were looked at when the same one was drawn last.
        if same.as_ref().is_some_and(|same| block.drawn < same.drawn) {
            continue;
        }
        let colors = block.coloring.colors.borrow();
        if !matches!(colors.language(), Language::Named(name) if name == lang) {
            continue;
        }
        let written = colors.text().trim_end().trim_end_matches(['`', '~']).trim_end();
        let went_on = !written.is_empty() && text.starts_with(written);
        if went_on || colors.text().starts_with(&text[..]) {
            let to = colors.colored_to(written.len().min(text.len()));
            if own.is_none_or(|(own, read)| to > own && colors.read_to() >= read) {
                furthest = furthest.max(Some((to, went_on, *key)));
            }
        }
        let has_color = colors.colored_to(colors.text().len()) > 0;
        if has_color
            && same
                .as_ref()
                .is_none_or(|same| colors.is_read() && block.read_in >= same.drawn)
        {
            others.push((block.drawn, *key, block));
        }
    }
    others.sort_unstable_by_key(|(drawn, key, _)| Reverse((*drawn, *key)));
    let lines = LazyCell::new(|| text.split('\n').collect::<HashSet<_>>());
    let mut by_line = 0;
    let mut alike = Vec::new();
    for (drawn, key, block) in others {
        let colors = block.coloring.colors.borrow();
        let (above, under) = parse::alike(colors.text(), text);
        let mut in_common = above + under;
        if by_line < COMPARED_BY_LINE {
            by_line += colors.text().len();
            let in_both = colors.text().split('\n').filter(|line| lines.contains(line));
            in_common = in_common.max(in_both.map(|line| line.len() + 1).sum());
        }
        if in_common * 2 > text.len().min(colors.text().len()) {
            // One drawn in this frame already is no nearer than those of the last.
            let drawn = drawn.min(frame.saturating_sub(1));
            alike.push((drawn, in_common, key));
        }
    }
    // Those with less in common have hardly a line that is in none of these.
    alike.sort_unstable_by_key(|(drawn, in_common, key)| Reverse((*in_common, *drawn, *key)));
    alike.truncate(4);
    alike.sort_unstable_by_key(|alike| Reverse(*alike));

    let before = furthest.and_then(|(_, went_on, key)| {
        let block = blocks.get_mut(&key)?;
        block.went_on |= went_on;
        let colors = block.coloring.colors.borrow().clone();
        // The one of a text stays the same one, for where else it is drawn.
        if let Some(same) = &same {
            *same.coloring.colors.borrow_mut() = colors;
            return None;
        }
        // One not drawn yet in this frame is taken as it reads: begun anew each time more is written, a reading would
        // never end. A copy is for where it is in view still, as in the side panel.
        let is_taken = went_on && block.drawn < frame && !colors.is_read();
        let copy = Coloring::new(colors);
        if !is_taken {
            return Some(copy);
        }
        copy.in_view.set(block.coloring.in_view.replace(NONE_IN_VIEW));
        if copy.in_view.get() != NONE_IN_VIEW {
            left.borrow_mut().push(Rc::downgrade(&copy));
        }
        Some(std::mem::replace(&mut block.coloring, copy))
    });
    let alike: Vec<_> = (alike.iter())
        .filter_map(|(.., key)| Some(blocks.get(key)?.coloring.clone()))
        .collect();
    let coloring = before
        .or(same.map(|same| same.coloring))
        .or_else(|| Some(Coloring::new(alike.first()?.colors.borrow().clone())))
        .unwrap_or_else(|| Coloring::new(Colors::new(Language::Named(lang.to_owned()), text.clone())));
    let alike: Vec<_> = alike.iter().map(|alike| alike.colors.borrow()).collect();
    let mut colors = coloring.colors.borrow_mut();
    colors.set_text(text.clone());
    if !alike.is_empty() {
        colors.fill(&alike);
    }
    drop(colors);
    coloring
}

impl Root {
    /// More of a code block is read. The conversation is not drawn again for what [`Root`] is.
    fn code_read(&mut self, cx: &mut Context<Self>) {
        self.redraw_conversation(cx);
        cx.notify();
    }
}
