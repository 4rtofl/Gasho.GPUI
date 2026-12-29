// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the person made of a view, which the app keeps by itself, and the events that tell its part.

use std::collections::{HashMap, VecDeque};

use serde_json::{Value, json};

use super::{Dropped, FieldKind, NodeId, Part, Press, Tree};
use crate::i18n;
use crate::plugin_drafts::left_of;

/// The most values of a node kept as told.
const TOLD: usize = 32;

/// The most nodes that are gone whose looks are kept.
const LOOKS: usize = 1000;

/// The value a part gives a node that the person can change.
#[derive(Debug, Clone, PartialEq)]
enum Given {
    Tab(String),
    Open(bool),
    Text(String),
    Check(bool),
    /// The values checked in a picker.
    Picked(Vec<String>),
}

/// What `part` gives, of one the person can change.
fn given(part: &Part) -> Option<Given> {
    Some(match part {
        Part::Tabs { selected, .. } => Given::Tab(selected.clone()),
        Part::Disclosure { open, .. } => Given::Open(*open),
        Part::Group { collapsed, .. } => Given::Open(!collapsed),
        Part::Code { .. } => Given::Open(false),
        Part::Field { value, .. } | Part::Select { value, .. } => Given::Text(value.clone()),
        Part::Checkbox { checked, .. } => Given::Check(*checked),
        Part::Picker(picker) => Given::Picked(
            (picker.options.iter().filter(|option| option.checked))
                .map(|option| option.value.clone())
                .collect(),
        ),
        // The boxes of its tasks are in it.
        Part::Markdown {
            text, on_task: Some(_), ..
        } => Given::Text(text.clone()),
        _ => return None,
    })
}

/// What the person made of a value.
#[derive(Debug, Clone, PartialEq)]
struct Made {
    /// The one its part gave then, and theirs.
    base: Given,
    value: Given,
    /// The values its part was told of and has not given back yet, the last one last, each with how many presses there
    /// were before it.
    told: VecDeque<(Given, u64)>,
}

impl Made {
    /// Its part gives `now`: whether the person's stays over it. It does over the one given before, and over one the part
    /// was told of and only gives back: what was made of it since is not undone.
    fn stays(&mut self, now: Given) -> bool {
        if self.base == now {
            return true;
        }
        let Some(at) = self.told.iter().rposition(|(said, _)| *said == now) else {
            return false;
        };
        self.told.drain(..=at);
        self.base = now;
        true
    }
}

/// What the person made of a view that the app keeps by itself across renders, by node ([`Tree::state_key`]): until the
/// part gives another value than it gave before ([`ViewState::follow`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewState {
    /// What was typed in a field, picked in a select or checked: goes with its node.
    inputs: HashMap<String, Made>,
    /// The tab shown, and whether a disclosure is open, a group not collapsed, or the lines a code folds are shown: stays
    /// for as long as the view shows, also while its node is gone.
    looks: HashMap<String, Made>,
    /// How many presses (of a button, a row, a form) were sent to the part, and how many of them it answered: the first
    /// ones, as they are answered in turn.
    presses: u64,
    answered: u64,
}

/// The value of a control as its form was sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Sent {
    /// The control ([`Tree::state_key`]).
    pub of: String,
    /// Of a field with `keep-draft`: its node's own key, and the text sent.
    pub draft: Option<(String, String)>,
    value: Given,
}

impl Sent {
    /// The text sent, of a field or a select.
    pub fn text(&self) -> Option<&str> {
        match &self.value {
            Given::Text(text) => Some(text),
            _ => None,
        }
    }
}

/// Why `text` may not be sent as the number of a field from `min` to `max`.
pub fn range_problem(kind: FieldKind, min: Option<f64>, max: Option<f64>, text: &str) -> Option<String> {
    if kind != FieldKind::Number || text.trim().is_empty() {
        return None;
    }
    // One with no digit yet is no number: neither more nor less than another.
    let number: f64 = text.trim().parse().ok()?;
    if !(min.is_some_and(|min| number < min) || max.is_some_and(|max| number > max)) {
        return None;
    }
    Some(match (min, max) {
        (Some(min), Some(max)) => i18n::text_with(
            "plugins-number-between",
            [("min", min.to_string().into()), ("max", max.to_string().into())],
        ),
        (Some(min), None) => i18n::text_with("plugins-number-at-least", [("min", min.to_string().into())]),
        (None, Some(max)) => i18n::text_with("plugins-number-at-most", [("max", max.to_string().into())]),
        (None, None) => return None,
    })
}

/// A `ui-event` (protocol's `PluginUiEvent`): what the person did, from the node of `key`.
pub fn event(action: &str, key: Option<&str>, value: Value) -> Value {
    let mut e = json!({"action": action, "value": value});
    if let Some(key) = key {
        e["key"] = key.into();
    }
    e
}

/// The event of the node `id` whose `action` it is, if it has one.
fn event_of(tree: &Tree, id: NodeId, action: Option<&String>, value: Value) -> Option<Value> {
    Some(event(action?, tree.nodes[id].key.as_deref(), value))
}

impl ViewState {
    /// The part gave `tree` in the place of the one before: a value it gives now and did not before takes the place of
    /// what the person made of it ([`Made::stays`]).
    pub fn follow(&mut self, tree: &Tree) {
        self.follow_but(tree, |_| false);
    }

    /// [`ViewState::follow`], but for the nodes that are `held`, which are still being written in: [`ViewState::settle`]
    /// has them follow. The nodes of the tree whose value took the place of the person's.
    pub fn follow_but(&mut self, tree: &Tree, held: impl Fn(&str) -> bool) -> Vec<String> {
        let now = |key: &str| given(tree.part(tree.node_of(key)?)?);
        let mut replaced = Vec::new();
        self.inputs.retain(|key, made| {
            let Some(given) = now(key) else { return false };
            let stays = held(key) || made.stays(given);
            if !stays {
                replaced.push(key.clone());
            }
            stays
        });
        self.looks.retain(|key, made| match tree.node_of(key) {
            Some(_) => now(key).is_some_and(|given| made.stays(given)),
            None => true,
        });
        if self.looks.len() > LOOKS {
            self.looks.retain(|key, _| tree.node_of(key).is_some());
        }
        replaced
    }

    /// The node kept by `key` is no longer held ([`ViewState::follow_but`]): whether the value `tree` gives it takes the
    /// place of the person's.
    pub fn settle(&mut self, tree: &Tree, key: &str) -> bool {
        let given = tree.node_of(key).and_then(|id| given(tree.part(id)?));
        let gone = match (self.inputs.get_mut(key), given) {
            (Some(made), Some(given)) => !made.stays(given),
            (made, _) => made.is_some(),
        };
        if gone {
            self.inputs.remove(key);
        }
        gone
    }

    /// Whether the person made something of the value of the node kept by `key`.
    pub fn is_made(&self, key: &str) -> bool {
        self.inputs.contains_key(key)
    }

    /// The value of the node `id` as it shows: what the person made of it, or else the tree's.
    fn value(&self, tree: &Tree, id: NodeId) -> Option<Given> {
        let key = tree.state_key(id);
        let made = self.inputs.get(key).or_else(|| self.looks.get(key));
        match made {
            Some(made) => Some(made.value.clone()),
            None => given(tree.part(id)?),
        }
    }

    /// The person made `value` of the node `id`.
    fn make(&mut self, tree: &Tree, id: NodeId, value: Given) {
        let Some(base) = tree.part(id).and_then(given) else {
            return;
        };
        let of = match value {
            Given::Tab(_) | Given::Open(_) => &mut self.looks,
            Given::Text(_) | Given::Check(_) | Given::Picked(_) => &mut self.inputs,
        };
        match of.get_mut(tree.state_key(id)) {
            Some(made) => made.value = value,
            None => {
                let made = Made {
                    base,
                    value,
                    told: VecDeque::new(),
                };
                of.insert(tree.state_key(id).to_owned(), made);
            }
        }
    }

    /// The part is told of the value of the node `id` as it is now.
    pub fn tell(&mut self, tree: &Tree, id: NodeId) {
        let Some(value) = self.value(tree, id) else { return };
        // One told as it was given is made too: it may come back after another.
        self.make(tree, id, value.clone());
        let key = tree.state_key(id);
        let made = match self.inputs.get_mut(key) {
            Some(made) => Some(made),
            None => self.looks.get_mut(key),
        };
        if let Some(made) = made {
            if made.told.len() == TOLD {
                made.told.pop_front();
            }
            made.told.push_back((value, self.presses));
        }
    }

    /// The part, which is back and knows nothing of what it was told before, is told of the value of the node `id` as it
    /// shows, where that is not the one `tree` gives: the event its `on-change` or `on-toggle` sends, if it has one.
    pub fn tell_again(&mut self, tree: &Tree, id: NodeId) -> Option<Value> {
        let part = tree.part(id)?;
        let given = given(part)?;
        // As it shows: of the tabs there are now.
        let shown = match part {
            Part::Tabs { .. } => Given::Tab(self.tab(tree, id)?),
            _ => self.value(tree, id)?,
        };
        let made = self.looks.contains_key(tree.state_key(id)) || self.is_made(tree.state_key(id));
        if !made || shown == given {
            return None;
        }
        let action = match part {
            Part::Tabs { on_change, .. }
            | Part::Field { on_change, .. }
            | Part::Select { on_change, .. }
            | Part::Checkbox { on_change, .. } => on_change,
            Part::Disclosure { on_toggle, .. } => on_toggle,
            _ => return None,
        };
        let value = match shown {
            Given::Tab(text) | Given::Text(text) => json!({"tag": "text", "val": text}),
            Given::Open(on) | Given::Check(on) => json!({"tag": "flag", "val": on}),
            Given::Picked(_) => return None,
        };
        let event = event_of(tree, id, action.as_ref(), value)?;
        self.tell(tree, id);
        Some(event)
    }

    /// The tab `tabs` (the node `id`) shows: the one picked, or else the tree's, or the first where it has none of that
    /// name.
    pub fn tab(&self, tree: &Tree, id: NodeId) -> Option<String> {
        let Some(Part::Tabs { tabs, selected, .. }) = tree.part(id) else {
            return None;
        };
        let there = |tab: &&String| tabs.iter().any(|t| &t.id == *tab);
        let picked = match self.looks.get(tree.state_key(id)).map(|made| &made.value) {
            Some(Given::Tab(tab)) => Some(tab),
            _ => None,
        };
        let picked = (picked.filter(there)).or(Some(selected).filter(there));
        picked.or(tabs.first().map(|t| &t.id)).cloned()
    }

    /// Picks `tab` of the tabs `id`: the event its `on-change` sends, if it has one.
    pub fn pick_tab(&mut self, tree: &Tree, id: NodeId, tab: &str) -> Option<Value> {
        let Some(Part::Tabs { on_change, .. }) = tree.part(id) else {
            return None;
        };
        self.make(tree, id, Given::Tab(tab.to_owned()));
        let event = event_of(tree, id, on_change.as_ref(), json!({"tag": "text", "val": tab}))?;
        self.tell(tree, id);
        Some(event)
    }

    /// Whether the disclosure `id` is open (or the group `id` not collapsed, or all of the code `id` shown).
    pub fn is_open(&self, tree: &Tree, id: NodeId) -> bool {
        matches!(self.value(tree, id), Some(Given::Open(true)))
    }

    /// Opens or closes the disclosure (or group, or folded code) `id`: the event its `on-toggle` sends, if it has one.
    pub fn toggle(&mut self, tree: &Tree, id: NodeId) -> Option<Value> {
        let open = !self.is_open(tree, id);
        self.make(tree, id, Given::Open(open));
        let Some(Part::Disclosure { on_toggle, .. }) = tree.part(id) else {
            return None;
        };
        let event = event_of(tree, id, on_toggle.as_ref(), json!({"tag": "flag", "val": open}))?;
        self.tell(tree, id);
        Some(event)
    }

    /// The text of the field (or the value of the select) `id`: what was typed, or else the tree's.
    pub fn text(&self, tree: &Tree, id: NodeId) -> String {
        match self.value(tree, id) {
            Some(Given::Text(text)) => text,
            _ => String::new(),
        }
    }

    /// The text of the field `id` is now `text` (typed): no event. The one its `on-change` sends once the typing stops
    /// is [`ViewState::change_event`].
    pub fn type_text(&mut self, tree: &Tree, id: NodeId, text: &str) {
        self.make(tree, id, Given::Text(text.to_owned()));
    }

    /// A press is sent to the part.
    pub fn press_sent(&mut self) {
        self.presses += 1;
    }

    /// The first press not answered yet was: a text given from now on is what the part made of it, even one that was
    /// typed before it.
    pub fn press_answered(&mut self) {
        self.answered += 1;
        let answered = self.answered;
        for made in self.inputs.values_mut() {
            made.told.retain(|(_, before)| *before >= answered);
        }
    }

    /// The presses not answered yet never are.
    pub fn presses_lost(&mut self) {
        self.answered = self.presses;
    }

    /// What the person made of the value kept by `key` was not taken: it is the part's again.
    pub fn undo(&mut self, key: &str) {
        self.inputs.remove(key);
    }

    /// The event the `on-change` of the field or select `id` sends with its text now, if it has one.
    pub fn change_event(&self, tree: &Tree, id: NodeId) -> Option<Value> {
        let (Part::Field { on_change, .. } | Part::Select { on_change, .. }) = tree.part(id)? else {
            return None;
        };
        let text = self.text(tree, id);
        event_of(tree, id, on_change.as_ref(), json!({"tag": "text", "val": text}))
    }

    /// Picks `value` of the select `id`: the event its `on-change` sends, if it has one.
    pub fn pick(&mut self, tree: &Tree, id: NodeId, value: &str) -> Option<Value> {
        self.type_text(tree, id, value);
        self.tell(tree, id);
        self.change_event(tree, id)
    }

    /// The values checked in the picker `id`.
    pub fn picked(&self, tree: &Tree, id: NodeId) -> Vec<String> {
        match self.value(tree, id) {
            Some(Given::Picked(values)) => values,
            _ => Vec::new(),
        }
    }

    /// Picks `values` in the picker `id`: the event its `on-pick` sends.
    pub fn pick_values(&mut self, tree: &Tree, id: NodeId, values: Vec<String>) -> Option<Value> {
        let Some(Part::Picker(picker)) = tree.part(id) else {
            return None;
        };
        let value = if picker.multiple {
            json!({"tag": "texts", "val": values})
        } else {
            json!({"tag": "text", "val": values.first()?})
        };
        self.make(tree, id, Given::Picked(values));
        self.tell(tree, id);
        event_of(tree, id, Some(&picker.on_pick), value)
    }

    /// Whether the checkbox `id` is checked.
    pub fn checked(&self, tree: &Tree, id: NodeId) -> bool {
        matches!(self.value(tree, id), Some(Given::Check(true)))
    }

    /// Checks or unchecks the checkbox `id`: the event its `on-change` sends, if it has one.
    pub fn toggle_check(&mut self, tree: &Tree, id: NodeId) -> Option<Value> {
        let Some(Part::Checkbox { on_change, .. }) = tree.part(id) else {
            return None;
        };
        let now = !self.checked(tree, id);
        self.make(tree, id, Given::Check(now));
        let event = event_of(tree, id, on_change.as_ref(), json!({"tag": "flag", "val": now}))?;
        self.tell(tree, id);
        Some(event)
    }

    /// Checks or unchecks the `index`th task of the Markdown `id`, whose box is at `mark` in its text: the event its
    /// `on-task` sends, if it has one and the box is there.
    pub fn check_task(
        &mut self,
        tree: &Tree,
        id: NodeId,
        (index, mark): (usize, usize),
        checked: bool,
    ) -> Option<Value> {
        let Some(Part::Markdown { on_task, .. }) = tree.part(id) else {
            return None;
        };
        let mut text = self.text(tree, id);
        if !matches!(text.get(mark..mark + 3)?, "[ ]" | "[x]" | "[X]") {
            return None;
        }
        let value = json!({"tag": "task", "val": {"index": index, "checked": checked}});
        let event = event_of(tree, id, on_task.as_ref(), value)?;
        text.replace_range(mark + 1..mark + 2, if checked { "x" } else { " " });
        self.type_text(tree, id, &text);
        self.tell(tree, id);
        Some(event)
    }

    /// The event of the button (or the row, the menu's entry `item`) `id` pressed, of one that sends its part an action.
    pub fn button_event(&self, tree: &Tree, id: NodeId, item: Option<usize>) -> Option<Value> {
        let Press::Action(action) = tree.press_of(id, item)? else {
            return None;
        };
        event_of(tree, id, Some(action), json!({"tag": "none"}))
    }

    /// The event the form `id` sends by its first button, which its keys press: [`ViewState::submit_event`].
    pub fn form_event(&self, tree: &Tree, id: NodeId) -> Option<Value> {
        self.submit_event(tree, id, 0)
    }

    /// The event the form `id` sends by its button `at`, while that can be pressed: the values of the fields, selects and
    /// checkboxes in it, by name, typed (a field's and a select's as text, a checkbox's as a flag), in the order they are
    /// drawn. Those of a form in it are that one's.
    pub fn submit_event(&self, tree: &Tree, id: NodeId, at: usize) -> Option<Value> {
        let action = &tree.submit_of(id, at)?.action;
        let fields: Vec<Value> = (tree.controls_of(id).into_iter())
            .filter_map(|at| match &tree.nodes[at].part {
                Part::Field { name, .. } | Part::Select { name, .. } => {
                    Some(json!([name, {"tag": "text", "val": self.text(tree, at)}]))
                }
                Part::Checkbox { name, .. } => Some(json!([name, {"tag": "flag", "val": self.checked(tree, at)}])),
                _ => None,
            })
            .collect();
        event_of(tree, id, Some(action), json!({"tag": "form", "val": fields}))
    }

    /// The values the form `id` sends now.
    pub fn sends(&self, tree: &Tree, id: NodeId) -> Vec<Sent> {
        (tree.controls_of(id).into_iter())
            .filter_map(|at| {
                let value = self.value(tree, at)?;
                let draft = tree.draft_of(at).map(|key| (key.to_owned(), self.text(tree, at)));
                Some(Sent {
                    of: tree.state_key(at).to_owned(),
                    draft,
                    value,
                })
            })
            .collect()
    }

    /// The part took `sent`, the values of a form with `reset`: they go from its controls, which are as their part gives
    /// them again. What was typed since stays.
    pub fn reset(&mut self, tree: &Tree, sent: &[Sent]) {
        for one in sent {
            let Some(id) = tree.node_of(&one.of) else { continue };
            let Some(made) = self.inputs.get(&one.of) else { continue };
            let left = match (&made.value, &one.value) {
                (Given::Text(now), Given::Text(sent)) if matches!(tree.nodes[id].part, Part::Field { .. }) => {
                    left_of(now, sent).map(|left| Given::Text(left.to_owned()))
                }
                (now, sent) => (now != sent).then(|| now.clone()),
            };
            self.inputs.remove(&one.of);
            if let Some(left) = left {
                self.make(tree, id, left);
            }
        }
    }

    /// The event that tells whether something is written in the field `id`, if it has one (`on-edit`).
    pub fn edit_event(&self, tree: &Tree, id: NodeId, writes: bool) -> Option<Value> {
        let Part::Field { on_edit, .. } = tree.part(id)? else {
            return None;
        };
        event_of(tree, id, on_edit.as_ref(), json!({"tag": "flag", "val": writes}))
    }

    /// Why the form `id` may not be sent: its numbers outside what their fields take, by the field.
    pub fn problems(&self, tree: &Tree, id: NodeId) -> Vec<(String, String)> {
        (tree.controls_of(id).into_iter())
            .filter_map(|at| {
                let Part::Field { kind, min, max, .. } = &tree.nodes[at].part else {
                    return None;
                };
                let why = range_problem(*kind, *min, *max, &self.text(tree, at))?;
                Some((tree.state_key(at).to_owned(), why))
            })
            .collect()
    }

    /// The event of `dropped` let go of in the group `id`, if it takes any.
    pub fn drop_event(tree: &Tree, id: NodeId, dropped: &Dropped) -> Option<Value> {
        let node = tree.nodes.get(id)?;
        let Part::Group {
            on_drop: Some(action), ..
        } = &node.part
        else {
            return None;
        };
        let dropped = match dropped {
            Dropped::Session(session) => {
                json!({"tag": "session", "val": {"machine": session.machine, "sessionId": session.session_id}})
            }
            Dropped::Worktree(worktree) => {
                json!({"tag": "worktree", "val": {"machine": worktree.machine, "path": worktree.path}})
            }
        };
        Some(event(
            action,
            node.key.as_deref(),
            json!({"tag": "drop", "val": dropped}),
        ))
    }

    /// The event of the card `card` (a key) moved to `to` (a column's id) at `index`, on the board `id`.
    pub fn move_event(tree: &Tree, id: NodeId, card: &str, from: &str, to: &str, index: u32) -> Option<Value> {
        let node = tree.nodes.get(id)?;
        let Part::Board {
            on_move: Some(action), ..
        } = &node.part
        else {
            return None;
        };
        Some(event(
            action,
            node.key.as_deref(),
            json!({"tag": "move", "val": {"card": card, "fromColumn": from, "toColumn": to, "index": index}}),
        ))
    }
}
