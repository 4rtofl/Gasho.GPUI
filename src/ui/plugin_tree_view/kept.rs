// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a view keeps of its tree's nodes from one drawing to the next, each by its node ([`Tree::state_key`]): their
//! fields, how far they are scrolled, what was read of their texts, their images. A drawing holds it ([`Drawing`]), also
//! where rows are made as they come into view, while the view itself is being drawn.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::markdown::{self, Block, Html};
use gasho_gpui::plugin_tree::{NodeId, Part, Press, SessionRef, Tree};
use gasho_gpui::unified_diff;
use gpui::{
    App, Entity, FocusHandle, Focusable, Pixels, RenderImage, ScrollHandle, Subscription, Task, Window, point, px,
};
use web_time::Instant;

use super::super::MediaEntry;
use super::super::anim::Slots;
use super::super::conversation_pick::TextPicks;
use super::super::input::TextInput;
use super::super::tab_stops::Stops;
use super::super::terminal;
use super::board::{Carried, Pulled};
use super::layout::{Placed, WHOLE, near_end};
use super::long::Heights;
use super::talk::Talk;
use super::windows::Pick;
use super::{Act, OnAct, field_stop, markdown_key};

/// The most scrollers whose places are kept once their nodes are gone.
const MOST_SCROLLS: usize = 500;

/// The most rows whose heights are kept once their nodes are gone.
const MOST_ROWS: usize = 20_000;

/// How many drawings, with nothing more on its way, a scroller that comes back waits to be as high as it was: what was
/// read last, and what was measured with it, is laid out in the ones after it.
const SETTLES: u8 = 3;

/// A scroller that is shown again, until it is back where it was left. What is in it may be lower at first (a Markdown not
/// read yet, an image on its way), and GPUI then has it scrolled no further than to the end of that.
struct Returning {
    /// The node it is of; none: it scrolls the whole view.
    of: Option<String>,
    scroll: ScrollHandle,
    to: Pixels,
    /// Where it was as it was drawn last.
    at: Option<Pixels>,
    /// How many times it was drawn since with nothing on its way.
    settled: u8,
}

impl Returning {
    /// Whether the person, or what has the keys, scrolled it since: else it is where it was, or at its end.
    fn is_moved(&self) -> bool {
        let now = self.scroll.offset().y;
        self.at.is_some_and(|at| at != now) && now != -self.scroll.max_offset().y
    }

    fn goes_back(&self) {
        self.scroll.set_offset(point(self.scroll.offset().x, self.to));
    }
}

/// The list open in a view: a select's options, a menu's items.
pub(in crate::ui) struct Open {
    /// The node it is of, and which of its lists, where it has more than one.
    pub(super) key: String,
    pub(super) part: &'static str,
    /// The choice the keys are at.
    pub(super) at: Option<usize>,
    pub(super) scroll: ScrollHandle,
}

impl Open {
    pub(in crate::ui) fn new(key: &str, part: &'static str, at: Option<usize>) -> Self {
        let open = Self {
            key: key.to_owned(),
            part,
            at: None,
            scroll: ScrollHandle::new(),
        };
        if let Some(at) = at {
            open.scroll.scroll_to_item(at);
        }
        Self { at, ..open }
    }

    /// What the node it is of is kept by.
    pub(in crate::ui) fn key(&self) -> &str {
        &self.key
    }

    /// Whether it is the list `part` of the node kept by `key`.
    pub(super) fn is(&self, key: &str, part: &str) -> bool {
        self.key == key && self.part == part
    }

    /// The keys are at the choice `at` now, scrolled into view with `reveal`.
    pub(in crate::ui) fn move_to(&mut self, at: usize, reveal: bool) {
        self.at = Some(at);
        if reveal {
            self.scroll.scroll_to_item(at);
        }
    }
}

/// A terminal in a view, in the folder of a session.
#[derive(Clone)]
pub(in crate::ui) struct Shell {
    pub(in crate::ui) session: SessionRef,
    pub(in crate::ui) panel: Entity<terminal::Panel>,
    pub(in crate::ui) focus: FocusHandle,
    /// Hears its shell end.
    pub(in crate::ui) _said: Rc<Subscription>,
}

/// The Markdown of a node, read off the window's thread: a comment of 65,536 letters can take seconds.
struct Markdown {
    /// The text it is read of.
    of: String,
    /// None while it is being read.
    read: Option<Rc<[Block]>>,
    /// What tells the view once it is.
    _reading: Option<Task<()>>,
}

/// The images and the links that are in the place of others in the text of a Markdown, by the URLs of those.
pub(super) type InPlace = (Vec<(String, String)>, Vec<(String, Press)>);

/// A Markdown with others in the place of its images and links.
struct Placing {
    /// What it is made of.
    of: Rc<[Block]>,
    by: InPlace,
    blocks: Rc<[Block]>,
}

/// What [`Kept::in_place`] has a link lead to that does something else: with its place among those.
const LINK: &str = "https://gasho.invalid/press/";

/// Which of the links that do something else the one to `href` is ([`Kept::in_place`]).
pub(super) fn link_of(href: &str) -> Option<usize> {
    href.strip_prefix(LINK)?.parse().ok()
}

/// The key of a node, and which of its Markdowns: the node's own is the one of no name, a conversation's are its messages'.
pub(in crate::ui) type MarkdownKey = (String, String);

/// A Markdown still being read.
type Reading = Pin<Box<dyn Future<Output = Vec<Block>>>>;

/// What was read of the texts of nodes, by the node, each with the text it is of.
type ReadTexts<T> = RefCell<HashMap<String, (String, Rc<T>)>>;

#[derive(Default)]
pub(in crate::ui) struct Kept {
    /// The focus of its controls.
    pub(in crate::ui) stops: Rc<Stops>,
    pub(in crate::ui) inputs: RefCell<HashMap<String, Entity<TextInput>>>,
    /// What scrolls the view in its place.
    pub(in crate::ui) scroll: RefCell<ScrollHandle>,
    /// The scrollers in it: by their node, and which of the node's.
    scrolls: RefCell<HashMap<(String, usize), ScrollHandle>>,
    /// Those that are shown again and are not back where they were left yet.
    returning: RefCell<Vec<Returning>>,
    /// The columns of its boards that scroll their cards: by the board's node, and the column.
    columns: RefCell<HashMap<(String, String), ScrollHandle>>,
    /// How its place holds it, and how wide it was laid out last.
    pub(in crate::ui) placed: Cell<Placed>,
    /// How high its place is, for a split that goes to the edges of that to be no less.
    pub(in crate::ui) least: Cell<Pixels>,
    pub(in crate::ui) width: Cell<Option<Pixels>>,
    /// Whether each of its splits has no room for its parts side by side.
    pub(super) splits: RefCell<HashMap<String, bool>>,
    /// How far those of its scrollers that follow their end went as they were laid out last.
    pub(super) ends: RefCell<HashMap<String, Pixels>>,
    /// Why what was done last to a node of it failed, by the node.
    pub(in crate::ui) failures: RefCell<HashMap<String, String>>,
    /// Why its fields may not be sent, as the app found, by the field.
    pub(in crate::ui) problems: RefCell<HashMap<String, String>>,
    heights: RefCell<HashMap<String, Rc<RefCell<Heights>>>>,
    /// The Markdowns in it: by their node, and which of the node's.
    markdowns: RefCell<HashMap<MarkdownKey, Markdown>>,
    placings: RefCell<HashMap<String, Placing>>,
    /// Until when the drawing going on waits for its Markdowns to be read, once it has one to wait for.
    pub(in crate::ui) waits_until: Cell<Option<Instant>>,
    /// No Markdown is read in time.
    #[cfg(test)]
    pub(in crate::ui) slow: Cell<bool>,
    diffs: ReadTexts<[unified_diff::File]>,
    widths: RefCell<HashMap<String, Rc<[f32]>>>,
    /// The [`Drawing::scale`](super::Drawing::scale) it was drawn at last.
    scale: Cell<f32>,
    /// The images it shows, by their `src`.
    pub(in crate::ui) images: RefCell<HashMap<String, MediaEntry>>,
    /// What is picked of its texts with the mouse.
    pub(in crate::ui) picks: TextPicks,
    /// The code copied last, by its key, while its button says so.
    pub(in crate::ui) copied: RefCell<Option<String>>,
    pub(in crate::ui) open: RefCell<Option<Open>>,
    /// The popovers open in it, by their nodes: one opened in another after that.
    pub(in crate::ui) popovers: RefCell<Vec<String>>,
    /// The list of the picker open.
    pub(in crate::ui) pick: RefCell<Option<Pick>>,
    /// The node of its dialog, while that shows over the app.
    pub(in crate::ui) dialog: RefCell<Option<String>>,
    /// When a time drawn in that says something else next.
    pub(in crate::ui) next_in_dialog: Cell<Option<f64>>,
    /// Its terminals, by their nodes.
    pub(in crate::ui) shells: RefCell<HashMap<String, Shell>>,
    /// The conversation it shows.
    pub(in crate::ui) talk: RefCell<Option<Talk>>,
    /// The card carried on a board of it.
    pub(in crate::ui) carried: RefCell<Option<Carried>>,
    /// The edge of a column dragged on a board of it.
    pub(in crate::ui) pulled: RefCell<Option<Pulled>>,
    /// When a time drawn says something else next (ms since the epoch).
    pub(in crate::ui) next: Cell<Option<f64>>,
    /// Its parts that move, which a layer over it draws.
    pub(in crate::ui) moving: Slots,
    /// How many rows were made as they came into view, in the last drawing.
    #[cfg(test)]
    pub(in crate::ui) made: Cell<usize>,
}

/// The images `part` shows by their `src`, but those written in its text.
fn images_of(part: &Part) -> Vec<&str> {
    match part {
        Part::Image { src, .. } => vec![src],
        Part::Badge { image, .. } | Part::Disclosure { image, .. } => image.as_deref().into_iter().collect(),
        Part::Picker(picker) => (picker.options.iter())
            .filter_map(|option| option.image.as_deref())
            .collect(),
        Part::Markdown { images, .. } => images.iter().map(|(_, to)| to.as_str()).collect(),
        _ => Vec::new(),
    }
}

impl Kept {
    /// `tree` is drawn from now on: what was kept of a node that is gone goes. The images nothing in it shows are given
    /// back, for the window to free them.
    pub(in crate::ui) fn follow(&self, tree: &Tree) -> Vec<Arc<RenderImage>> {
        let there = |key: &str| tree.node_of(key).is_some();
        // One scrolled comes back as it was left, in a tree of revision 2.
        if tree.revision < 2 || self.scrolls.borrow().len() > MOST_SCROLLS {
            self.scrolls.borrow_mut().retain(|(key, _), _| there(key));
            self.ends.borrow_mut().retain(|key, _| there(key));
        }
        if self.columns.borrow().len() > MOST_SCROLLS {
            self.columns.borrow_mut().retain(|(key, _), _| there(key));
        }
        self.pulled.borrow_mut().take_if(|pulled| !there(&pulled.board));
        self.follow_ends(tree);
        // What makes it as high as it was comes back with it.
        if tree.revision < 2 || self.splits.borrow().len() > MOST_SCROLLS {
            self.splits.borrow_mut().retain(|key, _| there(key));
        }
        let rows: usize = (self.heights.borrow().values())
            .map(|heights| heights.borrow().count())
            .sum();
        if tree.revision < 2 || rows > MOST_ROWS {
            self.heights.borrow_mut().retain(|key, _| there(key));
        }
        if rows > MOST_ROWS {
            for heights in self.heights.borrow().values() {
                heights.borrow_mut().retain(there);
            }
        }
        self.failures.borrow_mut().retain(|key, _| there(key));
        self.problems.borrow_mut().retain(|key, _| there(key));
        self.placings.borrow_mut().retain(|key, _| there(key));
        self.markdowns.borrow_mut().retain(|(key, _), _| there(key));
        self.diffs.borrow_mut().retain(|key, _| there(key));
        self.widths.borrow_mut().clear();
        let part = |key: &str| tree.node_of(key).map(|id| &tree.nodes[id].part);
        (self.popovers.borrow_mut()).retain(|key| matches!(part(key), Some(Part::Popover { disabled: false, .. })));
        (self.pick.borrow_mut())
            .take_if(|pick| !matches!(part(&pick.key), Some(Part::Picker(picker)) if !picker.disabled));
        let mut open = self.open.borrow_mut();
        let choices = (open.as_ref())
            .and_then(|open| tree.node_of(&open.key))
            .map(|id| match &tree.nodes[id].part {
                Part::Select { options, .. } => options.len(),
                Part::Menu {
                    entries,
                    disabled: false,
                    ..
                } => entries.len(),
                // Its lists are the session's, whatever its part draws.
                Part::MessageInput { pickers: true, .. } => usize::MAX,
                _ => 0,
            });
        if let Some(open) = open.as_mut() {
            open.at = open.at.filter(|&at| choices.is_some_and(|count| at < count));
        }
        if choices.is_none_or(|count| count == 0) {
            *open = None;
        }
        let mut images = self.images.borrow_mut();
        if images.is_empty() {
            return Vec::new();
        }
        let named: HashSet<&str> = tree.nodes.iter().flat_map(|node| images_of(&node.part)).collect();
        // The texts are long: looked through for those alone that nothing names.
        let written = |src: &str| {
            tree.nodes.iter().enumerate().any(|(id, node)| match &node.part {
                // Written otherwise there, as with `&amp;`, it is told once the text is read.
                Part::Markdown { text, .. } => {
                    text.contains(src)
                        || (self
                            .markdowns
                            .borrow()
                            .get(&(tree.state_key(id).to_owned(), String::new())))
                        .filter(|markdown| markdown.of == *text)
                        .and_then(|markdown| markdown.read.as_ref())
                        .is_some_and(|blocks| markdown::shows_image(blocks, src))
                }
                _ => false,
            })
        };
        let mut gone = Vec::new();
        images.retain(|src, entry| {
            let shown = named.contains(src.as_str()) || written(src);
            if let (false, MediaEntry::Loaded(image)) = (shown, &*entry) {
                gone.push(image.clone());
            }
            shown
        });
        gone
    }

    /// `tree` takes the place of `before`: the scrollers that are shown again go back to where they were left, once what is
    /// in them is as high as that.
    pub(in crate::ui) fn return_scrolls(&self, before: Option<&Tree>, tree: &Tree) {
        self.leave(|of| of.is_some_and(|key| tree.node_of(key).is_none()));
        let returns =
            |key: &str| tree.node_of(key).is_some() && before.is_some_and(|before| before.node_of(key).is_none());
        for ((key, _), scroll) in self.scrolls.borrow().iter().filter(|((key, _), _)| returns(key)) {
            let follows = (tree.node_of(key))
                .is_some_and(|id| matches!(tree.nodes[id].part, Part::Scroll { follow_end: true, .. }));
            // One at the end it follows goes to the one there is now.
            let at_end = follows && self.ends.borrow().get(key).is_some_and(|&max| near_end(max, scroll));
            if !at_end {
                self.returns(Some(key), scroll, scroll.offset().y);
            }
        }
        for ((key, _), scroll) in self.columns.borrow().iter().filter(|((key, _), _)| returns(key)) {
            self.returns(Some(key), scroll, scroll.offset().y);
        }
    }

    /// `scroll`, of the node kept by `of` or of the whole view, is shown again, and was left at `to`.
    pub(in crate::ui) fn returns(&self, of: Option<&str>, scroll: &ScrollHandle, to: Pixels) {
        if to < px(0.) {
            self.returning.borrow_mut().push(Returning {
                of: of.map(str::to_owned),
                scroll: scroll.clone(),
                to,
                at: None,
                settled: 0,
            });
        }
    }

    /// Those of what is `gone` are left again: at where they were going, if they did not get there.
    pub(in crate::ui) fn leave(&self, gone: impl Fn(Option<&str>) -> bool) {
        self.returning.borrow_mut().retain(|returning| {
            let gone = gone(returning.of.as_deref());
            if gone && !returning.is_moved() {
                returning.goes_back();
            }
            !gone
        });
    }

    pub(super) fn is_returning(&self, key: &str) -> bool {
        (self.returning.borrow().iter()).any(|returning| returning.of.as_deref() == Some(key))
    }

    /// The view was laid out: those that can go back to where they were left do. Whether it is to be drawn again, there or
    /// to see whether they can by then.
    pub(in crate::ui) fn settle(&self) -> bool {
        let mut returning = self.returning.borrow_mut();
        if returning.is_empty() {
            return false;
        }
        let waits = (self.markdowns.borrow().values()).any(|markdown| markdown.read.is_none())
            || (self.images.borrow().values()).any(|image| matches!(image, MediaEntry::Loading(_)));
        let mut again = false;
        returning.retain_mut(|returning| {
            if returning.is_moved() {
                return false;
            }
            let now = returning.scroll.offset().y;
            if returning.scroll.max_offset().y >= -returning.to {
                if now != returning.to {
                    returning.goes_back();
                    again = true;
                }
                return false;
            }
            returning.at = Some(now);
            if waits {
                returning.settled = 0;
                return true;
            }
            returning.settled += 1;
            again = true;
            returning.settled < SETTLES
        });
        again
    }

    /// What scrolls the `which`th scroller of the node kept by `key`.
    pub(in crate::ui) fn scroll_of(&self, key: &str, which: usize) -> ScrollHandle {
        let mut scrolls = self.scrolls.borrow_mut();
        scrolls.entry((key.to_owned(), which)).or_default().clone()
    }

    /// What scrolls the cards of the column `column` of the board kept by `key`.
    pub(in crate::ui) fn column_scroll(&self, key: &str, column: &str) -> ScrollHandle {
        let mut columns = self.columns.borrow_mut();
        (columns.entry((key.to_owned(), column.to_owned())).or_default()).clone()
    }

    /// What scrolls the node `id` up and down, the innermost first.
    pub(in crate::ui) fn scrolls_around(&self, tree: &Tree, id: NodeId) -> Vec<ScrollHandle> {
        let mut child = id;
        let mut scrolls = Vec::new();
        for at in tree.holding(id) {
            if matches!(tree.nodes[at].part, Part::Popover { .. } | Part::Dialog { .. }) {
                // It is over what holds it.
                scrolls.push(self.scroll_of(tree.state_key(at), WHOLE));
                return scrolls;
            }
            if let Part::Board { columns, .. } = &tree.nodes[at].part
                && self.is_tall(tree, at)
                && let Some(column) = columns.iter().find(|column| column.cards.contains(&child))
            {
                scrolls.push(self.column_scroll(tree.state_key(at), &column.id));
            }
            if let Some(which) = self.scrolls(tree, at, child) {
                scrolls.push(self.scroll_of(tree.state_key(at), which));
            }
            child = at;
        }
        scrolls.push(self.scroll.borrow().clone());
        scrolls
    }

    pub(super) fn heights_of(&self, key: &str) -> Rc<RefCell<Heights>> {
        self.heights.borrow_mut().entry(key.to_owned()).or_default().clone()
    }

    /// `text`, the Markdown `key`, read: once for as long as it is the same. As it is written while
    /// it is being read, which `act` is told the end of.
    pub(super) fn blocks_of(&self, key: MarkdownKey, text: &str, act: &OnAct, cx: &App) -> Rc<[Block]> {
        if let Some(markdown) = self.markdowns.borrow().get(&key) {
            match &markdown.read {
                Some(blocks) if markdown.of == text => return blocks.clone(),
                Some(_) => {}
                // One text at a time: another given meanwhile is read once this one, then let go of, is.
                None => return markdown::as_written(text).into(),
            }
        }
        let (read, reading) = match self.read_soon(text, cx) {
            Ok(blocks) => (Some(Rc::from(blocks)), None),
            Err(rest) => {
                let (act, key) = (act.clone(), key.clone());
                let reading = cx.spawn(async move |cx| {
                    let blocks = rest.await;
                    cx.update(|cx| act(Act::MarkdownRead(key, blocks), cx));
                });
                (None, Some(reading))
            }
        };
        let blocks = read.clone().unwrap_or_else(|| markdown::as_written(text).into());
        let markdown = Markdown {
            of: text.to_owned(),
            read,
            _reading: reading,
        };
        self.markdowns.borrow_mut().insert(key, markdown);
        blocks
    }

    /// The task of the Markdown `key` whose box is at `mark` is checked, or not, in its text: `now`.
    pub(in crate::ui) fn task_checked(&self, key: &MarkdownKey, mark: usize, checked: bool, now: &str) {
        if let Some(markdown) = self.markdowns.borrow_mut().get_mut(key)
            && let Some(blocks) = &markdown.read
        {
            markdown.read = Some(markdown::with_task(blocks, mark, checked).into());
            markdown.of = now.to_owned();
        }
    }

    /// Which of the tasks of the Markdown `key` the one whose box is at `mark` is, in the order they are written.
    pub(in crate::ui) fn task_at(&self, key: &MarkdownKey, mark: usize) -> Option<usize> {
        let markdowns = self.markdowns.borrow();
        let blocks = markdowns.get(key)?.read.as_ref()?;
        markdown::task_marks(blocks).binary_search(&mark).ok()
    }

    /// `blocks`, the Markdown of the node kept by `key`, with `by` in the place of its images and links: a link that does
    /// something else leads to its place among those ([`link_of`]).
    pub(super) fn in_place(&self, key: &str, blocks: &Rc<[Block]>, by: &InPlace) -> Rc<[Block]> {
        if let Some(placing) = self.placings.borrow().get(key)
            && Rc::ptr_eq(&placing.of, blocks)
            && placing.by == *by
        {
            return placing.blocks.clone();
        }
        let (images, links) = by;
        // The last of those by one URL is it, as in a `Map` of them.
        let images: HashMap<String, &String> = (images.iter()).map(|(url, to)| (markdown::same_url(url), to)).collect();
        let links: HashMap<String, usize> = (links.iter().enumerate())
            .map(|(i, (url, _))| (markdown::same_url(url), i))
            .collect();
        let placed: Rc<[Block]> = markdown::in_place(
            blocks,
            &|url| images.get(&markdown::same_url(url)).map(|to| (*to).clone()),
            &|url| links.get(&markdown::same_url(url)).map(|i| format!("{LINK}{i}")),
        )
        .into();
        let placing = Placing {
            of: blocks.clone(),
            by: by.clone(),
            blocks: placed.clone(),
        };
        self.placings.borrow_mut().insert(key.to_owned(), placing);
        placed
    }

    /// The Markdown `key`, which was being read, is `blocks`.
    pub(in crate::ui) fn markdown_read(&self, key: &MarkdownKey, blocks: Vec<Block>) {
        if let Some(markdown) = self.markdowns.borrow_mut().get_mut(key) {
            markdown.read = Some(blocks.into());
        }
    }

    /// The Markdown `text`, if it is read within what is left of the time this drawing waits: 10 ms for all of its texts.
    #[cfg(not(target_family = "wasm"))]
    fn read_soon(&self, text: &str, cx: &App) -> Result<Vec<Block>, Reading> {
        #[cfg(test)]
        if !self.slow.get() {
            return Ok(markdown::parse(text, Html::Skip));
        }
        let of = text.to_owned();
        let reading = cx
            .background_executor()
            .spawn(async move { markdown::parse(&of, Html::Skip) });
        if cfg!(test) {
            return Err(Box::pin(reading));
        }
        let now = Instant::now();
        let until = (self.waits_until.get()).unwrap_or(now + std::time::Duration::from_millis(10));
        self.waits_until.set(Some(until));
        cx.foreground_executor()
            .block_with_timeout(until.saturating_duration_since(now), reading)
            .map_err(|rest| Box::pin(rest) as Reading)
    }

    /// A page has one thread, the window's.
    #[cfg(target_family = "wasm")]
    fn read_soon(&self, text: &str, _: &App) -> Result<Vec<Block>, Reading> {
        Ok(markdown::parse(text, Html::Skip))
    }

    pub(super) fn diff_of(&self, key: &str, text: &str) -> Rc<[unified_diff::File]> {
        read(&self.diffs, key, text, || unified_diff::read(text).into())
    }

    /// Its texts are drawn at `scale` from now on: at another than before, what was measured of them is measured anew.
    pub(in crate::ui) fn read_at(&self, scale: f32) {
        if self.scale.replace(scale) == scale {
            return;
        }
        self.widths.borrow_mut().clear();
        if let Some(talk) = self.talk.borrow().as_ref() {
            talk.remeasure();
        }
    }

    /// How wide the columns of the table kept by `key` are: told once for a tree, and a size of its texts.
    pub(super) fn widths_of(&self, key: &str, tell: impl FnOnce() -> Vec<f32>) -> Rc<[f32]> {
        let mut widths = self.widths.borrow_mut();
        widths.entry(key.to_owned()).or_insert_with(|| tell().into()).clone()
    }

    /// The node of `tree` whose control has the focus, and where that is drawn.
    pub(in crate::ui) fn focused(&self, tree: &Tree, window: &Window, cx: &App) -> Option<NodeId> {
        let field = (self.inputs.borrow().iter())
            .find(|(_, input)| input.read(cx).focus_handle(cx).is_focused(window))
            .map(|(key, _)| field_stop(key));
        let stop = field.or_else(|| self.stops.focused_id(window))?;
        node_of_stop(tree, &stop)
    }
}

/// `text` as `parse` reads it, kept in `kept` by `key`.
fn read<T: ?Sized>(kept: &ReadTexts<T>, key: &str, text: &str, parse: impl FnOnce() -> Rc<T>) -> Rc<T> {
    let mut kept = kept.borrow_mut();
    if let Some((of, read)) = kept.get(key)
        && of == text
    {
        return read.clone();
    }
    let read = parse();
    kept.insert(key.to_owned(), (text.to_owned(), read.clone()));
    read
}

/// The node of the control `stop`: `{what}-{its key}`, or one of a Markdown's, whose names go on after its key.
fn node_of_stop(tree: &Tree, stop: &str) -> Option<NodeId> {
    let named = stop.split_once('-').and_then(|(_, key)| tree.node_of(key));
    named.or_else(|| {
        let start = stop.find(&markdown_key(""))? + markdown_key("").len();
        let rest = &stop[start..];
        let ends = rest.match_indices('-').map(|(at, _)| at).chain([rest.len()]);
        ends.collect::<Vec<_>>()
            .into_iter()
            .rev()
            .find_map(|end| tree.node_of(&rest[..end]))
    })
}
