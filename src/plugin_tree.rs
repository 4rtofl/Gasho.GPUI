// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A view's tree of a plugin of plugin API 2 (WIT gasho:plugin@2.0.0, interface `parts`, revision 1), as this app draws
//! it: read from the JSON every part's tree comes as (protocol's `PluginTree`, jco's shape: a variant is `{"tag",
//! "val"}`, a record's fields in camelCase, an enum in WIT's kebab-case, an option its value or left out). The app part
//! gives its tree in that shape too (gasho-wasm-host's `tree::check`), so a tree is drawn the same from whichever part.
//!
//! What the app does by itself (the tab shown, a disclosure open, the text typed, a box checked, the option picked)
//! is kept by the node's key across renders ([`ViewState`]); what the person does goes to the part as a `ui-event`
//! (protocol's `PluginUiEvent`), built here ([`ViewState::button_event`], [`ViewState::form_event`], …). A part this app
//! does not draw (a newer revision's) is [`Part::Unknown`], drawn as a frame that says so ([`UNKNOWN_PART`]).

use std::collections::HashMap;

use serde_json::{Value, json};

/// The newest revision of the parts this app draws.
pub const REVISION: u32 = 1;

/// What a part this app does not draw shows.
pub const UNKNOWN_PART: &str = "この部品は、この版の Gasho では出せません";

/// The index of a node in [`Tree::nodes`].
pub type NodeId = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gap {
    None,
    Small,
    #[default]
    Medium,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    Start,
    Center,
    End,
    #[default]
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextStyle {
    #[default]
    Normal,
    Muted,
    Strong,
    Small,
    Heading,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonStyle {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeFormat {
    #[default]
    Relative,
    Date,
    DateTime,
    TimeOfDay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldKind {
    #[default]
    Text,
    Multiline,
    Number,
    Search,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionRef {
    pub machine: String,
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorktreeRef {
    pub machine: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub action: String,
    pub icon: Option<String>,
    pub danger: bool,
    pub disabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tab {
    pub id: String,
    pub label: String,
    pub badge: Option<String>,
    pub child: NodeId,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub label: String,
    pub numeric: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoardColumn {
    pub id: String,
    pub title: String,
    pub cards: Vec<NodeId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

/// A part of revision 1 (WIT `parts.part`).
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Stack {
        row: bool,
        gap: Gap,
        align: Align,
        spread: bool,
        children: Vec<NodeId>,
    },
    Scroll {
        max_height: Option<u32>,
        child: NodeId,
    },
    Section {
        title: String,
        trailing: Vec<NodeId>,
        children: Vec<NodeId>,
    },
    Divider,
    Text {
        text: String,
        style: TextStyle,
        tone: Tone,
        max_lines: Option<u32>,
        selectable: bool,
    },
    Markdown(String),
    Code {
        text: String,
        language: Option<String>,
        max_lines: Option<u32>,
    },
    Diff(String),
    Image {
        src: String,
        alt: String,
        max_width: Option<u32>,
    },
    Badge {
        label: String,
        tone: Tone,
        icon: Option<String>,
    },
    Icon(String),
    Time {
        at: u64,
        format: TimeFormat,
    },
    Progress {
        label: Option<String>,
        value: Option<f32>,
    },
    Empty {
        title: String,
        body: Option<String>,
        action: Option<NodeId>,
    },
    Callout {
        tone: Tone,
        title: Option<String>,
        body: String,
        actions: Vec<NodeId>,
    },
    Button {
        label: String,
        action: String,
        style: ButtonStyle,
        icon: Option<String>,
        disabled: bool,
        confirm: Option<String>,
    },
    Link {
        label: String,
        url: String,
    },
    Menu {
        label: String,
        icon: Option<String>,
        items: Vec<MenuItem>,
    },
    Tabs {
        tabs: Vec<Tab>,
        selected: String,
        on_change: Option<String>,
    },
    Disclosure {
        summary: String,
        open: bool,
        children: Vec<NodeId>,
    },
    Form {
        action: String,
        submit_label: String,
        children: Vec<NodeId>,
    },
    Field {
        name: String,
        label: String,
        kind: FieldKind,
        value: String,
        placeholder: Option<String>,
        on_change: Option<String>,
    },
    Select {
        name: String,
        label: String,
        options: Vec<SelectOption>,
        value: String,
        on_change: Option<String>,
    },
    Checkbox {
        name: String,
        label: String,
        checked: bool,
        switch: bool,
        on_change: Option<String>,
    },
    Rows(Vec<NodeId>),
    Row {
        title: String,
        subtitle: Option<String>,
        icon: Option<String>,
        trailing: Vec<NodeId>,
        action: Option<String>,
        selected: bool,
    },
    Table {
        columns: Vec<Column>,
        rows: Vec<Vec<NodeId>>,
    },
    Board {
        columns: Vec<BoardColumn>,
        on_move: Option<String>,
    },
    Terminal(SessionRef),
    Transcript(SessionRef),
    MessageInput {
        session: SessionRef,
        placeholder: Option<String>,
    },
    Group {
        id: String,
        title: String,
        icon: Option<String>,
        collapsed: bool,
        children: Vec<NodeId>,
        on_drop: Option<String>,
    },
    SessionItem(SessionRef),
    WorktreeItem(WorktreeRef),
    /// A part of a newer revision (its tag), or one whose value is not of revision 1's shape.
    Unknown(String),
}

/// The tags of revision 1's parts, in WIT's order.
pub const PARTS: [&str; 34] = [
    "stack",
    "scroll",
    "section",
    "divider",
    "text",
    "markdown",
    "code",
    "diff",
    "image",
    "badge",
    "icon",
    "time",
    "progress",
    "empty",
    "callout",
    "button",
    "link",
    "menu",
    "tabs",
    "disclosure",
    "form",
    "field",
    "select",
    "checkbox",
    "rows",
    "row",
    "table",
    "board",
    "terminal",
    "transcript",
    "message-input",
    "group",
    "session-item",
    "worktree-item",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub part: Part,
    pub key: Option<String>,
}

/// A view's tree: the last node is the root; a part holds only nodes before it, each at most once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
}

/// Why a tree cannot be drawn.
pub const BAD_TREE: &str = "画面の木の形が正しくありません。";

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned()
}

fn opt_s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_owned)
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or_default()
}

fn opt_u32(v: &Value, k: &str) -> Option<u32> {
    v.get(k).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
}

fn ids(v: Option<&Value>) -> Option<Vec<NodeId>> {
    v?.as_array()?
        .iter()
        .map(|n| n.as_u64().and_then(|n| usize::try_from(n).ok()))
        .collect()
}

fn ids_of(v: &Value, k: &str) -> Option<Vec<NodeId>> {
    match v.get(k) {
        None | Some(Value::Null) => Some(Vec::new()),
        some => ids(some),
    }
}

fn id_of(v: &Value, k: &str) -> Option<NodeId> {
    v.get(k)?.as_u64().and_then(|n| usize::try_from(n).ok())
}

fn tone(v: &Value) -> Tone {
    match v.get("tone").and_then(Value::as_str) {
        Some("accent") => Tone::Accent,
        Some("success") => Tone::Success,
        Some("warning") => Tone::Warning,
        Some("danger") => Tone::Danger,
        _ => Tone::Neutral,
    }
}

fn session_ref(v: &Value) -> SessionRef {
    SessionRef {
        machine: s(v, "machine"),
        session_id: s(v, "sessionId"),
    }
}

/// The part of `tag` with the value `val`; none when the value is not of its shape.
fn part_of(tag: &str, val: &Value) -> Option<Part> {
    Some(match tag {
        "stack" => Part::Stack {
            row: val.get("direction").and_then(Value::as_str) == Some("row"),
            gap: match val.get("gap").and_then(Value::as_str) {
                Some("none") => Gap::None,
                Some("small") => Gap::Small,
                Some("large") => Gap::Large,
                _ => Gap::Medium,
            },
            align: match val.get("align").and_then(Value::as_str) {
                Some("start") => Align::Start,
                Some("center") => Align::Center,
                Some("end") => Align::End,
                _ => Align::Stretch,
            },
            spread: b(val, "spread"),
            children: ids_of(val, "children")?,
        },
        "scroll" => Part::Scroll {
            max_height: opt_u32(val, "maxHeight"),
            child: id_of(val, "child")?,
        },
        "section" => Part::Section {
            title: s(val, "title"),
            trailing: ids_of(val, "trailing")?,
            children: ids_of(val, "children")?,
        },
        "divider" => Part::Divider,
        "text" => Part::Text {
            text: s(val, "text"),
            style: match val.get("style").and_then(Value::as_str) {
                Some("muted") => TextStyle::Muted,
                Some("strong") => TextStyle::Strong,
                Some("small") => TextStyle::Small,
                Some("heading") => TextStyle::Heading,
                _ => TextStyle::Normal,
            },
            tone: tone(val),
            max_lines: opt_u32(val, "maxLines"),
            selectable: b(val, "selectable"),
        },
        "markdown" => Part::Markdown(val.as_str()?.to_owned()),
        "code" => Part::Code {
            text: s(val, "text"),
            language: opt_s(val, "language"),
            max_lines: opt_u32(val, "maxLines"),
        },
        "diff" => Part::Diff(val.as_str()?.to_owned()),
        "image" => Part::Image {
            src: s(val, "src"),
            alt: s(val, "alt"),
            max_width: opt_u32(val, "maxWidth"),
        },
        "badge" => Part::Badge {
            label: s(val, "label"),
            tone: tone(val),
            icon: opt_s(val, "icon"),
        },
        "icon" => Part::Icon(val.as_str()?.to_owned()),
        "time" => Part::Time {
            at: val.get("at")?.as_u64()?,
            format: match val.get("format").and_then(Value::as_str) {
                Some("date") => TimeFormat::Date,
                Some("date-time") => TimeFormat::DateTime,
                Some("time-of-day") => TimeFormat::TimeOfDay,
                _ => TimeFormat::Relative,
            },
        },
        "progress" => Part::Progress {
            label: opt_s(val, "label"),
            value: val.get("value").and_then(Value::as_f64).map(|v| v as f32),
        },
        "empty" => Part::Empty {
            title: s(val, "title"),
            body: opt_s(val, "body"),
            action: id_of(val, "action"),
        },
        "callout" => Part::Callout {
            tone: tone(val),
            title: opt_s(val, "title"),
            body: s(val, "body"),
            actions: ids_of(val, "actions")?,
        },
        "button" => Part::Button {
            label: s(val, "label"),
            action: s(val, "action"),
            style: match val.get("style").and_then(Value::as_str) {
                Some("primary") => ButtonStyle::Primary,
                Some("ghost") => ButtonStyle::Ghost,
                Some("danger") => ButtonStyle::Danger,
                _ => ButtonStyle::Secondary,
            },
            icon: opt_s(val, "icon"),
            disabled: b(val, "disabled"),
            confirm: opt_s(val, "confirm"),
        },
        "link" => Part::Link {
            label: s(val, "label"),
            url: s(val, "url"),
        },
        "menu" => Part::Menu {
            label: s(val, "label"),
            icon: opt_s(val, "icon"),
            items: val
                .get("items")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|i| MenuItem {
                            label: s(i, "label"),
                            action: s(i, "action"),
                            icon: opt_s(i, "icon"),
                            danger: b(i, "danger"),
                            disabled: b(i, "disabled"),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        },
        "tabs" => Part::Tabs {
            tabs: val
                .get("tabs")?
                .as_array()?
                .iter()
                .map(|t| {
                    Some(Tab {
                        id: s(t, "id"),
                        label: s(t, "label"),
                        badge: opt_s(t, "badge"),
                        child: id_of(t, "child")?,
                    })
                })
                .collect::<Option<_>>()?,
            selected: s(val, "selected"),
            on_change: opt_s(val, "onChange"),
        },
        "disclosure" => Part::Disclosure {
            summary: s(val, "summary"),
            open: b(val, "open"),
            children: ids_of(val, "children")?,
        },
        "form" => Part::Form {
            action: s(val, "action"),
            submit_label: s(val, "submitLabel"),
            children: ids_of(val, "children")?,
        },
        "field" => Part::Field {
            name: s(val, "name"),
            label: s(val, "label"),
            kind: match val.get("kind").and_then(Value::as_str) {
                Some("multiline") => FieldKind::Multiline,
                Some("number") => FieldKind::Number,
                Some("search") => FieldKind::Search,
                _ => FieldKind::Text,
            },
            value: s(val, "value"),
            placeholder: opt_s(val, "placeholder"),
            on_change: opt_s(val, "onChange"),
        },
        "select" => Part::Select {
            name: s(val, "name"),
            label: s(val, "label"),
            options: val
                .get("options")
                .and_then(Value::as_array)
                .map(|o| {
                    o.iter()
                        .map(|o| SelectOption {
                            value: s(o, "value"),
                            label: s(o, "label"),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            value: s(val, "value"),
            on_change: opt_s(val, "onChange"),
        },
        "checkbox" => Part::Checkbox {
            name: s(val, "name"),
            label: s(val, "label"),
            checked: b(val, "checked"),
            switch: b(val, "switch"),
            on_change: opt_s(val, "onChange"),
        },
        "rows" => Part::Rows(ids(Some(val))?),
        "row" => Part::Row {
            title: s(val, "title"),
            subtitle: opt_s(val, "subtitle"),
            icon: opt_s(val, "icon"),
            trailing: ids_of(val, "trailing")?,
            action: opt_s(val, "action"),
            selected: b(val, "selected"),
        },
        "table" => Part::Table {
            columns: val
                .get("columns")
                .and_then(Value::as_array)
                .map(|c| {
                    c.iter()
                        .map(|c| Column {
                            label: s(c, "label"),
                            numeric: b(c, "numeric"),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            rows: val
                .get("rows")?
                .as_array()?
                .iter()
                .map(|r| ids(Some(r)))
                .collect::<Option<_>>()?,
        },
        "board" => Part::Board {
            columns: val
                .get("columns")?
                .as_array()?
                .iter()
                .map(|c| {
                    Some(BoardColumn {
                        id: s(c, "id"),
                        title: s(c, "title"),
                        cards: ids_of(c, "cards")?,
                    })
                })
                .collect::<Option<_>>()?,
            on_move: opt_s(val, "onMove"),
        },
        "terminal" => Part::Terminal(session_ref(val)),
        "transcript" => Part::Transcript(session_ref(val)),
        "message-input" => Part::MessageInput {
            session: session_ref(val.get("session")?),
            placeholder: opt_s(val, "placeholder"),
        },
        "group" => Part::Group {
            id: s(val, "id"),
            title: s(val, "title"),
            icon: opt_s(val, "icon"),
            collapsed: b(val, "collapsed"),
            children: ids_of(val, "children")?,
            on_drop: opt_s(val, "onDrop"),
        },
        "session-item" => Part::SessionItem(session_ref(val)),
        "worktree-item" => Part::WorktreeItem(WorktreeRef {
            machine: s(val, "machine"),
            path: s(val, "path"),
        }),
        _ => return None,
    })
}

impl Part {
    /// The nodes it holds, in the order they are drawn.
    pub fn children(&self) -> Vec<NodeId> {
        match self {
            Part::Stack { children, .. }
            | Part::Disclosure { children, .. }
            | Part::Form { children, .. }
            | Part::Group { children, .. }
            | Part::Rows(children) => children.clone(),
            Part::Scroll { child, .. } => vec![*child],
            Part::Section { trailing, children, .. } => trailing.iter().chain(children).copied().collect(),
            Part::Empty { action, .. } => action.iter().copied().collect(),
            Part::Callout { actions, .. } => actions.clone(),
            Part::Tabs { tabs, .. } => tabs.iter().map(|t| t.child).collect(),
            Part::Row { trailing, .. } => trailing.clone(),
            Part::Table { rows, .. } => rows.iter().flatten().copied().collect(),
            Part::Board { columns, .. } => columns.iter().flat_map(|c| c.cards.iter().copied()).collect(),
            _ => Vec::new(),
        }
    }
}

impl Tree {
    /// The tree of `v` (protocol's `PluginTree`): its nodes whose parts this app does not draw are [`Part::Unknown`].
    /// An error when it is not a tree whose parts hold only nodes before them, each at most once.
    pub fn from_json(v: &Value) -> Result<Tree, String> {
        let nodes = v.get("nodes").and_then(Value::as_array).ok_or(BAD_TREE)?;
        let nodes: Vec<Node> = nodes
            .iter()
            .map(|n| {
                let part = n.get("part");
                let tag = part
                    .and_then(|p| p.get("tag"))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let val = part.and_then(|p| p.get("val")).unwrap_or(&Value::Null);
                Node {
                    part: part_of(tag, val).unwrap_or_else(|| Part::Unknown(tag.to_owned())),
                    key: n.get("key").and_then(Value::as_str).map(str::to_owned),
                }
            })
            .collect();
        let mut held = vec![false; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            for c in node.part.children() {
                if c >= i || held[c] {
                    return Err(BAD_TREE.into());
                }
                held[c] = true;
            }
        }
        Ok(Tree { nodes })
    }

    /// What the button `id` asks the person before its event is sent (its `confirm`): none for one that does not ask,
    /// that asks nothing, or that cannot be pressed.
    pub fn confirm_of(&self, id: NodeId) -> Option<&str> {
        match self.nodes.get(id).map(|n| &n.part) {
            Some(Part::Button {
                confirm: Some(text),
                disabled: false,
                ..
            }) if !text.is_empty() => Some(text),
            _ => None,
        }
    }

    /// The root: the last node.
    pub fn root(&self) -> Option<NodeId> {
        self.nodes.len().checked_sub(1)
    }

    /// Whether there is nothing in it to see: no part, or none but those that only lay out others.
    pub fn is_empty(&self) -> bool {
        let lays_out = |part: &Part| matches!(part, Part::Stack { .. } | Part::Scroll { .. } | Part::Rows(_));
        self.nodes.iter().all(|node| lays_out(&node.part))
    }

    /// The name a node's state is kept by: its key, or else its place (which a tree that changes its shape moves).
    pub fn state_key(&self, id: NodeId) -> String {
        match self.nodes.get(id).and_then(|n| n.key.as_deref()) {
            Some(key) => format!("k:{key}"),
            None => format!("#{id}"),
        }
    }

    /// The nodes under `id` (itself included), in the order they are drawn.
    pub fn under(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            let Some(node) = self.nodes.get(at) else { continue };
            out.push(at);
            let mut children = node.part.children();
            children.reverse();
            stack.extend(children);
        }
        out
    }
}

/// What the app keeps of a view by itself across renders, by node ([`Tree::state_key`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewState {
    /// The tab shown, by tabs.
    pub tabs: HashMap<String, String>,
    /// Whether a disclosure is open, or a group collapsed.
    pub open: HashMap<String, bool>,
    /// The text typed in a field, or the option picked in a select.
    pub texts: HashMap<String, String>,
    /// Whether a checkbox is checked.
    pub checks: HashMap<String, bool>,
}

/// A `ui-event` (protocol's `PluginUiEvent`): what the person did, from the node of `key`.
pub fn event(action: &str, key: Option<&str>, value: Value) -> Value {
    let mut e = json!({"action": action, "value": value});
    if let Some(key) = key {
        e["key"] = key.into();
    }
    e
}

impl ViewState {
    /// The tab `tabs` (the node `id`) shows: the one picked, or else the tree's.
    pub fn tab(&self, tree: &Tree, id: NodeId) -> Option<String> {
        let Some(Part::Tabs { tabs, selected, .. }) = tree.nodes.get(id).map(|n| &n.part) else {
            return None;
        };
        let picked = self
            .tabs
            .get(&tree.state_key(id))
            .filter(|p| tabs.iter().any(|t| &t.id == *p));
        Some(picked.cloned().unwrap_or_else(|| selected.clone()))
    }

    /// Picks `tab` of the tabs `id`: the event its `on-change` sends, if it has one.
    pub fn pick_tab(&mut self, tree: &Tree, id: NodeId, tab: &str) -> Option<Value> {
        self.tabs.insert(tree.state_key(id), tab.to_owned());
        match tree.nodes.get(id).map(|n| &n.part) {
            Some(Part::Tabs {
                on_change: Some(action),
                ..
            }) => Some(event(
                action,
                tree.nodes[id].key.as_deref(),
                json!({"tag": "text", "val": tab}),
            )),
            _ => None,
        }
    }

    /// Whether the disclosure `id` is open (or the group `id` not collapsed).
    pub fn is_open(&self, tree: &Tree, id: NodeId) -> bool {
        let given = match tree.nodes.get(id).map(|n| &n.part) {
            Some(Part::Disclosure { open, .. }) => *open,
            Some(Part::Group { collapsed, .. }) => !*collapsed,
            _ => false,
        };
        self.open.get(&tree.state_key(id)).copied().unwrap_or(given)
    }

    /// Opens or closes the disclosure (or group) `id`: no event.
    pub fn toggle(&mut self, tree: &Tree, id: NodeId) {
        let open = self.is_open(tree, id);
        self.open.insert(tree.state_key(id), !open);
    }

    /// The text of the field (or the value of the select) `id`: what was typed, or else the tree's.
    pub fn text(&self, tree: &Tree, id: NodeId) -> String {
        if let Some(t) = self.texts.get(&tree.state_key(id)) {
            return t.clone();
        }
        match tree.nodes.get(id).map(|n| &n.part) {
            Some(Part::Field { value, .. } | Part::Select { value, .. }) => value.clone(),
            _ => String::new(),
        }
    }

    /// The text of the field `id` is now `text` (typed): no event. The one its `on-change` sends once the typing stops
    /// is [`ViewState::change_event`].
    pub fn type_text(&mut self, tree: &Tree, id: NodeId, text: &str) {
        self.texts.insert(tree.state_key(id), text.to_owned());
    }

    /// The event the `on-change` of the field or select `id` sends with its text now, if it has one.
    pub fn change_event(&self, tree: &Tree, id: NodeId) -> Option<Value> {
        match tree.nodes.get(id).map(|n| &n.part) {
            Some(
                Part::Field {
                    on_change: Some(action),
                    ..
                }
                | Part::Select {
                    on_change: Some(action),
                    ..
                },
            ) => Some(event(
                action,
                tree.nodes[id].key.as_deref(),
                json!({"tag": "text", "val": self.text(tree, id)}),
            )),
            _ => None,
        }
    }

    /// Picks `value` of the select `id`: the event its `on-change` sends, if it has one.
    pub fn pick(&mut self, tree: &Tree, id: NodeId, value: &str) -> Option<Value> {
        self.type_text(tree, id, value);
        self.change_event(tree, id)
    }

    /// Whether the checkbox `id` is checked.
    pub fn checked(&self, tree: &Tree, id: NodeId) -> bool {
        let given = matches!(
            tree.nodes.get(id).map(|n| &n.part),
            Some(Part::Checkbox { checked: true, .. })
        );
        self.checks.get(&tree.state_key(id)).copied().unwrap_or(given)
    }

    /// Checks or unchecks the checkbox `id`: the event its `on-change` sends, if it has one.
    pub fn toggle_check(&mut self, tree: &Tree, id: NodeId) -> Option<Value> {
        let now = !self.checked(tree, id);
        self.checks.insert(tree.state_key(id), now);
        match tree.nodes.get(id).map(|n| &n.part) {
            Some(Part::Checkbox {
                on_change: Some(action),
                ..
            }) => Some(event(
                action,
                tree.nodes[id].key.as_deref(),
                json!({"tag": "flag", "val": now}),
            )),
            _ => None,
        }
    }

    /// The event of the button (or the row, the menu's item `item`) `id` pressed.
    pub fn button_event(&self, tree: &Tree, id: NodeId, item: Option<usize>) -> Option<Value> {
        let node = tree.nodes.get(id)?;
        let action = match (&node.part, item) {
            (
                Part::Button {
                    action,
                    disabled: false,
                    ..
                },
                None,
            ) => action,
            (
                Part::Row {
                    action: Some(action), ..
                },
                None,
            ) => action,
            (Part::Menu { items, .. }, Some(i)) => &items.get(i).filter(|i| !i.disabled)?.action,
            _ => return None,
        };
        Some(event(action, node.key.as_deref(), json!({"tag": "none"})))
    }

    /// The event the form `id` sends: the values of the fields, selects and checkboxes in it, by name, typed (a field's
    /// and a select's as text, a checkbox's as a flag), in the order they are drawn.
    pub fn form_event(&self, tree: &Tree, id: NodeId) -> Option<Value> {
        let node = tree.nodes.get(id)?;
        let Part::Form { action, .. } = &node.part else {
            return None;
        };
        let fields: Vec<Value> = tree
            .under(id)
            .into_iter()
            .filter_map(|at| match &tree.nodes[at].part {
                Part::Field { name, .. } | Part::Select { name, .. } => {
                    Some(json!([name, {"tag": "text", "val": self.text(tree, at)}]))
                }
                Part::Checkbox { name, .. } => Some(json!([name, {"tag": "flag", "val": self.checked(tree, at)}])),
                _ => None,
            })
            .collect();
        Some(event(
            action,
            node.key.as_deref(),
            json!({"tag": "form", "val": fields}),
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

/// What a node draws, for its tests and its accessibility: its kind and the texts it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawn {
    pub id: NodeId,
    /// The tag of its part, or "unknown".
    pub kind: &'static str,
    pub texts: Vec<String>,
}

fn tag_of(part: &Part) -> &'static str {
    match part {
        Part::Stack { .. } => "stack",
        Part::Scroll { .. } => "scroll",
        Part::Section { .. } => "section",
        Part::Divider => "divider",
        Part::Text { .. } => "text",
        Part::Markdown(_) => "markdown",
        Part::Code { .. } => "code",
        Part::Diff(_) => "diff",
        Part::Image { .. } => "image",
        Part::Badge { .. } => "badge",
        Part::Icon(_) => "icon",
        Part::Time { .. } => "time",
        Part::Progress { .. } => "progress",
        Part::Empty { .. } => "empty",
        Part::Callout { .. } => "callout",
        Part::Button { .. } => "button",
        Part::Link { .. } => "link",
        Part::Menu { .. } => "menu",
        Part::Tabs { .. } => "tabs",
        Part::Disclosure { .. } => "disclosure",
        Part::Form { .. } => "form",
        Part::Field { .. } => "field",
        Part::Select { .. } => "select",
        Part::Checkbox { .. } => "checkbox",
        Part::Rows(_) => "rows",
        Part::Row { .. } => "row",
        Part::Table { .. } => "table",
        Part::Board { .. } => "board",
        Part::Terminal(_) => "terminal",
        Part::Transcript(_) => "transcript",
        Part::MessageInput { .. } => "message-input",
        Part::Group { .. } => "group",
        Part::SessionItem(_) => "session-item",
        Part::WorktreeItem(_) => "worktree-item",
        Part::Unknown(_) => "unknown",
    }
}

/// The texts a part shows by itself (not those of the nodes it holds), as this app draws them: `time_text` says a time.
pub fn texts_of(part: &Part, state_tab: Option<&str>, time_text: &dyn Fn(u64, TimeFormat) -> String) -> Vec<String> {
    let some = |s: &Option<String>| s.iter().cloned().collect::<Vec<_>>();
    match part {
        Part::Section { title, .. } => vec![title.clone()],
        Part::Text { text, .. } | Part::Markdown(text) | Part::Diff(text) | Part::Code { text, .. } => {
            vec![text.clone()]
        }
        Part::Image { alt, .. } => vec![alt.clone()],
        Part::Badge { label, .. } | Part::Link { label, .. } => vec![label.clone()],
        Part::Button { label, .. } | Part::Menu { label, .. } => {
            if label.is_empty() {
                Vec::new()
            } else {
                vec![label.clone()]
            }
        }
        Part::Time { at, format } => vec![time_text(*at, *format)],
        Part::Progress { label, .. } => some(label),
        Part::Empty { title, body, .. } => std::iter::once(title.clone()).chain(some(body)).collect(),
        Part::Callout { title, body, .. } => some(title).into_iter().chain([body.clone()]).collect(),
        Part::Tabs { tabs, .. } => tabs
            .iter()
            .map(|t| match &t.badge {
                Some(b) => format!("{} {b}", t.label),
                None => t.label.clone(),
            })
            .chain(state_tab.map(str::to_owned).into_iter().filter(|_| false))
            .collect(),
        Part::Disclosure { summary, .. } => vec![summary.clone()],
        Part::Form { submit_label, .. } => vec![submit_label.clone()],
        Part::Field { label, .. } | Part::Select { label, .. } | Part::Checkbox { label, .. } => vec![label.clone()],
        Part::Row { title, subtitle, .. } => std::iter::once(title.clone()).chain(some(subtitle)).collect(),
        Part::Table { columns, .. } => columns.iter().map(|c| c.label.clone()).collect(),
        Part::Board { columns, .. } => columns.iter().map(|c| c.title.clone()).collect(),
        Part::Group { title, .. } => vec![title.clone()],
        Part::Unknown(_) => vec![UNKNOWN_PART.to_owned()],
        Part::Stack { .. }
        | Part::Scroll { .. }
        | Part::Divider
        | Part::Icon(_)
        | Part::Rows(_)
        | Part::Terminal(_)
        | Part::Transcript(_)
        | Part::MessageInput { .. }
        | Part::SessionItem(_)
        | Part::WorktreeItem(_) => Vec::new(),
    }
}

/// What the tree draws now, node by node from the root, in the order it is drawn: the nodes a closed disclosure, a
/// collapsed group or a tab not shown holds are left out, as they are not drawn.
pub fn drawn(tree: &Tree, state: &ViewState, time_text: &dyn Fn(u64, TimeFormat) -> String) -> Vec<Drawn> {
    let mut out = Vec::new();
    let Some(root) = tree.root() else { return out };
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let part = &tree.nodes[id].part;
        let tab = state.tab(tree, id);
        out.push(Drawn {
            id,
            kind: tag_of(part),
            texts: texts_of(part, tab.as_deref(), time_text),
        });
        let mut children = match part {
            Part::Disclosure { .. } | Part::Group { .. } if !state.is_open(tree, id) => Vec::new(),
            Part::Tabs { tabs, .. } => tabs
                .iter()
                .filter(|t| Some(&t.id) == tab.as_ref())
                .map(|t| t.child)
                .collect(),
            _ => part.children(),
        };
        children.reverse();
        stack.extend(children);
    }
    out
}

/// A time of a part (`at`: ms since the epoch) as this app says it, `now` being now and `offset` the seconds east of UTC
/// of where it runs.
pub fn time_text(at: u64, format: TimeFormat, now: f64, offset: i64) -> String {
    let at = at as f64;
    match format {
        TimeFormat::Relative => crate::usage::relative_time_in(at, now, offset),
        TimeFormat::Date => crate::local_time::date_time(at, offset)
            .split(' ')
            .next()
            .unwrap_or_default()
            .to_owned(),
        TimeFormat::DateTime => crate::local_time::date_time(at, offset),
        TimeFormat::TimeOfDay => crate::local_time::clock_time(at, offset),
    }
}
