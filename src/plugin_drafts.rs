// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a device keeps of the plugins' views once they are closed, and the app is: the texts of the fields with
//! `keep-draft` (WIT `parts-2.field`), until their form is sent, and the widths the person gave the columns of boards. A
//! draft belongs to the plugin, the id of the view, the session or the worktree the view is of, and the node's key
//! ([`Owner`]); a width to the plugin, the id of the view, the board and the column ([`Widths`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// How many drafts are kept in all, and of how many boards the widths: past it, the oldest go.
pub const MOST: usize = 500;
/// How many a view is told of (`view.drafts`).
pub const TOLD: usize = 100;

/// What [`Config`](crate::config::Config) keeps of the plugins' views.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OnDevice {
    #[serde(skip_serializing_if = "Drafts::is_empty")]
    pub drafts: Drafts,
    #[serde(skip_serializing_if = "Widths::is_empty")]
    pub widths: Widths,
}

impl OnDevice {
    pub fn is_empty(&self) -> bool {
        self.drafts.is_empty() && self.widths.is_empty()
    }
}

/// What a view is of, as its drafts are told apart by it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OwnerOf {
    /// The plugin alone: a page, a tile.
    Plugin,
    #[serde(rename_all = "camelCase")]
    Session { machine: String, session_id: String },
    /// The worktree whose top folder is `path`.
    Worktree { machine: String, path: String },
}

/// Whose a draft is: `view` is the view's id (the contribution's), whatever it was opened with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Owner {
    pub plugin: String,
    pub view: String,
    pub of: OwnerOf,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Draft {
    owner: Owner,
    /// The node's own key.
    key: String,
    text: String,
    /// When it was written, ms since the epoch.
    at: f64,
}

/// The drafts of all the views, the newest last.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Drafts {
    kept: Vec<Draft>,
    /// The sessions that go on under another id (`/clear`) since the app opened: by the working server and the id
    /// before. A view that closed before that may still have what it sent answered.
    #[serde(skip)]
    moved: BTreeMap<(String, String), String>,
}

impl Drafts {
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// `owner`, by the id its session has now.
    fn now(&self, owner: &Owner) -> Owner {
        let mut owner = owner.clone();
        if let OwnerOf::Session { machine, session_id } = &mut owner.of {
            // Each goes on under one that came after it; one that comes back to an id is not followed for good.
            for _ in 0..=self.moved.len() {
                match self.moved.get(&(machine.clone(), session_id.clone())) {
                    Some(now) => *session_id = now.clone(),
                    None => break,
                }
            }
        }
        owner
    }

    fn place(&self, owner: &Owner, key: &str) -> Option<usize> {
        let owner = self.now(owner);
        (self.kept.iter()).position(|draft| draft.key == key && draft.owner == owner)
    }

    /// The draft of the field `key` of the views of `owner`.
    pub fn text(&self, owner: &Owner, key: &str) -> Option<&str> {
        self.place(owner, key).map(|at| self.kept[at].text.as_str())
    }

    /// Keeps `text`, written at `at` (ms since the epoch); an empty one forgets it. Whether that changes anything.
    pub fn write(&mut self, owner: &Owner, key: &str, text: &str, at: f64) -> bool {
        let before = self.place(owner, key);
        if before.map(|at| self.kept[at].text.as_str()) == Some(text) || before.is_none() && text.is_empty() {
            return false;
        }
        if let Some(before) = before {
            self.kept.remove(before);
        }
        if !text.is_empty() {
            self.kept.push(Draft {
                owner: self.now(owner),
                key: key.to_owned(),
                text: text.to_owned(),
                at,
            });
            let over = self.kept.len().saturating_sub(MOST);
            self.kept.drain(..over);
        }
        true
    }

    /// `sent` of the draft was sent, and the plugin took it: what was written after it stays. Whether that changes
    /// anything.
    pub fn sent(&mut self, owner: &Owner, key: &str, sent: &str, at: f64) -> bool {
        let Some(text) = self.text(owner, key) else {
            return false;
        };
        let left = left_of(text, sent).unwrap_or_default().to_owned();
        self.write(owner, key, &left, at)
    }

    /// The keys of the fields the views of `owner` have a draft of, the newest first (`view.drafts`).
    pub fn keys(&self, owner: &Owner) -> Vec<String> {
        let owner = self.now(owner);
        (self.kept.iter().rev())
            .filter(|draft| draft.owner == owner)
            .take(TOLD)
            .map(|draft| draft.key.clone())
            .collect()
    }

    /// The session `from` of `machine` goes on as `to` (`/clear`): the drafts of all its views go with it. Of two of one
    /// field, the newer stays. Whether that changes any.
    pub fn session_changed(&mut self, machine: &str, from: &str, to: &str) -> bool {
        if from == to {
            return false;
        }
        (self.moved).insert((machine.to_owned(), from.to_owned()), to.to_owned());
        // It goes on as itself, also if it once went on from there.
        self.moved.remove(&(machine.to_owned(), to.to_owned()));
        let session = |id: &str| OwnerOf::Session {
            machine: machine.to_owned(),
            session_id: id.to_owned(),
        };
        let (before, now) = (session(from), session(to));
        let mut changed = false;
        for draft in &mut self.kept {
            if draft.owner.of == before {
                draft.owner.of = now.clone();
                changed = true;
            }
        }
        if changed {
            let mut kept: Vec<Draft> = Vec::with_capacity(self.kept.len());
            for draft in self.kept.drain(..) {
                kept.retain(|other| other.key != draft.key || other.owner != draft.owner);
                kept.push(draft);
            }
            self.kept = kept;
        }
        changed
    }
}

/// What is left of `text` once `sent` was sent of it: none when nothing is, all of it when it is another by now.
pub fn left_of<'a>(text: &'a str, sent: &str) -> Option<&'a str> {
    if text == sent {
        return None;
    }
    if sent.is_empty() {
        return Some(text);
    }
    Some(text.strip_prefix(sent).unwrap_or(text))
}

/// How narrow a column of a board gets, and how wide.
const NARROWEST: f32 = 180.;
const WIDEST: f32 = 720.;

/// `width` as a column of a board may be, px.
pub fn column_width(width: f32) -> u32 {
    width.clamp(NARROWEST, WIDEST).round() as u32
}

/// The widths of the columns of a board, by their ids, px.
pub type Columns = BTreeMap<String, u32>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Board {
    /// The plugin, the id of the view, and what the board is kept by there.
    of: [String; 3],
    columns: Columns,
}

/// The widths the person gave the columns of boards, the board changed last at the end.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Widths(Vec<Board>);

impl Widths {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Those of the board `of` (its plugin, the id of its view, and what it is kept by there), if any was changed.
    pub fn of(&self, of: &[&str; 3]) -> Option<&Columns> {
        self.0.iter().find(|board| board.of == *of).map(|board| &board.columns)
    }

    /// The column `column` of the board `of` is `width` wide from now on, or as its plugin has it: whether that changes
    /// anything.
    pub fn set(&mut self, of: &[&str; 3], column: &str, width: Option<u32>) -> bool {
        let at = self.0.iter().position(|board| board.of == *of);
        let before = at.and_then(|at| self.0[at].columns.get(column).copied());
        if before == width {
            return false;
        }
        let mut board = at.map_or_else(
            || Board {
                of: of.map(str::to_owned),
                columns: Columns::new(),
            },
            |at| self.0.remove(at),
        );
        match width {
            Some(width) => board.columns.insert(column.to_owned(), width),
            None => board.columns.remove(column),
        };
        if !board.columns.is_empty() {
            self.0.push(board);
            let over = self.0.len().saturating_sub(MOST);
            self.0.drain(..over);
        }
        true
    }
}
