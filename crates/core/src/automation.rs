// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The automations of a working server (4rtofl/Gasho.Epic#251; docs/automations.md
//! of 4rtofl/Gasho.Hub): what gasho-daemon tells of them ([`crate::state::MachineInfo::automations`]), what each run
//! started or let pass (`automation.runs`), and what the 「自動処理」 screen says of them, as gasho-web's
//! `lib/automations.ts`. With the trial feature [`crate::trial::REACTIONS`] (4rtofl/Gasho.Epic#823), the screens call
//! them Reactions: each has a name and an emoji, its own conversation, and its runs posted in it.

use std::borrow::Cow;

use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::calendar::{civil_from_days, day_and_second};
use crate::{i18n, local_time};

/// What starts an automation's session: an event on GitHub, a time, or a session that stopped. `repo`: the repository
/// on GitHub ("owner/name"). `author`: by this login only. `body`: whose text has this in it, as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AutomationTrigger {
    /// A review submitted on a pull request. `state`: of this verdict only.
    Review {
        repo: String,
        author: Option<String>,
        state: Option<String>,
        body: Option<String>,
    },
    /// The checks of a pull request's head commit have all ended. `conclusion`: ending so only.
    Checks { repo: String, conclusion: Option<String> },
    /// A comment on an issue or a pull request. `on`: on these only ("issue" or "pr").
    Comment {
        repo: String,
        on: Option<String>,
        author: Option<String>,
        body: Option<String>,
    },
    /// Every day at `at` ("HH:MM", the working server's local time), or on the days `days` only.
    Schedule {
        at: String,
        #[serde(default)]
        days: Option<Vec<String>>,
    },
    /// A review requested of a person on a pull request. `reviewer`: of
    /// this login only, or "@me".
    #[serde(rename_all = "camelCase")]
    ReviewRequest {
        repo: String,
        reviewer: Option<String>,
        author: Option<String>,
    },
    /// A session that gasho-daemon started stopped, in the folder `folder` or below it (4rtofl/Gasho.Epic#1251).
    /// `state`: this way only ("question" or "ended"). `body`: whose question, or last reply, has this in it. Told of
    /// by Gasho Canary only ([`crate::trial::stopped_trigger`]).
    Session {
        #[serde(rename = "in")]
        folder: String,
        state: Option<String>,
        body: Option<String>,
    },
    /// One of a later gasho-daemon, which this app does not know.
    #[serde(other)]
    Unknown,
}

/// Where an automation starts its session: the worktree that has the pull request's branch checked out (of a session
/// that stopped, that session's folder), or `path`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AutomationFolder {
    Worktree,
    Path {
        path: String,
    },
    #[serde(other)]
    Unknown,
}

/// An automation: when its trigger happens, gasho-daemon starts a session in its folder and sends it its prompt.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Automation {
    pub id: String,
    pub name: String,
    /// One emoji the Reaction is shown by; none shows the initials of its name ([`glyph`]).
    #[serde(default, deserialize_with = "crate::state::empty_as_none")]
    pub emoji: Option<String>,
    /// Made on the screen and not defined yet: it has no trigger, folder nor prompt, and is not enabled until its
    /// conversation defines them (`gasho-daemon automation edit`).
    #[serde(default, deserialize_with = "crate::state::null_as_default")]
    pub draft: bool,
    /// None while it is a draft.
    #[serde(default)]
    pub trigger: Option<AutomationTrigger>,
    #[serde(default)]
    pub folder: Option<AutomationFolder>,
    /// The text sent, with `{number}` and the others filled in with the event's.
    #[serde(default)]
    pub prompt: Option<String>,
    /// false: paused.
    pub enabled: bool,
    /// When it last started a session or let an event pass (ms since the epoch).
    #[serde(default)]
    pub last_run_at: Option<f64>,
    /// Why GitHub could not be read for it the last time.
    #[serde(default)]
    pub error: Option<String>,
    /// Its sessions start with Claude in Chrome.
    #[serde(default)]
    pub chrome: bool,
    /// The session of its conversation, which gasho-daemon starts (`automation.create`, `automation.chat`): its
    /// [`crate::state::SessionInfo::automation_id`] is this one's id. None for one made before Reactions, until its
    /// conversation is opened.
    #[serde(default)]
    pub chat_session_id: Option<String>,
}

impl Automation {
    /// What runs it: its trigger, or none while it is a draft.
    pub fn defined(&self) -> Option<(&AutomationTrigger, &AutomationFolder, &str)> {
        match (&self.trigger, &self.folder, &self.prompt) {
            (Some(trigger), Some(folder), Some(prompt)) if !self.draft => Some((trigger, folder, prompt)),
            _ => None,
        }
    }

    /// Whether ▷ can run it now: defined, and in a folder of its own (the worktree of a pull request's branch needs
    /// one, and the folder of a session that stopped such a session, which ▷ has none of). A paused one runs too.
    pub fn runs_by_hand(&self) -> bool {
        self.defined()
            .is_some_and(|(_, folder, _)| matches!(folder, AutomationFolder::Path { .. }))
    }
}

/// The initials of `name` (EasyUI's AvatarStack's `getInitials`): the first character of each of its first two words,
/// in upper case; 「?」 for a name of none.
pub fn initials(name: &str) -> String {
    let initials: String = name
        .split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect();
    if initials.is_empty() { "?".into() } else { initials }
}

/// What a Reaction is shown by: its emoji (true), or the initials of its name (false).
pub fn glyph(automation: &Automation) -> (String, bool) {
    match &automation.emoji {
        Some(emoji) => (emoji.clone(), true),
        None => (initials(&automation.name), false),
    }
}

/// The Reactions `items` (by the index given with each, and when each last ran) in the order they ran: the one that
/// began last first, those that never ran at the end, each in the order given where they are the same.
pub fn by_run<T>(mut items: Vec<(Option<f64>, T)>) -> Vec<T> {
    // Stable: those of the same time keep the order given.
    items.sort_by(|(a, _), (b, _)| {
        let key = |at: &Option<f64>| at.filter(|at| *at > 0.).unwrap_or(f64::NEG_INFINITY);
        key(b).total_cmp(&key(a))
    });
    items.into_iter().map(|(_, item)| item).collect()
}

/// `at` (ms since the epoch) as the month, day and time of day `offset` seconds east of UTC: 「12/05 14:04」, as the
/// sidebar's tooltip of a Reaction tells when it last ran.
pub fn month_day_time(at: f64, offset: i64) -> String {
    let (day, _) = day_and_second(at, offset);
    let (_, month, day) = civil_from_days(day);
    let day = crate::i18n::dates::month_day_in_figures(month, &format!("{day:02}"));
    format!("{day} {}", local_time::clock_time(at, offset))
}

/// The event that ran an automation.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AutomationEvent {
    /// "review", "checks", "comment", "schedule", "reviewRequest" or "session".
    pub kind: String,
    /// When it happened (ms since the epoch).
    pub at: f64,
    pub repo: Option<String>,
    pub number: Option<u64>,
    /// The pull request's or the issue's, or the name of the session that stopped.
    pub title: Option<String>,
    /// The review's, comment's or pull request's page on GitHub.
    pub url: Option<String>,
    /// Who reviewed or commented; for a reviewRequest, who opened the pull request.
    pub author: Option<String>,
    /// For a reviewRequest: of whom the review was requested.
    pub reviewer: Option<String>,
    /// A review's verdict, how the checks ended, or how a session stopped.
    pub state: Option<String>,
}

/// What an event of an automation started, or why it started nothing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRun {
    pub id: String,
    /// The automation it is of.
    #[serde(default)]
    pub automation_id: String,
    /// The automation's name then.
    pub name: String,
    pub at: f64,
    pub event: AutomationEvent,
    /// The session started.
    #[serde(default)]
    pub session_id: Option<String>,
    /// "noWorktree", "dailyLimit" or "launchFailed".
    #[serde(default)]
    pub skipped: Option<String>,
    /// What went wrong, or why there is no worktree.
    #[serde(default)]
    pub error: Option<String>,
    /// The last answer of the session it started (at most 4000 characters), once it answered its first prompt: what
    /// the Reaction's conversation posts.
    #[serde(default, deserialize_with = "crate::state::empty_as_none")]
    pub summary: Option<String>,
    /// When the session it started answered its first prompt, or ended before it did (with no summary).
    #[serde(default)]
    pub finished_at: Option<f64>,
}

impl AutomationRun {
    /// Whether the session it started still works on its prompt: one started and not finished.
    pub fn working(&self) -> bool {
        self.session_id.is_some() && self.skipped.is_none() && self.finished_at.is_none()
    }
}

/// A list of what gasho-daemon told, without the items this app cannot read (of a later gasho-daemon): one of them
/// would otherwise lose the whole list, or the whole working server.
pub fn readable<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: for<'a> Deserialize<'a>,
{
    let Some(Value::Array(list)) = Option::<Value>::deserialize(deserializer)? else {
        return Ok(None);
    };
    Ok(Some(
        list.into_iter().filter_map(|item| T::deserialize(item).ok()).collect(),
    ))
}

fn review_state(state: &str) -> Cow<'_, str> {
    i18n::text(match state {
        "approved" => "reactions-verdict-approved",
        "changes_requested" => "reactions-verdict-changes-requested",
        "commented" => "reactions-verdict-commented",
        other => return other.into(),
    })
}

fn conclusion(state: &str) -> Cow<'_, str> {
    i18n::text(match state {
        "success" => "reactions-result-success",
        "failure" => "reactions-result-failure",
        other => return other.into(),
    })
}

fn day(day: &str) -> String {
    let week = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
    (week.iter().position(|d| *d == day)).map_or_else(|| day.to_owned(), i18n::dates::weekday)
}

/// 「月・金」, "Mon, Fri": days of the week or names, as a sentence has them.
pub fn side_by_side(names: impl IntoIterator<Item = String>) -> String {
    let joined = names.into_iter().reduce(|before, next| {
        i18n::text_with(
            "reactions-side-by-side",
            [("before", before.into()), ("next", next.into())],
        )
    });
    joined.unwrap_or_default()
}

/// The text `id` with `value` in the place `name`.
fn filled(id: &str, name: &str, value: &str) -> String {
    i18n::text_with(id, [(name, value.into())])
}

/// The event that starts it: 「4rtofl/Gasho.Epic の PR にレビューが付いたとき」 (gasho-web's `triggerText`).
pub fn trigger_text(trigger: &AutomationTrigger) -> String {
    match trigger {
        AutomationTrigger::Review { repo, .. } => filled("reactions-when-review", "repo", repo),
        AutomationTrigger::Checks { repo, .. } => filled("reactions-when-checks", "repo", repo),
        AutomationTrigger::Comment { repo, on, .. } => {
            let id = match on.as_deref() {
                Some("issue") => "reactions-when-comment-issue",
                Some("pr") => "reactions-when-comment-pr",
                _ => "reactions-when-comment",
            };
            filled(id, "repo", repo)
        }
        AutomationTrigger::ReviewRequest { repo, .. } => filled("reactions-when-review-request", "repo", repo),
        AutomationTrigger::Schedule { at, days } => match days.as_deref() {
            Some(days) if !days.is_empty() => {
                let days = side_by_side(days.iter().map(|d| day(d)));
                i18n::text_with(
                    "reactions-when-days",
                    [("days", days.into()), ("time", at.as_str().into())],
                )
            }
            _ => filled("reactions-when-every-day", "time", at),
        },
        AutomationTrigger::Session { state, .. } => i18n::text(crate::trial::stopped_trigger(state.as_deref())).into(),
        AutomationTrigger::Unknown => i18n::text("reactions-when-unknown").into(),
    }
}

/// The conditions on the event, each as the screen says it; none for one that has none (gasho-web's `conditionTexts`).
pub fn condition_texts(trigger: &AutomationTrigger) -> Vec<String> {
    let mut out = Vec::new();
    match trigger {
        AutomationTrigger::Review {
            author, state, body, ..
        } => {
            if let Some(author) = author {
                out.push(filled("reactions-if-reviewed-by", "author", author));
            }
            if let Some(state) = state {
                out.push(match state.as_str() {
                    "approved" => i18n::text("reactions-if-approved").into(),
                    "changes_requested" => i18n::text("reactions-if-changes-requested").into(),
                    "commented" => i18n::text("reactions-if-commented").into(),
                    other => filled("reactions-if-verdict", "state", other),
                });
            }
            if let Some(body) = body {
                out.push(filled("reactions-if-body", "body", body));
            }
        }
        AutomationTrigger::Checks {
            conclusion: Some(c), ..
        } => out.push(match c.as_str() {
            "success" => i18n::text("reactions-if-success").into(),
            "failure" => i18n::text("reactions-if-failure").into(),
            other => filled("reactions-if-result", "state", other),
        }),
        AutomationTrigger::Comment { author, body, .. } => {
            if let Some(author) = author {
                out.push(filled("reactions-if-comment-by", "author", author));
            }
            if let Some(body) = body {
                out.push(filled("reactions-if-body", "body", body));
            }
        }
        AutomationTrigger::ReviewRequest { reviewer, author, .. } => {
            if let Some(reviewer) = reviewer {
                out.push(if reviewer == "@me" {
                    i18n::text("reactions-requested-of-me").into()
                } else {
                    filled("reactions-requested-of", "reviewer", reviewer)
                });
            }
            if let Some(author) = author {
                out.push(filled("reactions-pr-of", "author", author));
            }
        }
        AutomationTrigger::Session { folder, state, body } => {
            out = crate::trial::stopped_conditions(folder, state.as_deref(), body.as_deref());
        }
        _ => {}
    }
    out
}

/// Where its session starts (gasho-web's `folderText`).
pub fn folder_text(automation: &Automation) -> Cow<'_, str> {
    match (&automation.folder, &automation.trigger) {
        (None, _) => i18n::text("reactions-folder-undecided"),
        (Some(AutomationFolder::Path { path }), _) => path.into(),
        (_, Some(AutomationTrigger::Session { .. })) => i18n::text(crate::trial::STOPPED_FOLDER),
        _ => i18n::text("reactions-worktree-of-pr"),
    }
}

/// The event a run was for (gasho-web's `eventText`): 「レビュー #12 直す（approver・変更の要求）」, 「時刻 09:00」 (in
/// the time `offset` seconds east of UTC), 「レビューの依頼 #12 直す（alice への依頼・bob の PR）」; of a session that
/// stopped, as [`crate::trial::stopped_event`] says.
pub fn event_text(event: &AutomationEvent, offset: i64) -> String {
    let kind = match event.kind.as_str() {
        "review" => i18n::text("reactions-event-review"),
        "checks" => i18n::text("reactions-event-checks"),
        "comment" => i18n::text("reactions-event-comment"),
        "reviewRequest" => i18n::text("reactions-event-review-request"),
        "schedule" => {
            let time = local_time::clock_time(event.at, offset);
            return filled("reactions-event-schedule", "time", &time);
        }
        // A run by ▷: it has no event of its own.
        "manual" => return i18n::text("reactions-event-manual").into(),
        other => other.into(),
    };
    if event.kind == "session"
        && let Some(said) = crate::trial::stopped_event(event.state.as_deref(), event.title.as_deref())
    {
        return said;
    }
    let what = [
        event.number.map(|n| format!("#{n}")),
        event.title.clone().filter(|t| !t.is_empty()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let what = if what.is_empty() {
        kind.into()
    } else {
        i18n::text_with("reactions-event", [("kind", kind.into()), ("what", what.into())])
    };
    let detail: Vec<String> = if event.kind == "reviewRequest" {
        [
            (event.reviewer.as_ref()).map(|r| filled("reactions-requested-of", "reviewer", r)),
            (event.author.as_ref()).map(|a| filled("reactions-pr-of", "author", a)),
        ]
        .into_iter()
        .flatten()
        .collect()
    } else {
        [
            event.author.clone().filter(|a| !a.is_empty()),
            event.state.as_deref().map(|s| {
                if event.kind == "checks" {
                    conclusion(s).into()
                } else {
                    review_state(s).into()
                }
            }),
        ]
        .into_iter()
        .flatten()
        .collect()
    };
    if detail.is_empty() {
        what
    } else {
        i18n::text_with(
            "reactions-event-detail",
            [("event", what.into()), ("detail", i18n::dotted(detail).into())],
        )
    }
}

/// Why a run started nothing; none for one that started a session (gasho-web's `skipText`).
pub fn skip_text(run: &AutomationRun) -> Option<Cow<'static, str>> {
    Some(i18n::text(match run.skipped.as_deref()? {
        "noWorktree" => "reactions-skipped-no-worktree",
        "dailyLimit" => "reactions-skipped-daily-limit",
        _ => "reactions-not-started",
    }))
}

/// What the Reactions' record says came of a run (gasho-web's `resultText`): why it started nothing, that it works, the
/// first line of the session's last reply (without a heading's `#`), or that it replied nothing.
pub fn result_text(run: &AutomationRun) -> String {
    if let Some(skipped) = skip_text(run) {
        return skipped.into();
    }
    if run.working() {
        return i18n::text("reactions-running").into();
    }
    let first = (run.summary.as_deref().unwrap_or_default().trim().lines())
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim_start_matches('#').trim_start().to_owned());
    match first {
        Some(first) => first,
        None if run.finished_at.is_some() => i18n::text("reactions-no-reply").into(),
        None => "-".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(json: &str) -> AutomationTrigger {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_reactions_record_says_what_came_of_a_run_as_gasho_web_does() {
        let run = |extra: serde_json::Value| -> AutomationRun {
            let mut run = serde_json::json!({"id": "r", "automationId": "a", "name": "ci-fix", "at": 1.,
                "event": {"kind": "manual", "at": 1.}});
            run.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            serde_json::from_value(run).unwrap()
        };
        let cases = [
            (
                serde_json::json!({"skipped": "noWorktree"}),
                "worktree が無いので見送りました",
            ),
            (serde_json::json!({"sessionId": "s"}), "動いています"),
            (
                serde_json::json!({"sessionId": "s", "finishedAt": 2., "summary": "\n## CI を直しました\n\n詳しく"}),
                "CI を直しました",
            ),
            (
                serde_json::json!({"sessionId": "s", "finishedAt": 2.}),
                "返答の文はありません",
            ),
            (serde_json::json!({}), "-"),
        ];
        for (extra, said) in cases {
            assert_eq!(result_text(&run(extra)), said);
        }
    }

    #[test]
    fn each_trigger_says_its_event_as_gasho_web_does() {
        let cases = [
            (r#"{"type":"review","repo":"o/r"}"#, "o/r の PR にレビューが付いたとき"),
            (r#"{"type":"checks","repo":"o/r"}"#, "o/r の PR の CI が終わったとき"),
            (
                r#"{"type":"comment","repo":"o/r"}"#,
                "o/r の Issue か PR にコメントが付いたとき",
            ),
            (
                r#"{"type":"comment","repo":"o/r","on":"issue"}"#,
                "o/r の Issue にコメントが付いたとき",
            ),
            (
                r#"{"type":"reviewRequest","repo":"o/r"}"#,
                "o/r の PR にレビューの依頼が来たとき",
            ),
            (r#"{"type":"schedule","at":"09:00"}"#, "毎日 09:00"),
            (
                r#"{"type":"schedule","at":"09:00","days":["mon","fri"]}"#,
                "月・金曜の09:00",
            ),
        ];
        for (json, said) in cases {
            assert_eq!(trigger_text(&trigger(json)), said, "{json}");
        }
        assert_eq!(trigger(r#"{"type":"later","repo":"o/r"}"#), AutomationTrigger::Unknown);
    }

    /// The automations of a session that stopped (4rtofl/Gasho.Epic#1251), as gasho-daemon tells of them: both ways it
    /// stops, one with words to look for, and either way.
    const STOPPED: [&str; 3] = [
        r#"{"type":"session","in":"/w/epic","state":"question"}"#,
        r#"{"type":"session","in":"/w/epic","state":"ended","body":"❓"}"#,
        r#"{"type":"session","in":"/w/epic","body":"どちら"}"#,
    ];

    fn stopped_event(state: &str) -> AutomationEvent {
        serde_json::from_value(serde_json::json!({
            "kind": "session", "at": 0, "state": state, "title": "#241 直す", "sessionId": "s", "cwd": "/w/epic/1",
        }))
        .unwrap()
    }

    fn started_where_it_stopped(trigger: &str) -> Automation {
        automation(serde_json::json!({
            "id": "a", "name": "answer", "trigger": serde_json::from_str::<Value>(trigger).unwrap(),
            "folder": {"type": "worktree"}, "prompt": "{session}", "enabled": true, "createdAt": 0, "activeSince": 0,
        }))
    }

    #[cfg(feature = "canary")]
    #[test]
    fn a_session_that_stopped_is_said_with_how_where_and_which_in_gasho_canary() {
        let said = [
            ("セッションが質問で止まったとき", vec!["/w/epic の中のセッション"]),
            (
                "セッションがターンを終えたとき",
                vec!["/w/epic の中のセッション", "最後の返答に「❓」がある"],
            ),
            (
                "セッションが質問で止まったときか、ターンを終えたとき",
                vec!["/w/epic の中のセッション", "質問か最後の返答に「どちら」がある"],
            ),
        ];
        for (json, (event, conditions)) in STOPPED.into_iter().zip(said) {
            assert_eq!(trigger_text(&trigger(json)), event, "{json}");
            assert_eq!(condition_texts(&trigger(json)), conditions, "{json}");
            assert_eq!(
                folder_text(&started_where_it_stopped(json)),
                "止まったセッションのフォルダー"
            );
        }
        // The record: what happened, and the session it happened to.
        assert_eq!(event_text(&stopped_event("question"), 0), "セッションの質問 #241 直す");
        assert_eq!(event_text(&stopped_event("ended"), 0), "ターンの終了 #241 直す");
    }

    #[cfg(not(feature = "canary"))]
    #[test]
    fn a_session_that_stopped_is_an_event_gasho_cannot_read() {
        for json in STOPPED {
            assert_eq!(trigger_text(&trigger(json)), "この版の Gasho では読めないきっかけ");
            assert!(condition_texts(&trigger(json)).is_empty());
            assert_eq!(folder_text(&started_where_it_stopped(json)), "PR のブランチの worktree");
        }
        assert_eq!(event_text(&stopped_event("ended"), 0), "session #241 直す（ended）");
    }

    #[test]
    fn the_conditions_are_said_in_gasho_webs_order() {
        assert_eq!(
            condition_texts(&trigger(
                r#"{"type":"review","repo":"o/r","author":"alice","state":"changes_requested","body":"直して"}"#
            )),
            ["alice のレビュー", "判定が変更の要求", "本文に「直して」がある"]
        );
        assert_eq!(
            condition_texts(&trigger(r#"{"type":"checks","repo":"o/r","conclusion":"failure"}"#)),
            ["結果が失敗"]
        );
        assert_eq!(
            condition_texts(&trigger(
                r#"{"type":"reviewRequest","repo":"o/r","reviewer":"@me","author":"bob"}"#
            )),
            ["自分への依頼", "bob の PR"]
        );
        assert!(condition_texts(&trigger(r#"{"type":"schedule","at":"09:00"}"#)).is_empty());
    }

    #[test]
    fn a_run_says_its_event_and_why_it_started_nothing() {
        let event: AutomationEvent = serde_json::from_str(
            r#"{"kind":"review","at":0,"number":12,"title":"直す","author":"approver","state":"changes_requested"}"#,
        )
        .unwrap();
        assert_eq!(event_text(&event, 0), "レビュー #12 直す（approver・変更の要求）");
        let request: AutomationEvent = serde_json::from_str(
            r#"{"kind":"reviewRequest","at":0,"number":12,"title":"直す","reviewer":"alice","author":"bob"}"#,
        )
        .unwrap();
        assert_eq!(
            event_text(&request, 0),
            "レビューの依頼 #12 直す（alice への依頼・bob の PR）"
        );
        let checks: AutomationEvent =
            serde_json::from_str(r#"{"kind":"checks","at":0,"number":3,"state":"success"}"#).unwrap();
        assert_eq!(event_text(&checks, 0), "CI の終了 #3（成功）");
        // 09:00 in Japan.
        let schedule: AutomationEvent = serde_json::from_str(r#"{"kind":"schedule","at":0}"#).unwrap();
        assert_eq!(event_text(&schedule, 9 * 3600), "時刻 09:00");

        let run: AutomationRun = serde_json::from_str(
            r#"{"id":"r","automationId":"a","name":"n","at":0,"event":{"kind":"schedule","at":0},"skipped":"dailyLimit"}"#,
        )
        .unwrap();
        assert_eq!(
            skip_text(&run).as_deref(),
            Some("1 日に起動できる数を超えたので見送りました")
        );
    }

    #[test]
    fn an_automation_this_app_cannot_read_leaves_the_others() {
        #[derive(Deserialize)]
        struct Told {
            #[serde(default, deserialize_with = "readable")]
            automations: Option<Vec<Automation>>,
        }
        let told: Told = serde_json::from_str(
            r#"{"automations":[
                {"id":"a","name":"見る","trigger":{"type":"checks","repo":"o/r"},"folder":{"type":"worktree"},
                 "prompt":"/x","enabled":true,"createdAt":0,"activeSince":0,"chrome":true},
                {"id":"b"}
            ]}"#,
        )
        .unwrap();
        let automations = told.automations.unwrap();
        assert_eq!(automations.len(), 1);
        assert!(automations[0].chrome);
        assert_eq!(folder_text(&automations[0]), "PR のブランチの worktree");
        let absent: Told = serde_json::from_str("{}").unwrap();
        assert!(absent.automations.is_none());
    }

    fn automation(json: serde_json::Value) -> Automation {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn a_draft_has_no_trigger_and_runs_by_hand_only_once_defined_in_a_folder_of_its_own() {
        let draft = automation(serde_json::json!({
            "id": "a", "name": "epic review", "emoji": "👀", "draft": true, "enabled": false,
            "createdAt": 0, "activeSince": 0, "chatSessionId": "s",
        }));
        assert!(draft.defined().is_none());
        assert!(!draft.runs_by_hand());
        assert_eq!(draft.chat_session_id.as_deref(), Some("s"));
        assert_eq!(glyph(&draft), ("👀".into(), true));
        let defined = |folder: serde_json::Value, enabled: bool| {
            automation(serde_json::json!({
                "id": "a", "name": "ci-fix", "trigger": {"type": "checks", "repo": "o/r"}, "folder": folder,
                "prompt": "/x", "enabled": enabled, "createdAt": 0, "activeSince": 0, "emoji": "",
            }))
        };
        let paused = defined(serde_json::json!({"type": "path", "path": "/r"}), false);
        assert!(paused.defined().is_some());
        // Paused, ▷ runs it all the same.
        assert!(paused.runs_by_hand());
        // An empty emoji is none: the initials show.
        assert_eq!(glyph(&paused), ("C".into(), false));
        assert!(!defined(serde_json::json!({"type": "worktree"}), true).runs_by_hand());
    }

    #[test]
    fn the_initials_are_of_the_first_two_words_as_easyuis_avatar_stack_takes_them() {
        assert_eq!(initials("ci-fix"), "C");
        assert_eq!(initials("auto review triage"), "AR");
        assert_eq!(initials("  朝の まとめ "), "朝ま");
        assert_eq!(initials(""), "?");
    }

    #[test]
    fn the_reactions_go_in_the_order_they_ran_and_those_that_never_ran_last() {
        let order = by_run(vec![
            (None, "a"),
            (Some(10.), "b"),
            (Some(30.), "c"),
            (Some(0.), "d"),
            (Some(10.), "e"),
        ]);
        assert_eq!(order, ["c", "b", "e", "a", "d"]);
    }

    #[test]
    fn a_run_by_hand_says_so_and_a_run_works_until_it_finishes() {
        // 2026-12-05 05:04 UTC, 14:04 in Japan.
        assert_eq!(month_day_time(1_796_447_040_000., 9 * 3600), "12/05 14:04");
        let event: AutomationEvent = serde_json::from_str(r#"{"kind":"manual","at":0}"#).unwrap();
        assert_eq!(event_text(&event, 0), "今すぐ動かした");
        let run = |json: &str| -> AutomationRun { serde_json::from_str(json).unwrap() };
        let working =
            run(r#"{"id":"r","automationId":"a","name":"n","at":0,"event":{"kind":"manual","at":0},"sessionId":"s"}"#);
        assert_eq!(working.automation_id, "a");
        assert!(working.working());
        let done = run(
            r#"{"id":"r","automationId":"a","name":"n","at":0,"event":{"kind":"manual","at":0},"sessionId":"s","finishedAt":5,"summary":"直しました"}"#,
        );
        assert!(!done.working());
        assert_eq!(done.summary.as_deref(), Some("直しました"));
        let skipped = run(
            r#"{"id":"r","automationId":"a","name":"n","at":0,"event":{"kind":"schedule","at":0},"skipped":"noWorktree"}"#,
        );
        assert!(!skipped.working());
    }
}
