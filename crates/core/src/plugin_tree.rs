// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A view's tree of a plugin of plugin API 2 (WIT gasho:plugin, interfaces `parts`, revision 1, and `parts-2`, revision
//! 2), as this app draws it: read from the JSON every part's tree comes as (protocol's `PluginTree` and `PluginTree2`,
//! jco's shape: a variant is `{"tag", "val"}`, a record's fields in camelCase, an enum in WIT's kebab-case, an option its
//! value or left out). The app part gives its tree in that shape too (gasho-wasm-host's `tree::check`), so a tree is
//! drawn the same from whichever part.
//!
//! [`Part`] is of revision 2's shape, and revision 1 is read into it ([`Tree::read`]): one code draws both, and what
//! revision 2 adds is off in a tree of revision 1.
//!
//! What the app does by itself (the tab shown, a disclosure open, the text typed, a box checked, the option picked)
//! is kept by the node ([`Tree::state_key`]) across renders ([`ViewState`]), until the part gives another value
//! ([`ViewState::follow`]); what the person does goes to the part as a `ui-event` (protocol's `PluginUiEvent`), built
//! here ([`ViewState::button_event`], [`ViewState::form_event`], …). A part this app does not draw (a newer revision's)
//! is [`Part::Unknown`], drawn as a frame that says so ([`unknown_part`]).

mod icons;
mod names;
mod picking;
mod read;
mod shortcut;
mod state;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use serde_json::Value;

pub use icons::ICONS;
use names::{Names, Spot};
pub use picking::{Picking, Pointed};
pub(crate) use read::tone;
pub use read::{PARTS, PARTS_2};
pub use shortcut::{key_name, same_key};
pub use state::{Sent, ViewState, event, range_problem};

use crate::i18n;

/// The newest revision of the parts this app draws, which it tells the plugins.
pub const REVISION: u32 = 2;

/// What a part this app does not draw shows.
pub fn unknown_part() -> Cow<'static, str> {
    i18n::text("plugins-view-unknown-part")
}

/// Why a tree cannot be drawn.
pub fn bad_tree() -> String {
    i18n::text("plugins-view-bad-tree").into()
}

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
    /// The purple of a merged pull request.
    Merged,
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
    /// In letters of one width.
    Mono,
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
    /// How long until then, and how long since then: they move by the second.
    Remaining,
    Elapsed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldKind {
    #[default]
    Text,
    Multiline,
    Number,
    Search,
    Date,
}

/// What a split shows where its place has no room for both of its parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitNarrow {
    SideAbove,
    #[default]
    SideBelow,
    MainOnly,
    SideOnly,
}

/// What sends a form besides its button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SubmitOn {
    #[default]
    Button,
    Enter,
    /// ⌘+Enter, or Ctrl+Enter.
    ModEnter,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SessionRef {
    pub machine: String,
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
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

/// What a place is opened with: names and their values.
pub type Params = Vec<(String, String)>;

/// Where a press leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// A page of the plugin, by its id.
    Page {
        id: String,
        params: Params,
    },
    /// A panel of the plugin, beside what the view shows with.
    Panel {
        id: String,
        params: Params,
    },
    SessionPanel {
        session: SessionRef,
        panel: String,
        params: Params,
    },
    WorktreeView {
        worktree: WorktreeRef,
        view: String,
        params: Params,
    },
    Session(SessionRef),
    /// Opened outside Gasho: an https or http URL ([`Target::url`]).
    Url(String),
    /// A screen of Gasho's own, by its name.
    Gasho(String),
}

impl Target {
    /// The URL to open, of one that may be.
    pub fn url(&self) -> Option<&str> {
        let Target::Url(url) = self else { return None };
        let starts = |with: &str| (url.get(..with.len())).is_some_and(|start| start.eq_ignore_ascii_case(with));
        (starts("https://") || starts("http://")).then_some(url.as_str())
    }

    /// Whether there is somewhere to go: anywhere but a URL that is not opened.
    pub fn leads(&self) -> bool {
        !matches!(self, Target::Url(_)) || self.url().is_some()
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

impl Press {
    /// Whether it does anything: one that leads nowhere does not.
    pub fn does(&self) -> bool {
        !matches!(self, Press::Open(target) if !target.leads())
    }
}

/// What the person is asked before a press does anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirm {
    pub text: String,
    pub detail: Option<String>,
    /// The label of the button that goes on: that of the part without.
    pub button: Option<String>,
}

/// A key that presses a button while the view shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub key: String,
    /// How long it has to be held, ms: 0 for at once.
    pub hold_ms: u32,
}

/// One of Gasho's icons, by its name ([`ICONS`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub name: String,
    /// Of a tone; a neutral one is as muted as an ornament.
    pub tone: Tone,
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
    /// Whether it is on, of one of several to choose from.
    pub checked: Option<bool>,
    pub danger: bool,
    pub disabled: bool,
    pub confirm: Option<Confirm>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuEntry {
    Item(Box<MenuItem>),
    /// Over the items after it.
    Heading(String),
    /// A line that is not pressed.
    Text(String, Tone),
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
    pub icon: Option<Icon>,
    pub badge: Option<String>,
    /// None while it is not the one shown: its part gives it once it is told that it is.
    pub child: Option<NodeId>,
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
    pub icon: Option<Icon>,
    /// What it is for, shown as its title is pointed at.
    pub hint: Option<String>,
    /// The number after its title, where it is not that of its cards.
    pub count: Option<u32>,
    /// How wide it is until the person changes it.
    pub width: Option<u32>,
    pub trailing: Vec<NodeId>,
    pub cards: Vec<NodeId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub hint: Option<String>,
    /// The options of one follow each other, under its name.
    pub group: Option<String>,
    pub disabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PickerOption {
    pub value: String,
    pub label: String,
    pub hint: Option<String>,
    pub group: Option<String>,
    pub icon: Option<String>,
    /// A small round picture.
    pub image: Option<String>,
    /// A dot of this color ("#d73a4a").
    pub color: Option<String>,
    pub checked: bool,
    pub disabled: bool,
}

/// A button that opens a list to search and pick from.
#[derive(Debug, Clone, PartialEq)]
pub struct Picker {
    pub label: String,
    pub icon: Option<String>,
    pub style: ButtonStyle,
    pub tooltip: Option<String>,
    pub disabled: bool,
    pub placeholder: Option<String>,
    pub options: Vec<PickerOption>,
    pub multiple: bool,
    pub on_pick: String,
    pub on_search: Option<String>,
    pub on_open: Option<String>,
    pub on_create: Option<String>,
    pub busy: bool,
    pub more: bool,
    pub error: Option<String>,
}

/// A button of a form that sends it.
#[derive(Debug, Clone, PartialEq)]
pub struct Submit {
    pub label: String,
    pub action: String,
    pub style: ButtonStyle,
    pub icon: Option<String>,
    pub disabled: bool,
    pub confirm: Option<Confirm>,
}

/// A part of a view (WIT `parts-2.part`), as this app draws it.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Stack {
        row: bool,
        gap: Gap,
        align: Align,
        spread: bool,
        children: Vec<NodeId>,
    },
    /// Two parts side by side, `side` the narrower one.
    Split {
        main: NodeId,
        side: NodeId,
        side_first: bool,
        side_width: Option<u32>,
        /// The least width of the main part: with less beside its side, the place is narrow.
        main_width: Option<u32>,
        narrow: SplitNarrow,
    },
    Scroll {
        max_height: Option<u32>,
        /// Shows its end first, and stays there as it grows.
        follow_end: bool,
        child: NodeId,
    },
    Section {
        title: String,
        icon: Option<Icon>,
        trailing: Vec<NodeId>,
        children: Vec<NodeId>,
    },
    Card {
        tone: Tone,
        press: Option<Press>,
        /// In place of `press`: the menu or the popover that a press on it opens.
        menu: Option<NodeId>,
        selected: bool,
        tooltip: Option<String>,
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
    Markdown {
        text: String,
        /// Images shown in place of others in the text, and links that do something else than open their URL: by the
        /// URL there.
        images: Vec<(String, String)>,
        links: Vec<(String, Press)>,
        /// The person can check the items of its task lists, which this action tells.
        on_task: Option<String>,
    },
    Code {
        text: String,
        language: Option<String>,
        max_lines: Option<u32>,
        /// The lines shown are the last ones.
        from_end: bool,
        /// Lines set off, by their place in the whole text.
        tones: Vec<(u32, Tone)>,
    },
    Diff(String),
    Image {
        src: String,
        alt: String,
        max_width: Option<u32>,
        round: bool,
        press: Option<Press>,
    },
    Badge {
        label: String,
        tone: Tone,
        icon: Option<String>,
        /// A small round picture before the label.
        image: Option<String>,
        /// In place of its tone ("#d73a4a").
        color: Option<String>,
        tooltip: Option<String>,
        press: Option<Press>,
        /// Shows a × that sends this action.
        on_remove: Option<String>,
    },
    Icon(Icon),
    Time {
        at: u64,
        format: TimeFormat,
    },
    Progress {
        label: Option<String>,
        value: Option<f32>,
        tone: Tone,
    },
    Empty {
        title: String,
        body: Option<String>,
        icon: Option<Icon>,
        actions: Vec<NodeId>,
    },
    Callout {
        tone: Tone,
        /// That of its tone without; one of no name is none.
        icon: Option<Icon>,
        title: Option<String>,
        body: Option<String>,
        children: Vec<NodeId>,
        actions: Vec<NodeId>,
    },
    Button {
        label: String,
        press: Press,
        style: ButtonStyle,
        icon: Option<String>,
        /// Shown as it is pointed at; of a disabled one, why.
        tooltip: Option<String>,
        badge: Option<String>,
        /// Whether it is on, of one that turns something on and off.
        pressed: Option<bool>,
        /// What it asked for is still going on.
        busy: bool,
        disabled: bool,
        confirm: Option<Confirm>,
        shortcut: Option<Shortcut>,
    },
    Link {
        label: String,
        icon: Option<String>,
        press: Press,
    },
    Menu {
        label: String,
        icon: Option<String>,
        style: ButtonStyle,
        tooltip: Option<String>,
        disabled: bool,
        entries: Vec<MenuEntry>,
    },
    Picker(Box<Picker>),
    /// A button that opens a small window beside it, with parts in it.
    Popover {
        label: String,
        icon: Option<String>,
        style: ButtonStyle,
        tooltip: Option<String>,
        disabled: bool,
        on_open: Option<String>,
        stay_open: bool,
        children: Vec<NodeId>,
    },
    Tabs {
        tabs: Vec<Tab>,
        selected: String,
        on_change: Option<String>,
    },
    Disclosure {
        summary: String,
        icon: Option<Icon>,
        image: Option<String>,
        /// At the end of the summary, also while it is closed.
        trailing: Vec<NodeId>,
        open: bool,
        on_toggle: Option<String>,
        children: Vec<NodeId>,
    },
    /// Open over the whole app for as long as it is in the tree.
    Dialog {
        title: String,
        wide: bool,
        children: Vec<NodeId>,
        actions: Vec<NodeId>,
        on_close: Option<String>,
    },
    Form {
        children: Vec<NodeId>,
        submits: Vec<Submit>,
        trailing: Vec<NodeId>,
        submit_on: SubmitOn,
        disabled: bool,
        busy: bool,
        /// What was sent goes from its fields once it was taken.
        reset: bool,
    },
    Field {
        name: String,
        label: String,
        kind: FieldKind,
        value: String,
        placeholder: Option<String>,
        hint: Option<String>,
        error: Option<String>,
        /// In UTF-16 units.
        max_length: Option<u32>,
        min: Option<f64>,
        max: Option<f64>,
        disabled: bool,
        autofocus: bool,
        keep_draft: bool,
        on_change: Option<String>,
        on_edit: Option<String>,
    },
    Select {
        name: String,
        label: String,
        options: Vec<SelectOption>,
        value: String,
        hint: Option<String>,
        error: Option<String>,
        disabled: bool,
        on_change: Option<String>,
    },
    Checkbox {
        name: String,
        label: String,
        checked: bool,
        switch: bool,
        hint: Option<String>,
        disabled: bool,
        on_change: Option<String>,
    },
    Rows(Vec<NodeId>),
    Row {
        icon: Option<Icon>,
        title: String,
        /// A long title goes on in the next lines.
        wrap: bool,
        subtitle: Option<String>,
        /// Under the title, one after the other.
        meta: Vec<NodeId>,
        trailing: Vec<NodeId>,
        /// Under all that.
        children: Vec<NodeId>,
        press: Option<Press>,
        /// In place of `press`, as that of a card.
        menu: Option<NodeId>,
        selected: bool,
        tooltip: Option<String>,
    },
    Table {
        columns: Vec<Column>,
        rows: Vec<Vec<NodeId>>,
    },
    Board {
        columns: Vec<BoardColumn>,
        on_move: Option<String>,
    },
    Terminal {
        session: SessionRef,
        on_exit: Option<String>,
    },
    Transcript(SessionRef),
    MessageInput {
        session: SessionRef,
        placeholder: Option<String>,
        /// Shows its buttons that pick the model and the effort level.
        pickers: bool,
        autofocus: bool,
        on_sent: Option<String>,
    },
    Group {
        id: String,
        title: String,
        /// Dimmer, after the title.
        subtitle: Option<String>,
        /// Told when its heading is pointed at.
        tooltip: Option<String>,
        icon: Option<Icon>,
        collapsed: bool,
        children: Vec<NodeId>,
        on_drop: Option<String>,
        /// The worktree the 「＋」 of its heading starts a session in, in the sidebar's lists alone.
        launch: Option<WorktreeRef>,
    },
    SessionItem(SessionRef),
    WorktreeItem(WorktreeRef),
    WorktreeTab {
        view: String,
        params: Params,
        label: String,
        icon: Option<Icon>,
        badge: Option<String>,
        tooltip: Option<String>,
    },
    /// A part of a newer revision (its tag), or one whose value is not of its revision's shape.
    Unknown(String),
}

/// What a view says over its tree (WIT `parts-2.view-header`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Header {
    pub title: String,
    pub subtitle: Option<String>,
    pub icon: Option<Icon>,
    /// Where its way back leads.
    pub back: Option<Target>,
    /// At its end: buttons, a menu, a time.
    pub actions: Vec<NodeId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub part: Part,
    pub key: Option<String>,
}

/// A view's tree: a part holds only nodes before it, each at most once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tree {
    /// The last one is the root, unless it is one of the header's.
    pub nodes: Vec<Node>,
    /// Of which revision its parts are.
    pub revision: u32,
    pub header: Option<Header>,
    /// The view is as high as its place, which does not scroll.
    pub fill: bool,
    /// By node: what its state is kept by ([`Tree::state_key`]), the node that holds it, and whether it takes the height
    /// that is left ([`Tree::is_tall`]).
    keys: Vec<String>,
    parents: Vec<Option<NodeId>>,
    tall: Vec<bool>,
    by_key: HashMap<String, NodeId>,
}

/// How deep the nodes of a tree of revision 2 are at most.
const DEEPEST: usize = 64;

impl Part {
    /// The nodes it holds, each with its place there, in the order they are drawn.
    fn held(&self) -> Vec<(NodeId, Spot<'_>)> {
        fn all<'a>(ids: &'a [NodeId], spot: Spot<'a>) -> impl Iterator<Item = (NodeId, Spot<'a>)> + 'a {
            ids.iter().map(move |&id| (id, spot))
        }
        let end = Spot::Named("end");
        let menu = Spot::Named("menu");
        match self {
            Part::Stack { children, .. }
            | Part::Popover { children, .. }
            | Part::Group { children, .. }
            | Part::Rows(children)
            | Part::Empty { actions: children, .. } => all(children, Spot::Own).collect(),
            Part::Split { main, side, .. } => vec![(*main, Spot::Named("main")), (*side, Spot::Named("side"))],
            Part::Scroll { child, .. } => vec![(*child, Spot::Own)],
            Part::Section { trailing, children, .. } | Part::Disclosure { trailing, children, .. } => {
                all(trailing, end).chain(all(children, Spot::Own)).collect()
            }
            Part::Card {
                menu: opened, children, ..
            } => (opened.iter().map(|&id| (id, menu)))
                .chain(all(children, Spot::Own))
                .collect(),
            Part::Callout { children, actions, .. } | Part::Dialog { children, actions, .. } => {
                all(children, Spot::Own).chain(all(actions, end)).collect()
            }
            Part::Tabs { tabs, .. } => (tabs.iter())
                .filter_map(|tab| Some((tab.child?, Spot::In(&tab.id))))
                .collect(),
            Part::Form { children, trailing, .. } => all(children, Spot::Own).chain(all(trailing, end)).collect(),
            Part::Row {
                menu: opened,
                meta,
                trailing,
                children,
                ..
            } => (opened.iter().map(|&id| (id, menu)))
                .chain(all(meta, Spot::Named("meta")))
                .chain(all(trailing, end))
                .chain(all(children, Spot::Own))
                .collect(),
            Part::Table { rows, .. } => (rows.iter()).flat_map(|row| all(row, Spot::Own)).collect(),
            Part::Board { columns, .. } => (columns.iter())
                .flat_map(|column| {
                    all(&column.trailing, Spot::EndOf(&column.id)).chain(all(&column.cards, Spot::In(&column.id)))
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The nodes it holds, in the order they are drawn.
    pub fn children(&self) -> Vec<NodeId> {
        self.held().into_iter().map(|(id, _)| id).collect()
    }

    /// Whether what it holds can take the height that is left in it.
    fn passes_height(&self) -> bool {
        matches!(
            self,
            Part::Split { .. } | Part::Tabs { .. } | Part::Stack { row: false, .. }
        )
    }

    /// Whether it takes the height that is left where it is, whatever it holds.
    fn takes_height(&self) -> bool {
        matches!(
            self,
            Part::Scroll { max_height: None, .. }
                | Part::Terminal { .. }
                | Part::Transcript(_)
                | Part::Board { .. }
                | Part::Split { .. }
        )
    }
}

impl Tree {
    /// The tree of `v` (protocol's `PluginTree`), whose parts are of revision 1: [`Tree::read`].
    pub fn from_json(v: &Value) -> Result<Tree, String> {
        Tree::read(v, 1)
    }

    /// The tree of `v`, whose parts are of `revision`: its nodes whose parts this app does not draw are
    /// [`Part::Unknown`]. An error when it is not a tree whose parts hold only nodes before them, each at most once.
    pub fn read(v: &Value, revision: u32) -> Result<Tree, String> {
        let nodes = v.get("nodes").and_then(Value::as_array).ok_or_else(bad_tree)?;
        let nodes: Vec<Node> = nodes
            .iter()
            .map(|n| Node {
                part: Part::read(n.get("part").unwrap_or(&Value::Null), revision),
                key: n.get("key").and_then(Value::as_str).map(str::to_owned),
            })
            .collect();
        let header = match v.get("header") {
            Some(header @ Value::Object(_)) if revision >= 2 => Some(Header::read(header).ok_or_else(bad_tree)?),
            _ => None,
        };
        let fill = revision >= 2 && v.get("fill").and_then(Value::as_bool).unwrap_or_default();
        let mut parents = vec![None; nodes.len()];
        // What each node takes at most of the height that is left, if it is where it can.
        let mut could = Vec::with_capacity(nodes.len());
        for (i, node) in nodes.iter().enumerate() {
            let children = node.part.children();
            for &c in &children {
                if c >= i || parents[c].is_some() {
                    return Err(bad_tree());
                }
                parents[c] = Some(i);
            }
            could.push(node.part.takes_height() || node.part.passes_height() && children.iter().any(|&c| could[c]));
        }
        let actions: &[NodeId] = match &header {
            Some(header) => &header.actions,
            None => &[],
        };
        let mut in_header = HashSet::new();
        if (actions.iter()).any(|&at| at >= nodes.len() || parents[at].is_some() || !in_header.insert(at)) {
            return Err(bad_tree());
        }
        let root = nodes.len().checked_sub(1).filter(|root| !in_header.contains(root));
        let mut depth = vec![1; nodes.len()];
        let mut tall = vec![false; nodes.len()];
        for at in (0..nodes.len()).rev() {
            // Whether it is where it can take the height that is left.
            let can = match parents[at] {
                Some(holder) => {
                    depth[at] = depth[holder] + 1;
                    tall[holder] && nodes[holder].part.passes_height()
                }
                None => fill && root == Some(at),
            };
            if revision >= 2 && depth[at] > DEEPEST {
                return Err(bad_tree());
            }
            tall[at] = can && could[at];
        }
        let mut names = Names::new(&nodes);
        if let Some(root) = root {
            names.name(root, "root");
        }
        for (i, &at) in actions.iter().enumerate() {
            names.name(at, &format!("header {i}"));
        }
        // Those that nothing holds are not drawn.
        for at in (0..nodes.len()).filter(|&at| parents[at].is_none() && root != Some(at) && !in_header.contains(&at)) {
            names.name(at, &format!("#{at}"));
        }
        let Names { keys, by_key, .. } = names;
        Ok(Tree {
            revision,
            header,
            fill,
            keys,
            parents,
            tall,
            by_key,
            nodes,
        })
    }

    /// What the button `id`, or the item `item` of the menu `id`, asks the person before it does anything: none for one
    /// that does not ask, that asks nothing, or that cannot be pressed.
    pub fn confirm_of(&self, id: NodeId, item: Option<usize>) -> Option<&Confirm> {
        self.press_of(id, item)?;
        let confirm = match (self.part(id)?, item) {
            (Part::Button { confirm, .. }, None) => confirm.as_ref(),
            (Part::Menu { entries, .. }, Some(at)) => entries.get(at)?.item()?.confirm.as_ref(),
            _ => None,
        };
        confirm.filter(|confirm| !confirm.text.is_empty())
    }

    /// The root: the last node, unless there is a header and nothing below it.
    pub fn root(&self) -> Option<NodeId> {
        let last = self.nodes.len().checked_sub(1)?;
        let in_header = (self.header.as_ref()).is_some_and(|header| header.actions.contains(&last));
        (!in_header).then_some(last)
    }

    /// Whether there is nothing in it to see: no header, and no part, or none but those that only lay out others.
    pub fn is_empty(&self) -> bool {
        let lays_out = |part: &Part| matches!(part, Part::Stack { .. } | Part::Scroll { .. } | Part::Rows(_));
        self.header.is_none() && self.nodes.iter().all(|node| lays_out(&node.part))
    }

    /// The nodes that no other holds, of those drawn: those of the header, and the root.
    pub fn tops(&self) -> Vec<NodeId> {
        let header = self.header.iter().flat_map(|header| header.actions.iter().copied());
        header.chain(self.root()).collect()
    }

    fn part(&self, id: NodeId) -> Option<&Part> {
        self.nodes.get(id).map(|n| &n.part)
    }

    /// The name a node's state is kept by: its key, among those of the nearest node with a key around it, or else its
    /// place (which a tree that changes its shape moves).
    pub fn state_key(&self, id: NodeId) -> &str {
        self.keys.get(id).map_or("", String::as_str)
    }

    /// The node kept by `key` ([`Tree::state_key`]).
    pub fn node_of(&self, key: &str) -> Option<NodeId> {
        self.by_key.get(key).copied()
    }

    /// Whether the node `id` takes the height that is left in a view as high as its place ([`Tree::fill`]).
    pub fn is_tall(&self, id: NodeId) -> bool {
        self.tall.get(id).copied().unwrap_or_default()
    }

    /// The nodes that hold `id`, the innermost first.
    pub fn holding(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let parent = |id: NodeId| self.parents.get(id).copied().flatten();
        std::iter::successors(parent(id), move |&at| parent(at))
    }

    /// Whether what holds the node `id` has it beside others, in a line: a stack that is a row, the end of a heading or of
    /// a row, what is under the title of a row, the buttons of a part.
    pub fn is_beside(&self, id: NodeId) -> bool {
        let Some(at) = self.holding(id).next() else {
            return (self.header.as_ref()).is_some_and(|header| header.actions.contains(&id));
        };
        match &self.nodes[at].part {
            Part::Stack { row, .. } => *row,
            Part::Row { meta, trailing, .. } => meta.contains(&id) || trailing.contains(&id),
            Part::Section { trailing, .. } | Part::Disclosure { trailing, .. } | Part::Form { trailing, .. } => {
                trailing.contains(&id)
            }
            Part::Callout { actions, .. } | Part::Dialog { actions, .. } | Part::Empty { actions, .. } => {
                actions.contains(&id)
            }
            Part::Board { columns, .. } => columns.iter().any(|column| column.trailing.contains(&id)),
            _ => false,
        }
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
        for id in self.tops().into_iter().flat_map(|top| self.under(top)) {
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

    /// What the `worktree-tab` `id` opens in `worktree`.
    pub fn tab_target(&self, id: NodeId, worktree: &WorktreeRef) -> Option<Target> {
        let Part::WorktreeTab { view, params, .. } = self.part(id)? else {
            return None;
        };
        Some(Target::WorktreeView {
            worktree: worktree.clone(),
            view: view.clone(),
            params: params.clone(),
        })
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

    /// The form the field `id` is in: the innermost. A dialog in a form has its own buttons.
    pub fn form_of(&self, id: NodeId) -> Option<NodeId> {
        self.holding(id)
            .find(|&at| matches!(self.nodes[at].part, Part::Form { .. } | Part::Dialog { .. }))
            .filter(|&at| matches!(self.nodes[at].part, Part::Form { .. }))
    }

    /// The fields, selects and checkboxes the form `id` sends, in the order they are drawn: not those of a form or a
    /// dialog in it.
    pub fn controls_of(&self, id: NodeId) -> Vec<NodeId> {
        let control = |at: NodeId| {
            matches!(
                self.nodes[at].part,
                Part::Field { .. } | Part::Select { .. } | Part::Checkbox { .. }
            )
        };
        let mut under = self.under(id);
        under.retain(|&at| control(at) && self.form_of(at) == Some(id));
        under
    }

    /// The form Enter sends from the field `id`, with a modifier (`secondary`: ⌘ or Ctrl) or without: none from a small
    /// window opened in it.
    pub fn sent_by_enter(&self, id: NodeId, secondary: bool) -> Option<NodeId> {
        let form = self.form_of(id)?;
        let Part::Form { submit_on, .. } = &self.nodes[form].part else {
            return None;
        };
        let apart = (self.holding(id).take_while(|&at| at != form))
            .any(|at| matches!(self.nodes[at].part, Part::Popover { .. }));
        let sends = match submit_on {
            // As every form of revision 1.
            _ if self.revision < 2 => true,
            SubmitOn::Enter => true,
            SubmitOn::ModEnter => secondary,
            SubmitOn::Button => false,
        };
        (sends && !apart).then_some(form)
    }

    /// Whether Enter breaks the line in the field of lines `id`, and sends only with a modifier.
    pub fn enter_breaks(&self, id: NodeId) -> bool {
        self.revision < 2 || self.sent_by_enter(id, false).is_none()
    }

    /// The key the draft of the field `id` is kept by, of one with `keep-draft`.
    pub fn draft_of(&self, id: NodeId) -> Option<&str> {
        let node = self.nodes.get(id)?;
        match &node.part {
            Part::Field { keep_draft: true, .. } => node.key.as_deref(),
            _ => None,
        }
    }

    /// The only thing in the form `id`, when it is a field of one line: its buttons are beside that. In revision 2 alone.
    pub fn only_field(&self, id: NodeId) -> Option<NodeId> {
        let Part::Form {
            children,
            submits,
            trailing,
            ..
        } = self.part(id)?
        else {
            return None;
        };
        let &[field] = children.as_slice() else { return None };
        let one_line = matches!(&self.nodes[field].part, Part::Field { kind, .. } if *kind != FieldKind::Multiline);
        (self.revision >= 2 && one_line && !(submits.is_empty() && trailing.is_empty())).then_some(field)
    }

    /// What pressing the node `id` does (or the menu's entry `item`): none while it cannot be pressed.
    pub fn press_of(&self, id: NodeId, item: Option<usize>) -> Option<&Press> {
        match (self.part(id)?, item) {
            (
                Part::Button {
                    press,
                    disabled: false,
                    busy: false,
                    ..
                }
                | Part::Link { press, .. },
                None,
            ) => Some(press),
            (
                Part::Row { press, menu: None, .. }
                | Part::Card { press, menu: None, .. }
                | Part::Image { press, .. }
                | Part::Badge { press, .. },
                None,
            ) => press.as_ref(),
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

    /// The button `at` of the form `id`, while it can be pressed.
    pub fn submit_of(&self, id: NodeId, at: usize) -> Option<&Submit> {
        let Part::Form {
            submits,
            disabled: false,
            busy: false,
            ..
        } = self.part(id)?
        else {
            return None;
        };
        submits.get(at).filter(|submit| !submit.disabled)
    }

    /// The dialog that shows over the app while the view does: the last one in it.
    pub fn dialog(&self) -> Option<NodeId> {
        (self.tops().into_iter().flat_map(|top| self.under(top)))
            .filter(|&id| matches!(self.nodes[id].part, Part::Dialog { .. }))
            .max()
    }

    /// The small window or the dialog the node `id` is in: the innermost.
    pub fn window_of(&self, id: NodeId) -> Option<NodeId> {
        self.holding(id)
            .find(|&at| matches!(self.nodes[at].part, Part::Popover { .. } | Part::Dialog { .. }))
    }

    /// Whether the node `id` is drawn, with what `state` has open. `there` says whether a small window, a dialog or a
    /// split (the first) shows the child (the second).
    pub fn shows(&self, id: NodeId, state: &ViewState, there: &dyn Fn(NodeId, NodeId) -> bool) -> bool {
        let mut child = id;
        for at in self.holding(id) {
            let shown = match &self.nodes[at].part {
                Part::Disclosure { trailing, .. } => trailing.contains(&child) || state.is_open(self, at),
                Part::Group { .. } => state.is_open(self, at),
                Part::Tabs { tabs, .. } => {
                    let shown = state.tab(self, at);
                    (tabs.iter()).any(|tab| tab.child == Some(child) && Some(&tab.id) == shown.as_ref())
                }
                Part::Popover { .. } | Part::Split { .. } => there(at, child),
                // It is over the app, wherever it is in the tree.
                Part::Dialog { .. } => return there(at, child),
                _ => true,
            };
            if !shown {
                return false;
            }
            child = at;
        }
        self.tops().contains(&child)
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
        Part::Split { .. } => "split",
        Part::Scroll { .. } => "scroll",
        Part::Section { .. } => "section",
        Part::Card { .. } => "card",
        Part::Divider => "divider",
        Part::Text { .. } => "text",
        Part::Markdown { .. } => "markdown",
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
        Part::Picker(_) => "picker",
        Part::Popover { .. } => "popover",
        Part::Tabs { .. } => "tabs",
        Part::Disclosure { .. } => "disclosure",
        Part::Dialog { .. } => "dialog",
        Part::Form { .. } => "form",
        Part::Field { .. } => "field",
        Part::Select { .. } => "select",
        Part::Checkbox { .. } => "checkbox",
        Part::Rows(_) => "rows",
        Part::Row { .. } => "row",
        Part::Table { .. } => "table",
        Part::Board { .. } => "board",
        Part::Terminal { .. } => "terminal",
        Part::Transcript(_) => "transcript",
        Part::MessageInput { .. } => "message-input",
        Part::Group { .. } => "group",
        Part::SessionItem(_) => "session-item",
        Part::WorktreeItem(_) => "worktree-item",
        Part::WorktreeTab { .. } => "worktree-tab",
        Part::Unknown(_) => "unknown",
    }
}

/// The texts a part shows by itself (not those of the nodes it holds), as this app draws them: `time_text` says a time.
pub fn texts_of(part: &Part, time_text: &dyn Fn(u64, TimeFormat) -> String) -> Vec<String> {
    let some = |s: &Option<String>| s.iter().cloned().collect::<Vec<_>>();
    // A button's label, of one that has more than an icon, and what stands after it.
    let of_button = |label: &String, badge: &Option<String>| -> Vec<String> {
        (Some(label).filter(|label| !label.is_empty()).into_iter())
            .chain(badge)
            .cloned()
            .collect()
    };
    let of_control = |label: &String, hint: &Option<String>, error: &Option<String>| -> Vec<String> {
        std::iter::once(label.clone())
            .chain(error.clone().or_else(|| hint.clone()))
            .collect()
    };
    match part {
        Part::Section { title, .. } | Part::Dialog { title, .. } => vec![title.clone()],
        Part::Text { text, .. } | Part::Markdown { text, .. } | Part::Diff(text) | Part::Code { text, .. } => {
            vec![text.clone()]
        }
        Part::Image { alt, .. } => vec![alt.clone()],
        Part::Badge { label, .. } | Part::Link { label, .. } => vec![label.clone()],
        Part::Button { label, badge, .. } => of_button(label, badge),
        Part::Menu { label, .. } | Part::Popover { label, .. } => of_button(label, &None),
        Part::Picker(picker) => of_button(&picker.label, &None),
        Part::WorktreeTab { label, badge, .. } => of_button(label, badge),
        Part::Time { at, format } => vec![time_text(*at, *format)],
        Part::Progress { label, .. } => some(label),
        Part::Empty { title, body, .. } => std::iter::once(title.clone()).chain(some(body)).collect(),
        Part::Callout { title, body, .. } => some(title).into_iter().chain(some(body)).collect(),
        Part::Tabs { tabs, .. } => tabs
            .iter()
            .map(|t| match &t.badge {
                Some(b) => format!("{} {b}", t.label),
                None => t.label.clone(),
            })
            .collect(),
        Part::Disclosure { summary, .. } => vec![summary.clone()],
        Part::Form { submits, .. } => submits.iter().map(|submit| submit.label.clone()).collect(),
        Part::Field { label, hint, error, .. } | Part::Select { label, hint, error, .. } => {
            of_control(label, hint, error)
        }
        Part::Checkbox { label, hint, .. } => of_control(label, hint, &None),
        Part::Row { title, subtitle, .. } | Part::Group { title, subtitle, .. } => {
            std::iter::once(title.clone()).chain(some(subtitle)).collect()
        }
        Part::Table { columns, .. } => columns.iter().map(|c| c.label.clone()).collect(),
        Part::Board { columns, .. } => columns.iter().map(|c| c.title.clone()).collect(),
        Part::Unknown(_) => vec![unknown_part().into()],
        Part::Stack { .. }
        | Part::Split { .. }
        | Part::Scroll { .. }
        | Part::Card { .. }
        | Part::Divider
        | Part::Icon(_)
        | Part::Rows(_)
        | Part::Terminal { .. }
        | Part::Transcript(_)
        | Part::MessageInput { .. }
        | Part::SessionItem(_)
        | Part::WorktreeItem(_) => Vec::new(),
    }
}

/// What the tree draws now, node by node, those of its header and then from the root, in the order it is drawn: the nodes
/// a closed disclosure, a collapsed group or a tab not shown holds are left out, as they are not drawn; so are those of a
/// popover, and the menu that a press on a row or a card opens.
pub fn drawn(tree: &Tree, state: &ViewState, time_text: &dyn Fn(u64, TimeFormat) -> String) -> Vec<Drawn> {
    let mut out = Vec::new();
    let mut stack = tree.tops();
    stack.reverse();
    while let Some(id) = stack.pop() {
        let part = &tree.nodes[id].part;
        let tab = state.tab(tree, id);
        out.push(Drawn {
            id,
            kind: tag_of(part),
            texts: texts_of(part, time_text),
        });
        let mut children = match part {
            Part::Disclosure { trailing, .. } if !state.is_open(tree, id) => trailing.clone(),
            Part::Group { .. } if !state.is_open(tree, id) => Vec::new(),
            Part::Tabs { tabs, .. } => tabs
                .iter()
                .filter(|t| Some(&t.id) == tab.as_ref())
                .filter_map(|t| t.child)
                .collect(),
            Part::Popover { .. } => Vec::new(),
            Part::Row { menu: Some(menu), .. } | Part::Card { menu: Some(menu), .. } => {
                (part.children().into_iter()).filter(|child| child != menu).collect()
            }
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
        TimeFormat::Remaining => length_text(((at - now) / 1000.).ceil()),
        TimeFormat::Elapsed => length_text(((now - at) / 1000.).floor()),
    }
}

/// 「12:04」, 「1:02:03」: a length of time in seconds, none below zero.
fn length_text(seconds: f64) -> String {
    let all = seconds.max(0.) as u64;
    let (hours, minutes, seconds) = (all / 3600, all / 60 % 60, all % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// When a time of a part says something else than it does at `now` (ms since the epoch): one said from now, and one that
/// is counted, until it is over.
pub fn time_changes(at: u64, format: TimeFormat, now: f64, offset: i64) -> Option<f64> {
    let at = at as f64;
    match format {
        TimeFormat::Relative => Some(crate::usage::relative_time_changes_in(at, now, offset)),
        TimeFormat::Remaining => {
            let left = ((at - now) / 1000.).ceil();
            (left > 0.).then_some(at - (left - 1.) * 1000.)
        }
        TimeFormat::Elapsed => Some(at + (((now - at) / 1000.).floor().max(0.) + 1.) * 1000.),
        TimeFormat::Date | TimeFormat::DateTime | TimeFormat::TimeOfDay => None,
    }
}

/// The first `max` lines of `text`, and how many come after them: none where there are no more.
pub fn folded(text: &str, max: Option<u32>) -> Option<(&str, usize)> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    let max = usize::try_from(max?).ok()?;
    let more = (text.split('\n').count()).checked_sub(max).filter(|&more| more > 0)?;
    let end = max.checked_sub(1).and_then(|last| text.match_indices('\n').nth(last));
    Some((&text[..end.map_or(0, |(at, _)| at)], more))
}

/// The last `max` lines of `text`, and how many come before them: none where there are no more.
pub fn folded_start(text: &str, max: Option<u32>) -> Option<(&str, usize)> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    let max = usize::try_from(max?).ok()?;
    let before = (text.split('\n').count())
        .checked_sub(max)
        .filter(|&before| before > 0)?;
    let start = text.match_indices('\n').nth(before - 1);
    Some((&text[start.map_or(text.len(), |(at, _)| at + 1)..], before))
}

/// `typed` as a field of numbers takes it: its digits, a sign before them and one point, those of full width (as a
/// Japanese keyboard types them) made plain, and nothing else.
pub fn number_text(typed: &str) -> String {
    let mut number = String::new();
    for c in typed.chars() {
        let c = crate::not_shown!(match c {
            '０'..='９' => char::from(b'0' + (c as u32 - '０' as u32) as u8),
            '．' | '。' => '.',
            '－' | 'ー' | '−' => '-',
            c => c,
        });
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
