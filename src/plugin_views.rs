// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which part draws a view of a plugin of plugin API 2 (4rtofl/Gasho.Epic#1177): the contribution's `parts`, in their
//! order, skipping one that cannot draw here and now. The app part (app.wasm, run by this app: src/app_part.rs) while
//! the trial feature wasm-plugins is built in (Gasho Canary), when this app can run it; the daemon part on a working server that runs
//! its component; the hub part while gasho-hub runs it (4rtofl/Gasho.Epic#1176). A view whose part fails to start goes
//! to the next ([`ViewParts::next`]).

use crate::app_part;
use crate::i18n;
use crate::plugin::{Contribution, PartKind, PluginDaemonState, PluginInfo};
use crate::state::MachineInfo;

/// The places a plugin's views can show in, as gasho-plugin.json `wasm.contributes` names them, with the place's slot
/// (`view-context.slot`) and the part it belongs to (what draws it when its `parts` are left out).
pub const PLACES: &[(&str, &str, PartKind)] = &[("answerSelection", "answer-selection", PartKind::Daemon)];

/// What can draw a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    App,
    /// Its daemon part on the working server `machine`.
    Daemon(String),
    Hub,
}

impl Source {
    pub fn part(&self) -> PartKind {
        match self {
            Source::App => PartKind::App,
            Source::Daemon(_) => PartKind::Daemon,
            Source::Hub => PartKind::Hub,
        }
    }

    /// The working server of a daemon part.
    pub fn machine(&self) -> Option<&str> {
        match self {
            Source::Daemon(m) => Some(m),
            _ => None,
        }
    }
}

/// Why none of a view's parts can draw it.
pub fn no_part() -> String {
    i18n::text("plugins-view-no-part").into()
}

/// The parts that can draw a contribution, in its order, as they stand: `machine` is the working server the view is
/// for (the session's), whose daemon part comes before any other's.
pub fn sources(
    info: &PluginInfo,
    contribution: &Contribution,
    place_part: PartKind,
    wasm_on: bool,
    machines: &[MachineInfo],
    machine: Option<&str>,
) -> Vec<Source> {
    let parts = contribution.parts.clone().unwrap_or_else(|| vec![place_part]);
    let mut out = Vec::new();
    for part in parts {
        let source = match part {
            PartKind::App if wasm_on && app_part::why_not_run(info).is_none() => Some(Source::App),
            PartKind::Daemon => daemon_machine(info, machines, machine).map(Source::Daemon),
            PartKind::Hub if info.hub.as_ref().is_some_and(|h| h.state == PluginDaemonState::Running) => {
                Some(Source::Hub)
            }
            _ => None,
        };
        if let Some(s) = source
            && !out.contains(&s)
        {
            out.push(s);
        }
    }
    out
}

/// The working server whose daemon part (its component) draws: `machine` when it runs there, else the first connected
/// one that runs it.
fn daemon_machine(info: &PluginInfo, machines: &[MachineInfo], machine: Option<&str>) -> Option<String> {
    let runs = |id: &str| {
        machines.iter().any(|m| m.id == id && m.connected)
            && info
                .daemon
                .get(id)
                .is_some_and(|d| d.wasm && d.state == PluginDaemonState::Running)
    };
    if let Some(m) = machine.filter(|m| runs(m)) {
        return Some(m.to_owned());
    }
    machines
        .iter()
        .map(|m| m.id.as_str())
        .find(|m| runs(m))
        .map(str::to_owned)
}

/// A contribution of a place, of a plugin: what lists it (an item of the selection's menu).
#[derive(Debug, Clone, PartialEq)]
pub struct Contributed {
    pub plugin: String,
    pub contribution: Contribution,
    pub place_part: PartKind,
}

/// The contributions of `place` (gasho-plugin.json `wasm.contributes`'s key) of the plugins enabled, in the plugins'
/// order, then the manifest's. Without the trial feature wasm-plugins (`wasm_on`, Gasho), none.
pub fn contributed(plugins: &[PluginInfo], place: &str, wasm_on: bool) -> Vec<Contributed> {
    if !wasm_on {
        return Vec::new();
    }
    let Some((_, _, place_part)) = PLACES.iter().find(|(p, _, _)| *p == place) else {
        return Vec::new();
    };
    plugins
        .iter()
        .filter(|p| p.enabled)
        .filter_map(|p| Some((p, p.manifest.wasm.as_ref()?.contributes.get(place)?)))
        .flat_map(|(p, list)| {
            list.iter().map(|c| Contributed {
                plugin: p.id.clone(),
                contribution: c.clone(),
                place_part: *place_part,
            })
        })
        .collect()
}

/// The slot of `place` (`view-context.slot`).
pub fn slot(place: &str) -> Option<&'static str> {
    PLACES.iter().find(|(p, _, _)| *p == place).map(|(_, s, _)| *s)
}

/// The parts a view tries, and the one drawing it.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewParts {
    pub sources: Vec<Source>,
    pub at: usize,
}

impl ViewParts {
    pub fn new(sources: Vec<Source>) -> Self {
        Self { sources, at: 0 }
    }

    pub fn current(&self) -> Option<&Source> {
        self.sources.get(self.at)
    }

    /// The current part cannot draw (it does not start, or it ended): the next, if there is one.
    pub fn next_source(&mut self) -> Option<&Source> {
        if self.at < self.sources.len() {
            self.at += 1;
        }
        self.current()
    }
}

/// What a view of the place "answerSelection" is opened with: the text picked in a reply, the reply's text, and what is
/// before and after the text picked in it (its first place there).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnswerPick {
    pub selected: String,
    pub reply: String,
    pub before: String,
    pub after: String,
}

/// The pick `selected` of the conversation `entries`: in the newest reply that has it (the text of an agent's entry, its
/// texts one after another); a pick that is in none (it runs across replies, or its Markdown is drawn otherwise than
/// written) is the reply itself, with nothing before or after it.
pub fn answer_pick(entries: &[crate::state::TranscriptEntry], selected: &str) -> AnswerPick {
    use crate::state::{TranscriptBlock, TranscriptRole};
    let selected = selected.trim();
    let found = entries
        .iter()
        .rev()
        .filter(|e| e.role == TranscriptRole::Assistant)
        .find_map(|e| {
            let reply: Vec<&str> = e
                .blocks
                .iter()
                .filter_map(|b| match b {
                    TranscriptBlock::Text { text } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            let reply = reply.join("\n\n");
            let at = reply.find(selected)?;
            Some(AnswerPick {
                selected: selected.to_owned(),
                before: reply[..at].to_owned(),
                after: reply[at + selected.len()..].to_owned(),
                reply,
            })
        });
    found.unwrap_or_else(|| AnswerPick {
        selected: selected.to_owned(),
        reply: selected.to_owned(),
        ..AnswerPick::default()
    })
}

/// Where a view is opened, and with what: the place's slot, the contribution's id, the session it is for (its working
/// server and its id) and the pick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewOpen {
    pub slot: String,
    pub id: String,
    pub session: Option<(String, String)>,
    pub pick: Option<AnswerPick>,
    /// The width this app shows the view in is a phone's.
    pub narrow: bool,
}

impl ViewOpen {
    /// As protocol's `PluginViewContext`, for `plugin.view.render` (its daemon part's, its hub part's).
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({
            "slot": self.slot,
            "id": self.id,
            "app": {"kind": "gpui", "revision": crate::plugin_tree::REVISION, "narrow": self.narrow, "settings": {}},
        });
        if let Some((_, session)) = &self.session {
            v["sessionId"] = session.clone().into();
        }
        if let Some(p) = &self.pick {
            v["selectedText"] = p.selected.clone().into();
            v["replyText"] = p.reply.clone().into();
            v["textBefore"] = p.before.clone().into();
            v["textAfter"] = p.after.clone().into();
        }
        v
    }

    /// As the app part's view-context: the session as the app parts read it of `machines`.
    pub fn to_context(
        &self,
        machines: &[MachineInfo],
        settings: &serde_json::Map<String, serde_json::Value>,
    ) -> gasho_wasm_host::core::ViewContext {
        let session = self.session.as_ref().and_then(|(machine, id)| {
            app_part::servers_of(machines, None)
                .sessions
                .into_iter()
                .find(|s| &s.machine == machine && &s.id == id)
        });
        gasho_wasm_host::core::ViewContext {
            slot: self.slot.clone(),
            id: self.id.clone(),
            session,
            selected_text: self.pick.as_ref().map(|p| p.selected.clone()),
            reply_text: self.pick.as_ref().map(|p| p.reply.clone()),
            text_before: self.pick.as_ref().map(|p| p.before.clone()),
            text_after: self.pick.as_ref().map(|p| p.after.clone()),
            app: app_part::app_info(self.narrow, settings),
            ..Default::default()
        }
    }
}
