// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The words the screen uses for Senjus (gasho-senju, the trial feature [`SENJU`](crate::trial::SENJU),
//! 4rtofl/Gasho.Epic#782), as gasho-web's `lib/senju.ts` has them: the levels of a session's screen tools, a Senju's
//! policy, its desktop and how it stands; and what a question with `screen` offers to answer.

use std::borrow::Cow;

use crate::dashboard::session_label;
use crate::devices_cards::{CardNote, Tone};
use crate::i18n;
use crate::state::{
    BrowserAsk, MachineInfo, PermissionDecision, ScreenAsk, ScreenGrant, ScreenLevel, ScreenSession, SenjuInfo,
    SenjuPolicy,
};

/// A level, as a question, a grant and the grant dialog say it.
pub fn level_text(level: ScreenLevel) -> Cow<'static, str> {
    i18n::text(match level {
        ScreenLevel::View => "senju-level-view",
        ScreenLevel::Operate => "senju-level-operate",
        ScreenLevel::Unknown => "senju-level-use",
    })
}

/// What a level lets a session do, for the grant dialog.
pub fn level_note(level: ScreenLevel) -> Cow<'static, str> {
    i18n::text(match level {
        ScreenLevel::View => "senju-level-view-note",
        ScreenLevel::Operate | ScreenLevel::Unknown => "senju-level-operate-note",
    })
}

/// The levels the grant dialog offers, in its order.
pub const LEVELS: [ScreenLevel; 2] = [ScreenLevel::View, ScreenLevel::Operate];

/// A Senju's policy, with the ids of the texts of its name and of what it means.
pub struct Policy {
    pub id: SenjuPolicy,
    pub label: &'static str,
    pub note: &'static str,
}

/// The policies, in the order the 端末 screen offers them.
pub const POLICIES: [Policy; 4] = [
    Policy {
        id: SenjuPolicy::Off,
        label: "senju-policy-off",
        note: "senju-policy-off-note",
    },
    Policy {
        id: SenjuPolicy::Ask,
        label: "senju-policy-ask",
        note: "senju-policy-ask-note",
    },
    Policy {
        id: SenjuPolicy::View,
        label: "senju-policy-view",
        note: "senju-policy-view-note",
    },
    Policy {
        id: SenjuPolicy::Operate,
        label: "senju-policy-operate",
        note: "senju-policy-operate-note",
    },
];

/// A policy gasho-hub may name that this app does not know is shown as "ask", the default.
pub fn policy_of(senju: &SenjuInfo) -> SenjuPolicy {
    match senju.policy {
        SenjuPolicy::Unknown => SenjuPolicy::Ask,
        known => known,
    }
}

/// The desktop a Senju runs on, as the screen names it; none for one this app does not know.
pub fn platform_text(platform: &str) -> Option<Cow<'static, str>> {
    Some(match platform {
        "windows" => "Windows".into(),
        "macos" => "macOS".into(),
        "x11" => i18n::text("senju-platform-x11"),
        "wayland" => i18n::text("senju-platform-wayland"),
        _ => return None,
    })
}

/// How a Senju stands, in a word: what keeps it from being used first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SenjuState {
    Offline,
    Stopped,
    NeedsHuman,
    Ready,
}

pub fn senju_state(senju: &SenjuInfo) -> SenjuState {
    if !senju.connected {
        SenjuState::Offline
    } else if senju.stopped {
        SenjuState::Stopped
    } else if senju.needs_human.is_some() {
        SenjuState::NeedsHuman
    } else {
        SenjuState::Ready
    }
}

pub fn state_text(state: SenjuState) -> Cow<'static, str> {
    i18n::text(match state {
        SenjuState::Offline => "common-offline",
        SenjuState::Stopped => "senju-stopped",
        SenjuState::NeedsHuman => "senju-needs-human",
        SenjuState::Ready => "common-connected",
    })
}

/// What a Senju's card says when something keeps it from being used: its kill switch, and what it waits for the person
/// to do (gasho-web's `SenjuCard`'s `notes`).
pub fn notes(senju: &SenjuInfo) -> Vec<CardNote> {
    let warn = |text: String| CardNote {
        tone: Tone::Warn,
        text,
        detail: None,
        command: None,
    };
    let mut notes = vec![];
    if senju_state(senju) == SenjuState::Stopped {
        notes.push(warn(i18n::text("senju-stopped-note").into()));
    }
    if let Some(needs) = senju.needs_human.as_ref().filter(|_| senju.connected) {
        notes.push(warn(needs.clone()));
    }
    notes
}

/// A grant, as the session's card says it: 「DELL-PC・操作する」.
pub fn grant_text(grant: &ScreenGrant) -> String {
    i18n::dotted([grant.device_name.as_str(), &level_text(grant.level)])
}

/// A session that uses a Senju, by its name, else the start of its id; with its working server's, when known.
pub fn screen_session_name(session: &ScreenSession, machines: &[MachineInfo]) -> String {
    let machine = machines.iter().find(|m| m.id == session.machine);
    let known = machine.and_then(|m| m.sessions.iter().find(|s| s.session_id == session.session_id));
    let name = match (&session.name, known) {
        (Some(name), _) => name.clone(),
        (None, Some(known)) => session_label(known),
        (None, None) => session.session_id.chars().take(8).collect(),
    };
    match machine {
        Some(m) => i18n::text_with(
            "senju-session-on",
            [("session", name.into()), ("machine", m.name.as_str().into())],
        ),
        None => name,
    }
}

/// Whether `session` is the session named.
pub fn is_session(session: Option<&ScreenSession>, machine: &str, session_id: &str) -> bool {
    session.is_some_and(|s| s.machine == machine && s.session_id == session_id)
}

/// Granting `level` of `senju` to the session: the session the grant to operate moves from, when another one has it.
pub fn moves_from<'a>(
    senju: &'a SenjuInfo,
    level: ScreenLevel,
    machine: &str,
    session_id: &str,
) -> Option<&'a ScreenSession> {
    senju
        .operator
        .as_ref()
        .filter(|operator| level == ScreenLevel::Operate && !is_session(Some(operator), machine, session_id))
}

/// The Senju the grant dialog picks first: the first one whose policy lets it be used.
pub fn first_grantable(devices: &[SenjuInfo]) -> Option<&SenjuInfo> {
    devices.iter().find(|d| policy_of(d) != SenjuPolicy::Off)
}

/// What a question with `screen` asks for: 「DELL-PC の画面を操作する」.
pub fn ask_text(ask: &ScreenAsk) -> String {
    let id = match ask.level {
        ScreenLevel::View => "senju-ask-view",
        ScreenLevel::Operate => "senju-ask-operate",
        ScreenLevel::Unknown => "senju-ask-use",
    };
    i18n::text_with(id, [("device", ask.device_name.as_str().into())])
}

/// A button of a question with `screen`: its answer, and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenAnswer {
    pub decision: PermissionDecision,
    pub label: Cow<'static, str>,
    /// What it says of itself under the pointer.
    pub title: String,
}

/// What a question with `screen` offers, in order, besides 断る (deny): this once and for the rest of the session;
/// while another session operates the Senju (`holder`), moving the grant to this one only. `always` is the question's
/// own words for "always", when it has them: gasho-daemon has them in Japanese alone, and on a screen in another
/// language what the app says stands in for them.
pub fn screen_answers(ask: &ScreenAsk, always: Option<&str>) -> Vec<ScreenAnswer> {
    let always = always.filter(|_| *i18n::in_use() == i18n::JAPANESE);
    let always_title = |id: &str| always.map_or_else(|| i18n::text(id).into(), str::to_owned);
    match &ask.holder {
        Some(_) => vec![ScreenAnswer {
            decision: PermissionDecision::Always,
            label: i18n::text("senju-answer-move"),
            title: always_title("senju-answer-move-tip"),
        }],
        None => once_or_for_the_session(always_title(match ask.level {
            ScreenLevel::View => "senju-answer-session-view-tip",
            ScreenLevel::Operate => "senju-answer-session-operate-tip",
            ScreenLevel::Unknown => "senju-answer-session-use-tip",
        })),
    }
}

/// The site of `ask` as the question names it: an `https` one by its host alone.
pub fn site_name(ask: &BrowserAsk) -> &str {
    ask.site.strip_prefix("https://").unwrap_or(&ask.site)
}

/// As [`screen_answers`], of a question about a site, which offers the rest of the session only with an `always`.
pub fn site_answers(ask: &BrowserAsk, always: Option<&str>) -> Vec<ScreenAnswer> {
    let said = always.filter(|_| *i18n::in_use() == i18n::JAPANESE);
    let title = said.map_or_else(
        || i18n::text_with("browser-ask-session-tip", [("site", ask.site.as_str().into())]),
        str::to_owned,
    );
    let mut answers = once_or_for_the_session(title);
    answers.retain(|answer| answer.decision != PermissionDecision::Always || always.is_some());
    answers
}

/// This once, or for the rest of the session, which `always` says in full.
fn once_or_for_the_session(always: String) -> Vec<ScreenAnswer> {
    vec![
        ScreenAnswer {
            decision: PermissionDecision::Allow,
            label: i18n::text("senju-answer-once"),
            title: i18n::text("senju-answer-once-tip").into(),
        },
        ScreenAnswer {
            decision: PermissionDecision::Always,
            label: i18n::text("senju-answer-session"),
            title: always,
        },
    ]
}

/// The answer a key gives to a question with `screen` (gasho-web's `useCardKeys`): 1 this once (not while another
/// session operates the Senju), 2 for the rest of the session (or moving it), 3 and Esc refuse it.
pub fn screen_key(ask: &ScreenAsk, key: &str) -> Option<PermissionDecision> {
    answer_key(ask.holder.is_none(), key)
}

/// As [`screen_key`]; `once`, this once is offered.
pub fn answer_key(once: bool, key: &str) -> Option<PermissionDecision> {
    match key {
        "1" if once => Some(PermissionDecision::Allow),
        "2" => Some(PermissionDecision::Always),
        "3" | "escape" => Some(PermissionDecision::Deny),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn senju(value: serde_json::Value) -> SenjuInfo {
        serde_json::from_value(value).unwrap()
    }

    fn ask(value: serde_json::Value) -> ScreenAsk {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn a_senju_stands_by_what_keeps_it_from_being_used_first() {
        let base = json!({"id": "s1", "name": "DELL-PC", "connected": true, "screens": [], "policy": "ask"});
        assert_eq!(senju_state(&senju(base.clone())), SenjuState::Ready);
        let mut offline = base.clone();
        offline["connected"] = json!(false);
        offline["stopped"] = json!(true);
        assert_eq!(senju_state(&senju(offline)), SenjuState::Offline);
        let mut stopped = base.clone();
        stopped["stopped"] = json!(true);
        stopped["needsHuman"] = json!("UAC の確認に答えてください");
        assert_eq!(senju_state(&senju(stopped)), SenjuState::Stopped);
        let mut waiting = base;
        waiting["needsHuman"] = json!("UAC の確認に答えてください");
        assert_eq!(senju_state(&senju(waiting)), SenjuState::NeedsHuman);
    }

    // gasho-web's `SenjuCard`: what it waits for the person to do is said in its own words, with no lead of its own,
    // and only while it is connected; the kill switch, while it is on.
    #[test]
    fn a_senjus_notes_say_what_it_waits_for_in_its_own_words() {
        let words = |value: serde_json::Value| -> Vec<(Tone, String)> {
            notes(&senju(value)).into_iter().map(|n| (n.tone, n.text)).collect()
        };
        let base = json!({"id": "s1", "name": "DELL-PC", "connected": true, "screens": [], "policy": "ask"});
        assert_eq!(words(base.clone()), []);
        let mut waiting = base.clone();
        waiting["needsHuman"] = json!("UAC の確認に答えてください");
        assert_eq!(
            words(waiting.clone()),
            [(Tone::Warn, "UAC の確認に答えてください".to_owned())]
        );
        let mut stopped = waiting.clone();
        stopped["stopped"] = json!(true);
        assert_eq!(
            words(stopped),
            [
                (
                    Tone::Warn,
                    "止めるスイッチが入っています。画面の道具の呼び出しはすべて断り、許可も消えました。".to_owned()
                ),
                (Tone::Warn, "UAC の確認に答えてください".to_owned()),
            ]
        );
        waiting["connected"] = json!(false);
        assert_eq!(words(waiting), [], "offline, it says nothing of it");
    }

    #[test]
    fn a_policy_this_app_does_not_know_is_shown_as_ask() {
        let s = senju(json!({"id": "s1", "name": "PC", "connected": true, "screens": [], "policy": "later"}));
        assert_eq!(s.policy, SenjuPolicy::Unknown);
        assert_eq!(policy_of(&s), SenjuPolicy::Ask);
        let off = senju(json!({"id": "s2", "name": "PC", "connected": true, "screens": [], "policy": "off"}));
        assert_eq!(policy_of(&off), SenjuPolicy::Off);
        assert_eq!(first_grantable(&[off, s]).map(|s| s.id.as_str()), Some("s1"));
    }

    #[test]
    fn a_question_offers_this_once_and_the_session_or_only_moving_it_from_its_holder() {
        let plain = ask(json!({"device": "s1", "deviceName": "DELL-PC", "level": "view"}));
        let answers = screen_answers(&plain, Some("このセッションのあいだ、画面を見る"));
        let offered: Vec<_> = answers.iter().map(|a| (a.decision, &*a.label)).collect();
        assert_eq!(
            offered,
            [
                (PermissionDecision::Allow, "今回だけ"),
                (PermissionDecision::Always, "このセッションのあいだ"),
            ]
        );
        assert_eq!(answers[1].title, "このセッションのあいだ、画面を見る");
        assert_eq!(screen_key(&plain, "1"), Some(PermissionDecision::Allow));

        let held = ask(json!({
            "device": "s1", "deviceName": "DELL-PC", "level": "operate",
            "holder": {"machine": "m1", "sessionId": "abcdef123456", "name": "build"}
        }));
        let answers = screen_answers(&held, None);
        assert_eq!(answers.len(), 1);
        assert_eq!(answers[0].decision, PermissionDecision::Always);
        assert_eq!(answers[0].label, "このセッションに移す");
        assert_eq!(screen_key(&held, "1"), None);
        assert_eq!(screen_key(&held, "2"), Some(PermissionDecision::Always));
        assert_eq!(screen_key(&held, "escape"), Some(PermissionDecision::Deny));
    }

    // 4rtofl/Gasho.GPUI#818's condition 5: gasho-daemon says "always" in Japanese alone.
    #[test]
    fn a_question_about_a_site_offers_the_session_only_with_an_always_in_the_language_of_the_screen() {
        let site: BrowserAsk = serde_json::from_value(json!({"site": "https://docs.example.com"})).unwrap();
        let always = "このセッションのあいだ、https://docs.example.com をブラウザーで開いて操作する";
        for (language, title) in [
            (&i18n::JAPANESE, always),
            (
                &i18n::ENGLISH,
                "Open and control https://docs.example.com in the browser for the rest of this session",
            ),
        ] {
            i18n::use_language_on_this_thread(language);
            let answers = site_answers(&site, Some(always));
            let offered: Vec<_> = answers.iter().map(|a| a.decision).collect();
            assert_eq!(offered, [PermissionDecision::Allow, PermissionDecision::Always]);
            assert_eq!(answers[1].title, title);
            let once = site_answers(&site, None);
            assert_eq!(once.len(), 1);
            assert_eq!(once[0].decision, PermissionDecision::Allow);
        }
        i18n::use_language_on_this_thread(&i18n::JAPANESE);
    }

    #[test]
    fn a_session_is_named_by_its_name_else_by_its_list_else_by_its_id() {
        let machines: Vec<MachineInfo> = serde_json::from_value(json!([{
            "id": "m1", "name": "work", "connected": true,
            "sessions": [{"sessionId": "abcdef123456", "cwd": "/home/x/repo", "name": "直すもの"}]
        }]))
        .unwrap();
        let named = ScreenSession {
            machine: "m1".into(),
            session_id: "abcdef123456".into(),
            name: Some("build".into()),
        };
        assert_eq!(screen_session_name(&named, &machines), "build（work）");
        let listed = ScreenSession {
            name: None,
            ..named.clone()
        };
        assert_eq!(screen_session_name(&listed, &machines), "直すもの（work）");
        let unknown = ScreenSession {
            machine: "m9".into(),
            session_id: "0123456789".into(),
            name: None,
        };
        assert_eq!(screen_session_name(&unknown, &machines), "01234567");
    }

    #[test]
    fn operating_moves_the_grant_only_from_another_session() {
        let s = senju(json!({
            "id": "s1", "name": "PC", "connected": true, "screens": [], "policy": "ask",
            "operator": {"machine": "m1", "sessionId": "other"}
        }));
        assert!(moves_from(&s, ScreenLevel::Operate, "m1", "mine").is_some());
        assert!(moves_from(&s, ScreenLevel::View, "m1", "mine").is_none());
        assert!(moves_from(&s, ScreenLevel::Operate, "m1", "other").is_none());
    }
}
