// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The parts of a tree read from its JSON. One reader for both revisions: what a value of revision 1 leaves out is off,
//! and the few it says in another way are read into revision 2's shape (as gasho-web's `plugins/tree/upgrade.ts` does).
//! What is missing where revision 2 has it is off too; a part that lacks what it cannot be drawn without is
//! [`Part::Unknown`].

use serde_json::Value;

use super::{
    Align, BoardColumn, ButtonStyle, Column, Confirm, FieldKind, Gap, Header, Icon, MenuEntry, MenuItem, NodeId,
    Params, Part, Picker, PickerOption, Press, SelectOption, SessionRef, Shortcut, SplitNarrow, Submit, SubmitOn, Tab,
    Target, TextStyle, TimeFormat, Tone, WorktreeRef,
};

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

/// The tags of revision 2's parts, in WIT's order.
pub const PARTS_2: [&str; 40] = [
    "stack",
    "split",
    "scroll",
    "section",
    "card",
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
    "picker",
    "popover",
    "tabs",
    "disclosure",
    "dialog",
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
    "worktree-tab",
];

fn s(v: &Value, k: &str) -> String {
    opt_s(v, k).unwrap_or_default()
}

fn opt_s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_owned)
}

fn b(v: &Value, k: &str) -> bool {
    opt_b(v, k).unwrap_or_default()
}

fn opt_b(v: &Value, k: &str) -> Option<bool> {
    v.get(k).and_then(Value::as_bool)
}

fn opt_u32(v: &Value, k: &str) -> Option<u32> {
    v.get(k).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
}

fn opt_f64(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// The case of the enum at `k`.
fn case<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str)
}

/// Its value at `k`, unless there is none.
fn some<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.get(k).filter(|v| !v.is_null())
}

/// Each of the list `v` as `read` has it: none when one of them is not of its shape.
fn each<T>(v: &Value, read: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    v.as_array()?.iter().map(read).collect()
}

/// The list at `k`, which may be left out.
fn list<T>(v: &Value, k: &str, read: impl Fn(&Value) -> Option<T>) -> Option<Vec<T>> {
    match some(v, k) {
        None => Some(Vec::new()),
        Some(all) => each(all, read),
    }
}

fn node_id(v: &Value) -> Option<NodeId> {
    v.as_u64().and_then(|n| usize::try_from(n).ok())
}

fn ids_of(v: &Value, k: &str) -> Option<Vec<NodeId>> {
    list(v, k, node_id)
}

fn id_of(v: &Value, k: &str) -> Option<NodeId> {
    node_id(v.get(k)?)
}

/// `(a, b)`, a tuple of two.
fn pair(v: &Value) -> Option<(&Value, &Value)> {
    match v.as_array()?.as_slice() {
        [a, b] => Some((a, b)),
        _ => None,
    }
}

fn texts(v: &Value) -> Option<(String, String)> {
    let (name, value) = pair(v)?;
    Some((name.as_str()?.to_owned(), value.as_str()?.to_owned()))
}

fn params(v: &Value) -> Option<Params> {
    list(v, "params", texts)
}

fn tone_named(name: Option<&str>) -> Tone {
    match name {
        Some("accent") => Tone::Accent,
        Some("success") => Tone::Success,
        Some("warning") => Tone::Warning,
        Some("danger") => Tone::Danger,
        Some("merged") => Tone::Merged,
        _ => Tone::Neutral,
    }
}

/// The tone of an icon or a text `v`: a neutral one for one this app does not know, or none.
pub(crate) fn tone(v: &Value) -> Tone {
    tone_named(case(v, "tone"))
}

fn style(v: &Value) -> ButtonStyle {
    match case(v, "style") {
        Some("primary") => ButtonStyle::Primary,
        Some("ghost") => ButtonStyle::Ghost,
        Some("danger") => ButtonStyle::Danger,
        _ => ButtonStyle::Secondary,
    }
}

/// An icon alone, as revision 1 names one.
fn plain_icon(name: &str) -> Icon {
    Icon {
        name: name.to_owned(),
        tone: Tone::Neutral,
        label: None,
    }
}

/// An icon as either revision gives one: its name alone, or with its tone and what it says.
fn icon(v: &Value) -> Option<Icon> {
    if let Some(name) = v.as_str() {
        return Some(plain_icon(name));
    }
    Some(Icon {
        name: v.get("name")?.as_str()?.to_owned(),
        tone: tone(v),
        label: opt_s(v, "label"),
    })
}

fn icon_of(v: &Value) -> Option<Icon> {
    some(v, "icon").and_then(icon)
}

fn session_ref(v: &Value) -> SessionRef {
    SessionRef {
        machine: s(v, "machine"),
        session_id: s(v, "sessionId"),
    }
}

fn worktree_ref(v: &Value) -> WorktreeRef {
    WorktreeRef {
        machine: s(v, "machine"),
        path: s(v, "path"),
    }
}

fn target(v: &Value) -> Option<Target> {
    let val = v.get("val")?;
    Some(match case(v, "tag")? {
        "page" => Target::Page {
            id: s(val, "id"),
            params: params(val)?,
        },
        "panel" => Target::Panel {
            id: s(val, "id"),
            params: params(val)?,
        },
        "session-panel" => Target::SessionPanel {
            session: session_ref(val.get("session")?),
            panel: s(val, "panel"),
            params: params(val)?,
        },
        "worktree-view" => Target::WorktreeView {
            worktree: worktree_ref(val.get("worktree")?),
            view: s(val, "view"),
            params: params(val)?,
        },
        "session" => Target::Session(session_ref(val)),
        "url" => Target::Url(val.as_str()?.to_owned()),
        "gasho" => Target::Gasho(val.as_str()?.to_owned()),
        _ => return None,
    })
}

fn press(v: &Value) -> Option<Press> {
    let val = v.get("val")?;
    Some(match case(v, "tag")? {
        "action" => Press::Action(val.as_str()?.to_owned()),
        "open" => Press::Open(target(val)?),
        "copy" => Press::Copy(val.as_str()?.to_owned()),
        _ => return None,
    })
}

/// What a press on `v` does, where it may do nothing: none for one of no shape this app knows.
fn press_of(v: &Value) -> Option<Press> {
    some(v, "press").and_then(press)
}

/// What a press on `v` does, where it always does something. Revision 1 names an action.
fn pressed(v: &Value, first: bool) -> Option<Press> {
    if first {
        Some(Press::Action(s(v, "action")))
    } else {
        press(v.get("press")?)
    }
}

/// Revision 1 asks a text alone.
fn confirm(v: &Value) -> Option<Confirm> {
    let asks = some(v, "confirm")?;
    if let Some(text) = asks.as_str() {
        return Some(Confirm {
            text: text.to_owned(),
            detail: None,
            button: None,
        });
    }
    Some(Confirm {
        text: s(asks, "text"),
        detail: opt_s(asks, "detail"),
        button: opt_s(asks, "button"),
    })
}

fn menu_item(v: &Value, first: bool) -> Option<MenuItem> {
    Some(MenuItem {
        label: s(v, "label"),
        press: pressed(v, first)?,
        icon: opt_s(v, "icon"),
        hint: opt_s(v, "hint"),
        checked: opt_b(v, "checked"),
        danger: b(v, "danger"),
        disabled: b(v, "disabled"),
        confirm: confirm(v),
    })
}

fn menu_entry(v: &Value) -> Option<MenuEntry> {
    let val = v.get("val").unwrap_or(&Value::Null);
    Some(match case(v, "tag")? {
        "item" => MenuEntry::Item(Box::new(menu_item(val, false)?)),
        "heading" => MenuEntry::Heading(val.as_str()?.to_owned()),
        "text" => MenuEntry::Text(s(val, "text"), tone(val)),
        "divider" => MenuEntry::Divider,
        _ => return None,
    })
}

fn picker_option(v: &Value) -> Option<PickerOption> {
    Some(PickerOption {
        value: s(v, "value"),
        label: s(v, "label"),
        hint: opt_s(v, "hint"),
        group: opt_s(v, "group"),
        icon: opt_s(v, "icon"),
        image: opt_s(v, "image"),
        color: opt_s(v, "color"),
        checked: b(v, "checked"),
        disabled: b(v, "disabled"),
    })
}

fn picker(v: &Value) -> Option<Picker> {
    Some(Picker {
        label: s(v, "label"),
        icon: opt_s(v, "icon"),
        style: style(v),
        tooltip: opt_s(v, "tooltip"),
        disabled: b(v, "disabled"),
        placeholder: opt_s(v, "placeholder"),
        options: list(v, "options", picker_option)?,
        multiple: b(v, "multiple"),
        on_pick: s(v, "onPick"),
        on_search: opt_s(v, "onSearch"),
        on_open: opt_s(v, "onOpen"),
        on_create: opt_s(v, "onCreate"),
        busy: b(v, "busy"),
        more: b(v, "more"),
        error: opt_s(v, "error"),
    })
}

fn submit(v: &Value) -> Option<Submit> {
    Some(Submit {
        label: s(v, "label"),
        action: s(v, "action"),
        style: style(v),
        icon: opt_s(v, "icon"),
        disabled: b(v, "disabled"),
        confirm: confirm(v),
    })
}

fn select_option(v: &Value) -> Option<SelectOption> {
    Some(SelectOption {
        value: s(v, "value"),
        label: s(v, "label"),
        hint: opt_s(v, "hint"),
        group: opt_s(v, "group"),
        disabled: b(v, "disabled"),
    })
}

fn board_column(v: &Value) -> Option<BoardColumn> {
    Some(BoardColumn {
        id: s(v, "id"),
        title: s(v, "title"),
        icon: icon_of(v),
        hint: opt_s(v, "hint"),
        count: opt_u32(v, "count"),
        width: opt_u32(v, "width"),
        trailing: ids_of(v, "trailing")?,
        cards: ids_of(v, "cards")?,
    })
}

impl Header {
    pub(super) fn read(v: &Value) -> Option<Header> {
        Some(Header {
            title: s(v, "title"),
            subtitle: opt_s(v, "subtitle"),
            icon: icon_of(v),
            back: some(v, "back").and_then(target),
            actions: ids_of(v, "actions")?,
        })
    }
}

impl Part {
    /// The part of `v` (`{"tag", "val"}`), which is of `revision`: [`Part::Unknown`] for one that revision has not, or
    /// whose value is not of its shape.
    pub fn read(v: &Value, revision: u32) -> Part {
        let tag = case(v, "tag").unwrap_or_default();
        let val = v.get("val").unwrap_or(&Value::Null);
        let first = revision < 2;
        let known = !first || PARTS.contains(&tag);
        (known.then(|| part_of(tag, val, first)).flatten()).unwrap_or_else(|| Part::Unknown(tag.to_owned()))
    }
}

/// The part `tag` of `val`; `first`: of revision 1.
fn part_of(tag: &str, val: &Value, first: bool) -> Option<Part> {
    Some(match tag {
        "stack" => Part::Stack {
            row: case(val, "direction") == Some("row"),
            gap: match case(val, "gap") {
                Some("none") => Gap::None,
                Some("small") => Gap::Small,
                Some("large") => Gap::Large,
                _ => Gap::Medium,
            },
            align: match case(val, "align") {
                Some("start") => Align::Start,
                Some("center") => Align::Center,
                Some("end") => Align::End,
                _ => Align::Stretch,
            },
            spread: b(val, "spread"),
            children: ids_of(val, "children")?,
        },
        "split" => Part::Split {
            main: id_of(val, "main")?,
            side: id_of(val, "side")?,
            side_first: b(val, "sideFirst"),
            side_width: opt_u32(val, "sideWidth"),
            main_width: opt_u32(val, "mainWidth"),
            narrow: match case(val, "narrow") {
                Some("side-above") => SplitNarrow::SideAbove,
                Some("main-only") => SplitNarrow::MainOnly,
                Some("side-only") => SplitNarrow::SideOnly,
                _ => SplitNarrow::SideBelow,
            },
        },
        "scroll" => Part::Scroll {
            max_height: opt_u32(val, "maxHeight"),
            follow_end: b(val, "followEnd"),
            child: id_of(val, "child")?,
        },
        "section" => Part::Section {
            title: s(val, "title"),
            icon: icon_of(val),
            trailing: ids_of(val, "trailing")?,
            children: ids_of(val, "children")?,
        },
        "card" => Part::Card {
            tone: tone(val),
            press: press_of(val),
            menu: id_of(val, "menu"),
            selected: b(val, "selected"),
            tooltip: opt_s(val, "tooltip"),
            children: ids_of(val, "children")?,
        },
        "divider" => Part::Divider,
        "text" => Part::Text {
            text: s(val, "text"),
            style: match case(val, "style") {
                Some("muted") => TextStyle::Muted,
                Some("strong") => TextStyle::Strong,
                Some("small") => TextStyle::Small,
                Some("heading") => TextStyle::Heading,
                Some("mono") => TextStyle::Mono,
                _ => TextStyle::Normal,
            },
            tone: tone(val),
            max_lines: opt_u32(val, "maxLines"),
            selectable: b(val, "selectable"),
        },
        "markdown" if first => Part::Markdown {
            text: val.as_str()?.to_owned(),
            images: Vec::new(),
            links: Vec::new(),
            on_task: None,
        },
        "markdown" => Part::Markdown {
            text: val.get("text")?.as_str()?.to_owned(),
            images: list(val, "images", texts)?,
            links: list(val, "links", |link| {
                let (url, does) = pair(link)?;
                Some((url.as_str()?.to_owned(), press(does)?))
            })?,
            on_task: opt_s(val, "onTask"),
        },
        "code" => Part::Code {
            text: s(val, "text"),
            language: opt_s(val, "language"),
            max_lines: opt_u32(val, "maxLines"),
            from_end: b(val, "fromEnd"),
            tones: list(val, "tones", |line| {
                let (line, tone) = pair(line)?;
                Some((u32::try_from(line.as_u64()?).ok()?, tone_named(tone.as_str())))
            })?,
        },
        "diff" => Part::Diff(val.as_str()?.to_owned()),
        "image" => Part::Image {
            src: s(val, "src"),
            alt: s(val, "alt"),
            max_width: opt_u32(val, "maxWidth"),
            round: b(val, "round"),
            press: press_of(val),
        },
        "badge" => Part::Badge {
            label: s(val, "label"),
            tone: tone(val),
            icon: opt_s(val, "icon"),
            image: opt_s(val, "image"),
            color: opt_s(val, "color"),
            tooltip: opt_s(val, "tooltip"),
            press: press_of(val),
            on_remove: opt_s(val, "onRemove"),
        },
        "icon" => Part::Icon(icon(val)?),
        "time" => Part::Time {
            at: val.get("at")?.as_u64()?,
            format: match case(val, "format") {
                Some("date") => TimeFormat::Date,
                Some("date-time") => TimeFormat::DateTime,
                Some("time-of-day") => TimeFormat::TimeOfDay,
                Some("remaining") => TimeFormat::Remaining,
                Some("elapsed") => TimeFormat::Elapsed,
                _ => TimeFormat::Relative,
            },
        },
        "progress" => Part::Progress {
            label: opt_s(val, "label"),
            value: opt_f64(val, "value").map(|v| v as f32),
            tone: tone(val),
        },
        "empty" => Part::Empty {
            title: s(val, "title"),
            body: opt_s(val, "body"),
            icon: icon_of(val),
            actions: if first {
                id_of(val, "action").into_iter().collect()
            } else {
                ids_of(val, "actions")?
            },
        },
        "callout" => Part::Callout {
            tone: tone(val),
            // Revision 1 shows none, not even that of its tone: a name no icon has.
            icon: if first { Some(plain_icon("")) } else { icon_of(val) },
            title: opt_s(val, "title"),
            body: opt_s(val, "body"),
            children: ids_of(val, "children")?,
            actions: ids_of(val, "actions")?,
        },
        "button" => {
            let (label, icon) = (s(val, "label"), opt_s(val, "icon"));
            Part::Button {
                press: pressed(val, first)?,
                style: style(val),
                // Revision 1 has nothing to call an icon-only button by but its icon's name.
                tooltip: opt_s(val, "tooltip").or_else(|| icon.clone().filter(|_| first && label.is_empty())),
                badge: opt_s(val, "badge"),
                pressed: opt_b(val, "pressed"),
                busy: b(val, "busy"),
                disabled: b(val, "disabled"),
                confirm: confirm(val),
                shortcut: some(val, "shortcut").map(|shortcut| Shortcut {
                    key: s(shortcut, "key"),
                    hold_ms: opt_u32(shortcut, "holdMs").unwrap_or_default(),
                }),
                label,
                icon,
            }
        }
        "link" => Part::Link {
            label: s(val, "label"),
            icon: opt_s(val, "icon"),
            press: if first {
                // Revision 1 opens https alone.
                let url = s(val, "url");
                let https = url.get(..8).is_some_and(|start| start.eq_ignore_ascii_case("https://"));
                Press::Open(Target::Url(if https { url } else { String::new() }))
            } else {
                press(val.get("press")?)?
            },
        },
        "menu" => {
            let label = s(val, "label");
            Part::Menu {
                icon: opt_s(val, "icon"),
                style: match first {
                    true if label.is_empty() => ButtonStyle::Ghost,
                    _ => style(val),
                },
                tooltip: opt_s(val, "tooltip"),
                disabled: b(val, "disabled"),
                entries: if first {
                    list(val, "items", |item| {
                        menu_item(item, true).map(|item| MenuEntry::Item(Box::new(item)))
                    })?
                } else {
                    list(val, "entries", menu_entry)?
                },
                label,
            }
        }
        "picker" => Part::Picker(Box::new(picker(val)?)),
        "popover" => Part::Popover {
            label: s(val, "label"),
            icon: opt_s(val, "icon"),
            style: style(val),
            tooltip: opt_s(val, "tooltip"),
            disabled: b(val, "disabled"),
            on_open: opt_s(val, "onOpen"),
            stay_open: b(val, "stayOpen"),
            children: ids_of(val, "children")?,
        },
        "tabs" => Part::Tabs {
            tabs: each(val.get("tabs")?, |tab| {
                Some(Tab {
                    id: s(tab, "id"),
                    label: s(tab, "label"),
                    icon: icon_of(tab),
                    badge: opt_s(tab, "badge"),
                    child: id_of(tab, "child"),
                })
            })?,
            selected: s(val, "selected"),
            on_change: opt_s(val, "onChange"),
        },
        "disclosure" => Part::Disclosure {
            summary: s(val, "summary"),
            icon: icon_of(val),
            image: opt_s(val, "image"),
            trailing: ids_of(val, "trailing")?,
            open: b(val, "open"),
            on_toggle: opt_s(val, "onToggle"),
            children: ids_of(val, "children")?,
        },
        "dialog" => Part::Dialog {
            title: s(val, "title"),
            wide: b(val, "wide"),
            children: ids_of(val, "children")?,
            actions: ids_of(val, "actions")?,
            on_close: opt_s(val, "onClose"),
        },
        "form" => Part::Form {
            children: ids_of(val, "children")?,
            submits: if first {
                vec![Submit {
                    label: s(val, "submitLabel"),
                    action: s(val, "action"),
                    style: ButtonStyle::Primary,
                    icon: None,
                    disabled: false,
                    confirm: None,
                }]
            } else {
                list(val, "submits", submit)?
            },
            trailing: ids_of(val, "trailing")?,
            submit_on: match case(val, "submitOn") {
                _ if first => SubmitOn::Enter,
                Some("enter") => SubmitOn::Enter,
                Some("mod-enter") => SubmitOn::ModEnter,
                _ => SubmitOn::Button,
            },
            disabled: b(val, "disabled"),
            busy: b(val, "busy"),
            reset: b(val, "reset"),
        },
        "field" => Part::Field {
            name: s(val, "name"),
            label: s(val, "label"),
            kind: match case(val, "kind") {
                Some("multiline") => FieldKind::Multiline,
                Some("number") => FieldKind::Number,
                Some("search") => FieldKind::Search,
                Some("date") => FieldKind::Date,
                _ => FieldKind::Text,
            },
            value: s(val, "value"),
            placeholder: opt_s(val, "placeholder"),
            hint: opt_s(val, "hint"),
            error: opt_s(val, "error"),
            max_length: opt_u32(val, "maxLength"),
            min: opt_f64(val, "min"),
            max: opt_f64(val, "max"),
            disabled: b(val, "disabled"),
            autofocus: b(val, "autofocus"),
            keep_draft: b(val, "keepDraft"),
            on_change: opt_s(val, "onChange"),
            on_edit: opt_s(val, "onEdit"),
        },
        "select" => Part::Select {
            name: s(val, "name"),
            label: s(val, "label"),
            options: list(val, "options", select_option)?,
            value: s(val, "value"),
            hint: opt_s(val, "hint"),
            error: opt_s(val, "error"),
            disabled: b(val, "disabled"),
            on_change: opt_s(val, "onChange"),
        },
        "checkbox" => Part::Checkbox {
            name: s(val, "name"),
            label: s(val, "label"),
            checked: b(val, "checked"),
            switch: b(val, "switch"),
            hint: opt_s(val, "hint"),
            disabled: b(val, "disabled"),
            on_change: opt_s(val, "onChange"),
        },
        "rows" => Part::Rows(each(val, node_id)?),
        "row" => Part::Row {
            icon: icon_of(val),
            title: s(val, "title"),
            wrap: b(val, "wrap"),
            subtitle: opt_s(val, "subtitle"),
            meta: ids_of(val, "meta")?,
            trailing: ids_of(val, "trailing")?,
            children: ids_of(val, "children")?,
            press: if first {
                opt_s(val, "action").map(Press::Action)
            } else {
                press_of(val)
            },
            menu: id_of(val, "menu"),
            selected: b(val, "selected"),
            tooltip: opt_s(val, "tooltip"),
        },
        "table" => Part::Table {
            columns: list(val, "columns", |column| {
                Some(Column {
                    label: s(column, "label"),
                    numeric: b(column, "numeric"),
                })
            })?,
            rows: each(val.get("rows")?, |row| each(row, node_id))?,
        },
        "board" => Part::Board {
            columns: each(val.get("columns")?, board_column)?,
            on_move: opt_s(val, "onMove"),
        },
        "terminal" => Part::Terminal {
            session: session_ref(if first { val } else { val.get("session")? }),
            on_exit: opt_s(val, "onExit"),
        },
        "transcript" => Part::Transcript(session_ref(val)),
        "message-input" => Part::MessageInput {
            session: session_ref(val.get("session")?),
            placeholder: opt_s(val, "placeholder"),
            pickers: b(val, "pickers"),
            autofocus: b(val, "autofocus"),
            on_sent: opt_s(val, "onSent"),
        },
        "group" => Part::Group {
            id: s(val, "id"),
            title: s(val, "title"),
            subtitle: opt_s(val, "subtitle").filter(|_| !first),
            tooltip: opt_s(val, "tooltip").filter(|_| !first),
            icon: icon_of(val),
            collapsed: b(val, "collapsed"),
            children: ids_of(val, "children")?,
            on_drop: opt_s(val, "onDrop"),
            launch: some(val, "launch").filter(|_| !first).map(worktree_ref),
        },
        "session-item" => Part::SessionItem(session_ref(val)),
        "worktree-item" => Part::WorktreeItem(worktree_ref(val)),
        "worktree-tab" => Part::WorktreeTab {
            view: s(val, "view"),
            params: params(val)?,
            label: s(val, "label"),
            icon: icon_of(val),
            badge: opt_s(val, "badge"),
            tooltip: opt_s(val, "tooltip"),
        },
        _ => return None,
    })
}
