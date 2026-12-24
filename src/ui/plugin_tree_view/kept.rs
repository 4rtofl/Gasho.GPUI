// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a view keeps of its tree's nodes from one drawing to the next, each by its node ([`Tree::state_key`]): their
//! fields, how far they are scrolled, what was read of their texts, their images. A drawing holds it ([`Drawing`]), also
//! where rows are made as they come into view, while the view itself is being drawn.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gasho_gpui::markdown::{self, Block, Html};
use gasho_gpui::plugin_tree::{NodeId, Part, SessionRef, Tree};
use gasho_gpui::unified_diff;
use gpui::{App, Entity, FocusHandle, Focusable, RenderImage, ScrollHandle, Window};

use super::super::MediaEntry;
use super::super::anim::Slots;
use super::super::conversation_pick::TextPicks;
use super::super::input::TextInput;
use super::super::tab_stops::Stops;
use super::super::terminal;
use super::board::Carried;
use super::long::Heights;
use super::talk::Talk;
use super::{field_stop, markdown_key};

/// The list open in a view: a select's options, a menu's items.
pub(in crate::ui) struct Open {
    /// The node it is of.
    pub(super) key: String,
    /// The choice the keys are at.
    pub(super) at: Option<usize>,
    pub(super) scroll: ScrollHandle,
}

impl Open {
    pub(in crate::ui) fn new(key: &str, at: Option<usize>) -> Self {
        let open = Self {
            key: key.to_owned(),
            at: None,
            scroll: ScrollHandle::new(),
        };
        if let Some(at) = at {
            open.scroll.scroll_to_item(at);
        }
        Self { at, ..open }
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
}

/// What was read of the texts of nodes, by the node, each with the text it is of.
type ReadTexts<T> = RefCell<HashMap<String, (String, Rc<T>)>>;

#[derive(Default)]
pub(in crate::ui) struct Kept {
    /// The focus of its controls.
    pub(in crate::ui) stops: Rc<Stops>,
    pub(in crate::ui) inputs: RefCell<HashMap<String, Entity<TextInput>>>,
    /// What scrolls the view in its place.
    pub(in crate::ui) scroll: ScrollHandle,
    /// The scrollers in it: by their node, and which of the node's.
    scrolls: RefCell<HashMap<(String, usize), ScrollHandle>>,
    heights: RefCell<HashMap<String, Rc<RefCell<Heights>>>>,
    blocks: ReadTexts<[Block]>,
    diffs: ReadTexts<[unified_diff::File]>,
    widths: RefCell<HashMap<String, Rc<[f32]>>>,
    /// The images it shows, by their `src`.
    pub(in crate::ui) images: RefCell<HashMap<String, MediaEntry>>,
    /// What is picked of its texts with the mouse.
    pub(in crate::ui) picks: TextPicks,
    /// The code copied last, by its key, while its button says so.
    pub(in crate::ui) copied: RefCell<Option<String>>,
    pub(in crate::ui) open: RefCell<Option<Open>>,
    /// Its terminals, by their nodes.
    pub(in crate::ui) shells: RefCell<HashMap<String, Shell>>,
    /// The conversation it shows.
    pub(in crate::ui) talk: RefCell<Option<Talk>>,
    /// The card carried on a board of it.
    pub(in crate::ui) carried: RefCell<Option<Carried>>,
    /// When a time drawn says something else next (ms since the epoch).
    pub(in crate::ui) next: Cell<Option<f64>>,
    /// Its parts that move, which a layer over it draws.
    pub(in crate::ui) moving: Slots,
    /// How many rows were made as they came into view, in the last drawing.
    #[cfg(test)]
    pub(in crate::ui) made: Cell<usize>,
}

impl Kept {
    /// `tree` is drawn from now on: what was kept of a node that is gone goes. The images nothing in it shows are given
    /// back, for the window to free them.
    pub(in crate::ui) fn follow(&self, tree: &Tree) -> Vec<Arc<RenderImage>> {
        let there = |key: &str| tree.node_of(key).is_some();
        self.scrolls.borrow_mut().retain(|(key, _), _| there(key));
        self.heights.borrow_mut().retain(|key, _| there(key));
        self.blocks.borrow_mut().retain(|key, _| there(key));
        self.diffs.borrow_mut().retain(|key, _| there(key));
        self.widths.borrow_mut().clear();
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
                _ => 0,
            });
        if let Some(open) = open.as_mut() {
            open.at = open.at.filter(|&at| choices.is_some_and(|count| at < count));
        }
        if choices.is_none_or(|count| count == 0) {
            *open = None;
        }
        let shows = |src: &str| {
            tree.nodes.iter().enumerate().any(|(id, node)| match &node.part {
                Part::Image { src: of, .. } => of == src,
                // Written otherwise there, as with `&amp;`, it is read as the text is.
                Part::Markdown(text) => {
                    text.contains(src) || markdown::shows_image(&self.blocks_of(tree.state_key(id), text), src)
                }
                _ => false,
            })
        };
        let mut gone = Vec::new();
        self.images.borrow_mut().retain(|src, entry| {
            let shown = shows(src);
            if let (false, MediaEntry::Loaded(image)) = (shown, &*entry) {
                gone.push(image.clone());
            }
            shown
        });
        gone
    }

    /// What scrolls the `which`th scroller of the node kept by `key`.
    pub(in crate::ui) fn scroll_of(&self, key: &str, which: usize) -> ScrollHandle {
        let mut scrolls = self.scrolls.borrow_mut();
        scrolls.entry((key.to_owned(), which)).or_default().clone()
    }

    /// What scrolls the node `id` up and down, the innermost first.
    pub(in crate::ui) fn scrolls_around(&self, tree: &Tree, id: NodeId) -> Vec<ScrollHandle> {
        tree.holding(id)
            // One of no `max-height` is as high as what it holds.
            .filter(|&at| {
                matches!(
                    tree.nodes[at].part,
                    Part::Scroll {
                        max_height: Some(_),
                        ..
                    }
                )
            })
            .map(|at| self.scroll_of(tree.state_key(at), 0))
            .chain([self.scroll.clone()])
            .collect()
    }

    pub(super) fn heights_of(&self, key: &str) -> Rc<RefCell<Heights>> {
        self.heights.borrow_mut().entry(key.to_owned()).or_default().clone()
    }

    /// `text`, the Markdown of the node kept by `key`, read: once for as long as it is the same.
    pub(super) fn blocks_of(&self, key: &str, text: &str) -> Rc<[Block]> {
        read(&self.blocks, key, text, || markdown::parse(text, Html::Skip).into())
    }

    pub(super) fn diff_of(&self, key: &str, text: &str) -> Rc<[unified_diff::File]> {
        read(&self.diffs, key, text, || unified_diff::read(text).into())
    }

    /// How wide the columns of the table kept by `key` are: told once for a tree.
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
