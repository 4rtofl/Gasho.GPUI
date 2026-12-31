// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The commands of Claude Code that the message box does itself rather than send (4rtofl/Gasho.Epic#1750, the trial
//! feature slash-commands): those gasho-daemon refuses because the box has a button for what they do. `/model` and
//! `/effort` open the list of their button or pick in it, `/ultracode` and `/fast` switch the tool, and `/usage`
//! (`/cost`, `/stats`) opens the usage details. What each does is what its button does: for this session only, a model
//! or a switch going with the next message. Every other command is sent, and gasho-daemon refuses those it does not
//! type.

use gasho_gpui::i18n;
use gasho_gpui::model::{self, KEEP};
use gasho_gpui::state::{CLAUDE, SessionProfile};
use gpui::{Context, Window};

use super::pickers::{MORE, Pickers, Tool};
use super::{INPUT, Popover, Root, Route, Screen};

/// A command the box does, with what follows its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command<'a> {
    Model(&'a str),
    Effort(&'a str),
    Tool(Tool, &'a str),
    Usage,
}

impl<'a> Command<'a> {
    /// The command `text` is, its name in any case. A text of several lines is none: it is sent, and what was written
    /// stays in the box as gasho-daemon refuses it.
    fn of(text: &'a str) -> Option<Self> {
        let written = text.trim().strip_prefix('/')?;
        if written.contains(['\n', '\r']) {
            return None;
        }
        let (name, value) = written.split_once(char::is_whitespace).unwrap_or((written, ""));
        let value = value.trim();
        match name.to_lowercase().as_str() {
            "model" => Some(Self::Model(value)),
            // gasho-daemon types these two: they are for the session alone.
            "effort" if matches!(folded(value).as_str(), "ultracode on" | "ultracode off") => None,
            "effort" => Some(Self::Effort(value)),
            "ultracode" => Some(Self::Tool(Tool::Ultracode, value)),
            "fast" => Some(Self::Tool(Tool::Fast, value)),
            "usage" | "cost" | "stats" => Some(Self::Usage),
            _ => None,
        }
    }

    /// The feature of the working server it needs, and the ids of what is said where the session does not have it, and
    /// where its model has it not.
    fn needs(self) -> Option<(&'static str, [&'static str; 2])> {
        match self {
            Self::Model(_) => Some(("model", ["composer-session-no-model", "composer-model-no-model"])),
            Self::Effort(_) => Some(("effort", ["composer-session-no-effort", "composer-model-no-effort"])),
            Self::Tool(Tool::Ultracode, _) => Some((
                "ultracode",
                ["composer-session-no-ultracode", "composer-model-no-ultracode"],
            )),
            Self::Tool(Tool::Fast, _) => Some(("fast", ["composer-session-no-fast", "composer-model-no-fast"])),
            // No command of Gasho's switches these: they have their rows in the menu of the tools alone.
            Self::Tool(Tool::Plan | Tool::Goal | Tool::Orchestration | Tool::Simplify, _) | Self::Usage => None,
        }
    }
}

/// `text` as it is compared: in lower case, with one space between its words.
fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The id of the model `name` says among those of the list and of 「その他のモデル」: by its id ("sonnet"), by its name
/// ("Sonnet 5.5"), or by the first word of its name ("mythos"), the first in the list's order. The default without a row
/// of its own is the model it stands for, as the list shows it.
fn model_named<'a>(pickers: &'a Pickers, name: &str) -> Option<&'a str> {
    let wanted = match folded(name).as_str() {
        "" => return None,
        name if name == folded(&i18n::text("common-default")) => "default".to_owned(),
        name => name.to_owned(),
    };
    let models = move || pickers.models.iter().chain(&pickers.more).filter(|m| m.id != MORE);
    models()
        .find(|m| m.id != KEEP && m.id.to_lowercase() == wanted)
        .or_else(|| models().find(|m| m.default && wanted == "default"))
        .or_else(|| models().find(|m| folded(&m.name) == wanted))
        .or_else(|| models().find(|m| folded(&m.name).split(' ').next() == Some(wanted.as_str())))
        .map(|m| m.id.as_str())
}

/// Does what is written in the message box where it is one of the commands: whether it was. The box is emptied, and
/// nothing is sent; where the session has not what the command switches, the bubble over the box says so.
pub(super) fn take(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    if root.composing(&[INPUT], cx) {
        return false;
    }
    let text = root.value(INPUT, cx);
    let Some(command) = Command::of(&text) else {
        return false;
    };
    let Screen::Connected(live) = &root.screen else {
        return false;
    };
    let Some((machine, session)) = live.open_session() else {
        return false;
    };
    // gasho-daemon refuses the commands to Claude Code alone.
    if session.agent() != CLAUDE || !session.managed || !machine.connected {
        return false;
    }
    // The details are over the footer, which only the session's screen has.
    if command == Command::Usage && !matches!(live.route, Route::Session { .. }) {
        return false;
    }
    // Where the working server switches it and the box has no button for it, it is the model that has it not.
    let by_model = command.needs().is_some_and(|(feature, _)| {
        session.profile != Some(SessionProfile::Chat)
            && model::supports(&machine.features, feature)
            && machine.can_do(CLAUDE, feature)
    });

    // Closed as by a press outside it, or it would be closed by what opens it again.
    root.popover = None;
    root.dismissed = None;
    // What was said over the box is of what was there before.
    root.box_rewritten(cx);
    let done = run(root, command, window, cx);
    let refused = command
        .needs()
        .filter(|_| !done)
        .map(|(_, whose)| i18n::text(whose[usize::from(by_model)]));
    if let (Some(detail), Some(refused)) = (root.detail_mut(), refused) {
        detail.error = Some(refused.into());
    }
    if let Some(key) = root.open_key() {
        root.update_composer(cx, |composer| composer.remember(key, &text));
    }
    root.set_value(INPUT, "", cx);
    cx.notify();
    true
}

/// Does `command` as its button does: false where the box has none for it.
fn run(root: &mut Root, command: Command<'_>, window: &mut Window, cx: &mut Context<Root>) -> bool {
    // The names are looked for among the upper rows and the others, whichever were open.
    if let Some(detail) = root.detail_mut() {
        detail.models_more = false;
    }
    let pickers = root.box_pickers();
    match command {
        Command::Model(name) => {
            let Some(pickers) = pickers.filter(|p| !p.models.is_empty()) else {
                return false;
            };
            match model_named(&pickers, name) {
                Some(id) => root.pick(pickers.pick_model(id), false, cx),
                None => root.toggle_list(Popover::Model, true, window, cx),
            }
        }
        Command::Effort(name) => {
            let Some((pickers, slider)) = pickers.and_then(|p| p.efforts.clone().map(|slider| (p, slider))) else {
                return false;
            };
            let wanted = folded(name);
            let level = (slider.levels.into_iter())
                .find(|level| [&level.id, &level.name].into_iter().any(|name| folded(name) == wanted));
            match level {
                Some(level) => root.pick(pickers.pick_effort(level.id), false, cx),
                None if pickers.menu => root.toggle_list(Popover::Effort, true, window, cx),
                None => root.toggle_effort_slider(window, cx),
            }
        }
        Command::Tool(tool, value) => {
            let tools = pickers.and_then(|p| p.tools);
            let Some((_, switch)) = tools.and_then(|t| t.rows().find(|(of, _)| *of == tool)) else {
                return false;
            };
            let to = match value.to_lowercase().as_str() {
                "" => !switch.value,
                "on" => true,
                "off" => false,
                _ => {
                    root.toggle_list(Popover::Tools, true, window, cx);
                    return true;
                }
            };
            if to != switch.value {
                root.toggle_prompt_tool(tool, switch.current, cx);
            }
        }
        Command::Usage => root.toggle_popover(Popover::Usage, cx),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_commands_of_the_table_are_the_box_s_and_no_others() {
        let of = Command::of;
        assert_eq!(of("/model"), Some(Command::Model("")));
        assert_eq!(of("  /MODEL  Opus 5.5 "), Some(Command::Model("Opus 5.5")));
        assert_eq!(of("/effort max"), Some(Command::Effort("max")));
        assert_eq!(of("/ultracode"), Some(Command::Tool(Tool::Ultracode, "")));
        assert_eq!(of("/fast on"), Some(Command::Tool(Tool::Fast, "on")));
        for text in ["/usage", "/cost", "/stats"] {
            assert_eq!(of(text), Some(Command::Usage), "{text}");
        }
        for text in [
            "/rewind",
            "/help",
            "/status",
            "/memory",
            "/hooks",
            "/models の説明をして",
            "/model:fast",
            "/faster",
            "/ model",
            "model",
            "/effort ultracode on",
            "/effort  Ultracode OFF",
            "/model\nsonnet",
        ] {
            assert_eq!(of(text), None, "{text}");
        }
        assert_eq!(of("/effort ultracode"), Some(Command::Effort("ultracode")));
    }
}
