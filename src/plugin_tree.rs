// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A view's tree of a plugin of plugin API 2 (WIT gasho:plugin@2.0.0, interface `parts`, revision 1), as this app draws
//! it: read from the JSON every part's tree comes as (protocol's `PluginTree`, jco's shape: a variant is `{"tag",
//! "val"}`, a record's fields in camelCase, an enum in WIT's kebab-case, an option its value or left out). The app part
//! gives its tree in that shape too (gasho-wasm-host's `tree::check`), so a tree is drawn the same from whichever part.
//!
//! What the app does by itself (the tab shown, a disclosure open, the text typed, a box checked, the option picked)
//! is kept by the node's key across renders ([`ViewState`]), until the part gives another value ([`ViewState::follow`]);
//! what the person does goes to the part as a `ui-event` (protocol's `PluginUiEvent`), built here
//! ([`ViewState::button_event`], [`ViewState::form_event`], …). A part this app does not draw (a newer revision's) is
//! [`Part::Unknown`], drawn as a frame that says so ([`UNKNOWN_PART`]).
//!
//! [`Part`] is what this app draws, and not revision 1 as it is written: what a press does ([`Press`]), an icon with its
//! tone and what it says ([`Icon`]), why a button is disabled (`tooltip`), are of the shape the next revision
//! (4rtofl/Gasho.Epic#1677) has too, and revision 1 is read into it.

use std::collections::{HashMap, VecDeque};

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

/// What the person drops in a group.
#[derive(Debug, Clone, PartialEq)]
pub enum Dropped {
    Session(SessionRef),
    Worktree(WorktreeRef),
}

/// The conversation a view shows: that of one session, once, and its message box.
#[derive(Debug, Clone, PartialEq)]
pub struct Talk {
    pub session: SessionRef,
    /// The `transcript` that shows it, and the `message-input` that sends to it.
    pub transcript: Option<NodeId>,
    pub input: Option<NodeId>,
}

/// Where a press leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Opened outside Gasho: an https URL ([`Target::url`]).
    Url(String),
}

impl Target {
    /// The URL to open, of one that may be.
    pub fn url(&self) -> Option<&str> {
        let Target::Url(url) = self;
        let https = url.get(..8).is_some_and(|start| start.eq_ignore_ascii_case("https://"));
        https.then_some(url.as_str())
    }
}

/// What a press does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Press {
    /// Sends the part an event of this action.
    Action(String),
    Open(Target),
    /// Copies this text.
    Copy(String),
}

/// One of Gasho's icons, by its name ([`ICONS`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub name: String,
    /// The color of the text around it (none), or of a tone.
    pub tone: Option<Tone>,
    /// What it says as it is pointed at; an ornament without.
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuItem {
    pub label: String,
    pub press: Press,
    pub icon: Option<String>,
    /// A second line: what it does, or why it is disabled.
    pub hint: Option<String>,
    pub danger: bool,
    pub disabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuEntry {
    Item(MenuItem),
    /// Over the items after it.
    Heading(String),
    Divider,
}

impl MenuEntry {
    /// The item it is, of one that can be pressed.
    pub fn item(&self) -> Option<&MenuItem> {
        match self {
            MenuEntry::Item(item) if !item.disabled => Some(item),
            _ => None,
        }
    }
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

/// A part of a view (WIT `parts.part`), as this app draws it.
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
    Icon(Icon),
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
        press: Press,
        style: ButtonStyle,
        icon: Option<String>,
        /// Shown as it is pointed at; of a disabled one, why.
        tooltip: Option<String>,
        disabled: bool,
        confirm: Option<String>,
    },
    Link {
        label: String,
        press: Press,
    },
    Menu {
        label: String,
        icon: Option<String>,
        tooltip: Option<String>,
        disabled: bool,
        entries: Vec<MenuEntry>,
    },
    Tabs {
        tabs: Vec<Tab>,
        selected: String,
        on_change: Option<String>,
    },
    Disclosure {
        summary: String,
        icon: Option<Icon>,
        open: bool,
        /// At the end of the summary, also while it is closed.
        trailing: Vec<NodeId>,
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
        press: Option<Press>,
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

/// The names of Gasho's icons a plugin may use, as gasho-web draws them (its `plugins/tree/icons.tsx`).
pub const ICONS: [&str; 62] = [
    "alert-triangle",
    "archive",
    "arrow-down",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "bell",
    "book-open",
    "bot",
    "bug",
    "calendar",
    "check",
    "chevron-down",
    "chevron-right",
    "circle-check",
    "circle-x",
    "clipboard",
    "clock",
    "code",
    "copy",
    "download",
    "ellipsis",
    "external-link",
    "eye",
    "file",
    "file-text",
    "filter",
    "flag",
    "folder",
    "git-branch",
    "git-commit",
    "git-merge",
    "git-pull-request",
    "globe",
    "heart",
    "home",
    "info",
    "link",
    "list",
    "lock",
    "message-square",
    "minus",
    "pencil",
    "pin",
    "play",
    "plus",
    "refresh",
    "refresh-cw",
    "search",
    "send",
    "settings",
    "sparkles",
    "square",
    "star",
    "tag",
    "terminal",
    "trash",
    "upload",
    "user",
    "warning",
    "x",
    "zap",
];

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
    /// By node: what its state is kept by ([`Tree::state_key`]), and the node that holds it.
    keys: Vec<String>,
    parents: Vec<Option<NodeId>>,
    by_key: HashMap<String, NodeId>,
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

fn icon(name: &str) -> Icon {
    Icon {
        name: name.to_owned(),
        tone: None,
        label: None,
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
        "icon" => Part::Icon(icon(val.as_str()?)),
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
            press: Press::Action(s(val, "action")),
            style: match val.get("style").and_then(Value::as_str) {
                Some("primary") => ButtonStyle::Primary,
                Some("ghost") => ButtonStyle::Ghost,
                Some("danger") => ButtonStyle::Danger,
                _ => ButtonStyle::Secondary,
            },
            icon: opt_s(val, "icon"),
            tooltip: None,
            disabled: b(val, "disabled"),
            confirm: opt_s(val, "confirm"),
        },
        "link" => Part::Link {
            label: s(val, "label"),
            press: Press::Open(Target::Url(s(val, "url"))),
        },
        "menu" => Part::Menu {
            label: s(val, "label"),
            icon: opt_s(val, "icon"),
            tooltip: None,
            disabled: false,
            entries: val
                .get("items")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|i| {
                            MenuEntry::Item(MenuItem {
                                label: s(i, "label"),
                                press: Press::Action(s(i, "action")),
                                icon: opt_s(i, "icon"),
                                hint: None,
                                danger: b(i, "danger"),
                                disabled: b(i, "disabled"),
                            })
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
            icon: None,
            open: b(val, "open"),
            trailing: Vec::new(),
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
            press: opt_s(val, "action").map(Press::Action),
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
            | Part::Form { children, .. }
            | Part::Group { children, .. }
            | Part::Rows(children) => children.clone(),
            Part::Scroll { child, .. } => vec![*child],
            Part::Section { trailing, children, .. } | Part::Disclosure { trailing, children, .. } => {
                trailing.iter().chain(children).copied().collect()
            }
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
        let mut parents = vec![None; nodes.len()];
        for (i, node) in nodes.iter().enumerate() {
            for c in node.part.children() {
                if c >= i || parents[c].is_some() {
                    return Err(BAD_TREE.into());
                }
                parents[c] = Some(i);
            }
        }
        let mut by_key = HashMap::with_capacity(nodes.len());
        let mut keys = Vec::with_capacity(nodes.len());
        // How many of each key there were, to go on from.
        let mut times: HashMap<String, usize> = HashMap::new();
        for (i, node) in nodes.iter().enumerate() {
            let named = match &node.key {
                Some(key) => format!("k:{key}"),
                None => format!("#{i}"),
            };
            // Two of the same key, which a plugin is not to give, are kept apart all the same.
            let mut key = named.clone();
            if by_key.contains_key(&key) {
                let before = times.entry(named.clone()).or_default();
                while by_key.contains_key(&key) {
                    *before += 1;
                    key = format!("{named} {before}");
                }
            }
            by_key.insert(key.clone(), i);
            keys.push(key);
        }
        Ok(Tree {
            nodes,
            keys,
            parents,
            by_key,
        })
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

    fn part(&self, id: NodeId) -> Option<&Part> {
        self.nodes.get(id).map(|n| &n.part)
    }

    /// The name a node's state is kept by: its key, or else its place (which a tree that changes its shape moves).
    pub fn state_key(&self, id: NodeId) -> &str {
        self.keys.get(id).map_or("", String::as_str)
    }

    /// The node kept by `key` ([`Tree::state_key`]).
    pub fn node_of(&self, key: &str) -> Option<NodeId> {
        self.by_key.get(key).copied()
    }

    /// The nodes that hold `id`, the innermost first.
    pub fn holding(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let parent = |id: NodeId| self.parents.get(id).copied().flatten();
        std::iter::successors(parent(id), move |&at| parent(at))
    }

    /// The child of `holder` that is `id` or holds it.
    pub fn child_with(&self, holder: NodeId, id: NodeId) -> Option<NodeId> {
        let mut child = id;
        for at in self.holding(id) {
            if at == holder {
                return Some(child);
            }
            child = at;
        }
        None
    }

    /// The conversation the view shows: that of the session its first `transcript` or `message-input` names, in the order
    /// they are drawn. The others, of that session again or of another, show none.
    pub fn talk(&self) -> Option<Talk> {
        let mut talk: Option<Talk> = None;
        for id in self.under(self.root()?) {
            let (session, input) = match &self.nodes[id].part {
                Part::Transcript(session) => (session, false),
                Part::MessageInput { session, .. } => (session, true),
                _ => continue,
            };
            let talk = talk.get_or_insert_with(|| Talk {
                session: session.clone(),
                transcript: None,
                input: None,
            });
            if talk.session == *session {
                let place = if input { &mut talk.input } else { &mut talk.transcript };
                place.get_or_insert(id);
            }
        }
        talk
    }

    /// Where the card kept by its node's key `card` is on the board `id`: its column, and its place there.
    pub fn card_at(&self, id: NodeId, card: &str) -> Option<(usize, usize)> {
        let Part::Board { columns, .. } = self.part(id)? else {
            return None;
        };
        (columns.iter().enumerate()).find_map(|(at, column)| Some((at, self.card_in(column, card)?)))
    }

    fn card_in(&self, column: &BoardColumn, card: &str) -> Option<usize> {
        (column.cards.iter()).position(|&id| self.nodes[id].key.as_deref() == Some(card))
    }

    /// The cards of the board `id`, column by column, with `card` at the place `index` of the column `to` among its
    /// others.
    pub fn cards_with(&self, id: NodeId, card: &str, (to, index): (usize, usize)) -> Vec<Vec<NodeId>> {
        let Some(Part::Board { columns, .. }) = self.part(id) else {
            return Vec::new();
        };
        let mut cards: Vec<Vec<NodeId>> = columns.iter().map(|column| column.cards.clone()).collect();
        if let Some((from, at)) = self.card_at(id, card)
            && to < cards.len()
        {
            let moved = cards[from].remove(at);
            let index = index.min(cards[to].len());
            cards[to].insert(index, moved);
        }
        cards
    }

    /// The form the field `id` is in: the innermost.
    pub fn form_of(&self, id: NodeId) -> Option<NodeId> {
        self.holding(id)
            .find(|&at| matches!(self.nodes[at].part, Part::Form { .. }))
    }

    /// What pressing the button, the link or the row `id` does (or the menu's entry `item`): none while it cannot be
    /// pressed.
    pub fn press_of(&self, id: NodeId, item: Option<usize>) -> Option<&Press> {
        match (self.part(id)?, item) {
            (
                Part::Button {
                    press, disabled: false, ..
                }
                | Part::Link { press, .. },
                None,
            ) => Some(press),
            (Part::Row { press, .. }, None) => press.as_ref(),
            (
                Part::Menu {
                    entries,
                    disabled: false,
                    ..
                },
                Some(i),
            ) => entries.get(i)?.item().map(|item| &item.press),
            _ => None,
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

/// What the person made of a view that the app keeps by itself across renders, by node ([`Tree::state_key`]): until the
/// part gives another value than it gave before ([`ViewState::follow`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewState {
    /// The tab shown, by tabs.
    pub tabs: HashMap<String, String>,
    /// Whether a disclosure is open, a group not collapsed, or the lines a code folds are shown.
    pub open: HashMap<String, bool>,
    /// The text typed in a field, or the option picked in a select.
    pub texts: HashMap<String, String>,
    /// Whether a checkbox is checked.
    pub checks: HashMap<String, bool>,
    /// The texts of a field its part was told of and has not given back yet, the last one last, each with how many
    /// presses there were before it.
    told: HashMap<String, VecDeque<(String, u64)>>,
    /// How many presses (of a button, a row, a form) were sent to the part.
    presses: u64,
}

/// The most texts of a field kept as told.
const TOLD: usize = 32;

/// The value a part gives a node that the person can change.
#[derive(PartialEq)]
enum Given<'a> {
    Tab(&'a str),
    Open(bool),
    Text(&'a str),
    Check(bool),
}

/// What `tree` gives the node kept by `key`.
fn given_by<'a>(tree: &'a Tree, key: &str) -> Option<Given<'a>> {
    given(tree.part(tree.node_of(key)?)?)
}

fn given(part: &Part) -> Option<Given<'_>> {
    Some(match part {
        Part::Tabs { selected, .. } => Given::Tab(selected),
        Part::Disclosure { open, .. } => Given::Open(*open),
        Part::Group { collapsed, .. } => Given::Open(!collapsed),
        Part::Code { .. } => Given::Open(false),
        Part::Field { value, .. } | Part::Select { value, .. } => Given::Text(value),
        Part::Checkbox { checked, .. } => Given::Check(*checked),
        _ => return None,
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

impl ViewState {
    /// The part gave `new` in the place of `old`: a value it gives now and did not before takes the place of what the
    /// person made of it, and so does what is kept of a node that is gone go. A text the part was told of and only gives
    /// back is not another: what was typed after it stays.
    pub fn follow(&mut self, old: &Tree, new: &Tree) {
        let same = |key: &str| {
            let now = given_by(new, key);
            now.is_some() && given_by(old, key) == now
        };
        self.tabs.retain(|key, _| same(key));
        self.open.retain(|key, _| same(key));
        self.checks.retain(|key, _| same(key));
        let told = &mut self.told;
        self.texts.retain(|key, _| {
            if same(key) {
                return true;
            }
            let given_back = match given_by(new, key) {
                Some(Given::Text(text)) => {
                    (told.get(key)).and_then(|told| told.iter().rposition(|(said, _)| said == text))
                }
                _ => None,
            };
            if let (Some(at), Some(told)) = (given_back, told.get_mut(key)) {
                told.drain(..=at);
            }
            given_back.is_some()
        });
        let texts = &self.texts;
        self.told.retain(|key, _| texts.contains_key(key));
    }

    /// The tab `tabs` (the node `id`) shows: the one picked, or else the tree's, or the first where it has none of that
    /// name.
    pub fn tab(&self, tree: &Tree, id: NodeId) -> Option<String> {
        let Some(Part::Tabs { tabs, selected, .. }) = tree.nodes.get(id).map(|n| &n.part) else {
            return None;
        };
        let there = |tab: &&String| tabs.iter().any(|t| &t.id == *tab);
        let picked = (self.tabs.get(tree.state_key(id)).filter(there)).or(Some(selected).filter(there));
        picked.or(tabs.first().map(|t| &t.id)).cloned()
    }

    /// Picks `tab` of the tabs `id`: the event its `on-change` sends, if it has one.
    pub fn pick_tab(&mut self, tree: &Tree, id: NodeId, tab: &str) -> Option<Value> {
        self.tabs.insert(tree.state_key(id).to_owned(), tab.to_owned());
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

    /// Whether the disclosure `id` is open (or the group `id` not collapsed, or all of the code `id` shown).
    pub fn is_open(&self, tree: &Tree, id: NodeId) -> bool {
        let given = matches!(tree.part(id).and_then(given), Some(Given::Open(true)));
        self.open.get(tree.state_key(id)).copied().unwrap_or(given)
    }

    /// Opens or closes the disclosure (or group, or folded code) `id`: no event.
    pub fn toggle(&mut self, tree: &Tree, id: NodeId) {
        let open = self.is_open(tree, id);
        self.open.insert(tree.state_key(id).to_owned(), !open);
    }

    /// The text of the field (or the value of the select) `id`: what was typed, or else the tree's.
    pub fn text(&self, tree: &Tree, id: NodeId) -> String {
        if let Some(t) = self.texts.get(tree.state_key(id)) {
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
        self.texts.insert(tree.state_key(id).to_owned(), text.to_owned());
    }

    /// The part is told of the text of the field `id` as it is now.
    pub fn tell(&mut self, tree: &Tree, id: NodeId) {
        let text = self.text(tree, id);
        let told = self.told.entry(tree.state_key(id).to_owned()).or_default();
        if told.len() == TOLD {
            told.pop_front();
        }
        told.push_back((text, self.presses));
    }

    /// A press is sent to the part.
    pub fn press_sent(&mut self) {
        self.presses += 1;
    }

    /// The press sent last was answered: a text given from now on is what the part made of it, even one that was typed
    /// before it.
    pub fn press_answered(&mut self) {
        let presses = self.presses;
        self.told.retain(|_, told| {
            told.retain(|(_, before)| *before == presses);
            !told.is_empty()
        });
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
        self.tell(tree, id);
        self.change_event(tree, id)
    }

    /// Whether the checkbox `id` is checked.
    pub fn checked(&self, tree: &Tree, id: NodeId) -> bool {
        let given = matches!(
            tree.nodes.get(id).map(|n| &n.part),
            Some(Part::Checkbox { checked: true, .. })
        );
        self.checks.get(tree.state_key(id)).copied().unwrap_or(given)
    }

    /// Checks or unchecks the checkbox `id`: the event its `on-change` sends, if it has one.
    pub fn toggle_check(&mut self, tree: &Tree, id: NodeId) -> Option<Value> {
        let now = !self.checked(tree, id);
        self.checks.insert(tree.state_key(id).to_owned(), now);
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

    /// The event of the button (or the row, the menu's entry `item`) `id` pressed, of one that sends its part an action.
    pub fn button_event(&self, tree: &Tree, id: NodeId, item: Option<usize>) -> Option<Value> {
        let Press::Action(action) = tree.press_of(id, item)? else {
            return None;
        };
        Some(event(action, tree.nodes[id].key.as_deref(), json!({"tag": "none"})))
    }

    /// The event the form `id` sends: the values of the fields, selects and checkboxes in it, by name, typed (a field's
    /// and a select's as text, a checkbox's as a flag), in the order they are drawn. Those of a form in it are that
    /// one's.
    pub fn form_event(&self, tree: &Tree, id: NodeId) -> Option<Value> {
        let node = tree.nodes.get(id)?;
        let Part::Form { action, .. } = &node.part else {
            return None;
        };
        let fields: Vec<Value> = tree
            .under(id)
            .into_iter()
            .filter(|&at| tree.form_of(at) == Some(id))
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
            Part::Disclosure { trailing, .. } if !state.is_open(tree, id) => trailing.clone(),
            Part::Group { .. } if !state.is_open(tree, id) => Vec::new(),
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

/// When a time of a part says something else than it does at `now` (ms since the epoch): only one said from now does.
pub fn time_changes(at: u64, format: TimeFormat, now: f64, offset: i64) -> Option<f64> {
    (format == TimeFormat::Relative).then(|| crate::usage::relative_time_changes_in(at as f64, now, offset))
}

/// The first `max` lines of `text`, and how many come after them: none where there are no more.
pub fn folded(text: &str, max: Option<u32>) -> Option<(&str, usize)> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    let max = usize::try_from(max?).ok()?;
    let more = (text.split('\n').count()).checked_sub(max).filter(|&more| more > 0)?;
    let end = max.checked_sub(1).and_then(|last| text.match_indices('\n').nth(last));
    Some((&text[..end.map_or(0, |(at, _)| at)], more))
}

/// `typed` as a field of numbers takes it: its digits, a sign before them and one point, those of full width (as a
/// Japanese keyboard types them) made plain, and nothing else.
pub fn number_text(typed: &str) -> String {
    let mut number = String::new();
    for c in typed.chars() {
        let c = match c {
            '０'..='９' => char::from(b'0' + (c as u32 - '０' as u32) as u8),
            '．' | '。' => '.',
            '－' | 'ー' | '−' => '-',
            c => c,
        };
        let taken = match c {
            '0'..='9' => true,
            '-' => number.is_empty(),
            '.' => !number.contains('.'),
            _ => false,
        };
        if taken {
            number.push(c);
        }
    }
    number
}
