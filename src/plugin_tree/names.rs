// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the state of a tree's nodes is kept by ([`Tree::state_key`](super::Tree::state_key)): the same in the next tree
//! of the view.

use std::collections::{HashMap, hash_map::DefaultHasher};
use std::fmt;
use std::hash::{Hash, Hasher};

use super::{Node, NodeId, tag_of};

/// Where a node stands in the part that holds it, for the parts that hold them in more than one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Spot<'a> {
    Own,
    Named(&'static str),
    /// In the tab, or the column of a board, of this id; or at the end of the title of that column.
    In(&'a str),
    EndOf(&'a str),
}

impl fmt::Display for Spot<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Spot::Own => Ok(()),
            Spot::Named(name) => write!(f, "{name}:"),
            Spot::In(id) => write!(f, "{id}:"),
            Spot::EndOf(id) => write!(f, "{id} end:"),
        }
    }
}

/// The longest name, in bytes: past it, a hash stands for it, so that the names of a deep tree, or of long keys, take no
/// more room than the tree.
const LONGEST: usize = 160;

fn short(name: String) -> String {
    if name.len() <= LONGEST {
        return name;
    }
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    format!("~{:016x}", hasher.finish())
}

/// The names of the nodes of a tree. A node with a key has it, among the nodes of the nearest one with a key around it; one
/// without has its place in what holds it: its kind, and how many of that kind without a key come before it there.
pub(super) struct Names<'a> {
    nodes: &'a [Node],
    pub(super) keys: Vec<String>,
    pub(super) by_key: HashMap<String, NodeId>,
    /// How many of each name there were, to go on from.
    times: HashMap<String, usize>,
}

impl<'a> Names<'a> {
    pub(super) fn new(nodes: &'a [Node]) -> Self {
        Self {
            nodes,
            keys: vec![String::new(); nodes.len()],
            by_key: HashMap::with_capacity(nodes.len()),
            times: HashMap::new(),
        }
    }

    /// `name`, or else the first after it that no node has: two nodes of one key, which a plugin is not to give, are kept
    /// apart all the same.
    fn free(&mut self, name: String) -> String {
        if !self.by_key.contains_key(&name) {
            return name;
        }
        let before = self.times.entry(name.clone()).or_default();
        loop {
            *before += 1;
            let next = format!("{name}~{before}");
            if !self.by_key.contains_key(&next) {
                return next;
            }
        }
    }

    /// Names `top`, which no node holds and stands at `place`, and all that is under it.
    pub(super) fn name(&mut self, top: NodeId, place: &str) {
        let nodes = self.nodes;
        let slot = match &nodes[top].key {
            Some(key) => format!("k:{key}"),
            None => format!("{place}:{}", tag_of(&nodes[top].part)),
        };
        // Each with what holds it, and the nearest one with a key around it.
        let mut left: Vec<(NodeId, String, Option<NodeId>, Option<NodeId>)> = vec![(top, slot, None, None)];
        while let Some((at, slot, around, keyed)) = left.pop() {
            let node = &nodes[at];
            let named = match if node.key.is_some() { keyed } else { around } {
                Some(before) => format!("{}/{slot}", self.keys[before]),
                None => slot,
            };
            let name = self.free(short(named));
            self.by_key.insert(name.clone(), at);
            self.keys[at] = name;
            let keyed = if node.key.is_some() { Some(at) } else { keyed };
            let mut before: HashMap<(Spot<'_>, &str), usize> = HashMap::new();
            let first = left.len();
            for (child, spot) in node.part.held() {
                let slot = match &nodes[child].key {
                    Some(key) => format!("k:{key}"),
                    None => {
                        let tag = tag_of(&nodes[child].part);
                        let nth = before.entry((spot, tag)).or_default();
                        *nth += 1;
                        format!("{spot}{tag}.{}", *nth - 1)
                    }
                };
                left.push((child, slot, Some(at), keyed));
            }
            left[first..].reverse();
        }
    }
}
