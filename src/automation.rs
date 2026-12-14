//! The automations of a working server (Beta feature `github-automations`, 4rtofl/Gasho.Epic#251; docs/automations.md
//! of 4rtofl/Gasho.Hub): what gasho-daemon tells of them ([`crate::state::MachineInfo::automations`]), what each run
//! started or let pass (`automation.runs`), and what the 「自動処理」 screen says of them, as gasho-web's
//! `lib/automations.ts`.

use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::local_time;

/// What starts an automation's session: an event on GitHub, or a time. `repo`: the repository on GitHub
/// ("owner/name"). `author`: by this login only. `body`: whose text has this in it, as written.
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
    /// A review requested of a person on a pull request (Beta feature `review-request-automations`). `reviewer`: of
    /// this login only, or "@me".
    #[serde(rename_all = "camelCase")]
    ReviewRequest {
        repo: String,
        reviewer: Option<String>,
        author: Option<String>,
    },
    /// One of a later gasho-daemon, which this app does not know.
    #[serde(other)]
    Unknown,
}

/// Where an automation starts its session: the worktree that has the pull request's branch checked out, or `path`.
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
    pub trigger: AutomationTrigger,
    pub folder: AutomationFolder,
    /// The text sent, with `{number}` and the others filled in with the event's.
    pub prompt: String,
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
}

/// The event that ran an automation.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AutomationEvent {
    /// "review", "checks", "comment", "schedule" or "reviewRequest".
    pub kind: String,
    /// When it happened (ms since the epoch).
    pub at: f64,
    pub repo: Option<String>,
    pub number: Option<u64>,
    pub title: Option<String>,
    /// The review's, comment's or pull request's page on GitHub.
    pub url: Option<String>,
    /// Who reviewed or commented; for a reviewRequest, who opened the pull request.
    pub author: Option<String>,
    /// For a reviewRequest: of whom the review was requested.
    pub reviewer: Option<String>,
    /// A review's verdict, or how the checks ended.
    pub state: Option<String>,
}

/// What an event of an automation started, or why it started nothing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRun {
    pub id: String,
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

fn review_state(state: &str) -> &str {
    match state {
        "approved" => "承認",
        "changes_requested" => "変更の要求",
        "commented" => "コメント",
        other => other,
    }
}

fn conclusion(state: &str) -> &str {
    match state {
        "success" => "成功",
        "failure" => "失敗",
        other => other,
    }
}

fn day(day: &str) -> &str {
    match day {
        "sun" => "日",
        "mon" => "月",
        "tue" => "火",
        "wed" => "水",
        "thu" => "木",
        "fri" => "金",
        "sat" => "土",
        other => other,
    }
}

/// The event that starts it: 「4rtofl/Gasho.Epic の PR にレビューが付いたとき」 (gasho-web's `triggerText`).
pub fn trigger_text(trigger: &AutomationTrigger) -> String {
    match trigger {
        AutomationTrigger::Review { repo, .. } => format!("{repo} の PR にレビューが付いたとき"),
        AutomationTrigger::Checks { repo, .. } => format!("{repo} の PR の CI が終わったとき"),
        AutomationTrigger::Comment { repo, on, .. } => {
            let on = match on.as_deref() {
                Some("issue") => "Issue",
                Some("pr") => "PR",
                _ => "Issue か PR",
            };
            format!("{repo} の {on} にコメントが付いたとき")
        }
        AutomationTrigger::ReviewRequest { repo, .. } => format!("{repo} の PR にレビューの依頼が来たとき"),
        AutomationTrigger::Schedule { at, days } => match days.as_deref() {
            Some(days) if !days.is_empty() => {
                format!("{}曜の{at}", days.iter().map(|d| day(d)).collect::<Vec<_>>().join("・"))
            }
            _ => format!("毎日 {at}"),
        },
        AutomationTrigger::Unknown => "この版の Gasho では読めないきっかけ".into(),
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
                out.push(format!("{author} のレビュー"));
            }
            if let Some(state) = state {
                out.push(format!("判定が{}", review_state(state)));
            }
            if let Some(body) = body {
                out.push(format!("本文に「{body}」がある"));
            }
        }
        AutomationTrigger::Checks {
            conclusion: Some(c), ..
        } => out.push(format!("結果が{}", conclusion(c))),
        AutomationTrigger::Comment { author, body, .. } => {
            if let Some(author) = author {
                out.push(format!("{author} のコメント"));
            }
            if let Some(body) = body {
                out.push(format!("本文に「{body}」がある"));
            }
        }
        AutomationTrigger::ReviewRequest { reviewer, author, .. } => {
            if let Some(reviewer) = reviewer {
                out.push(if reviewer == "@me" {
                    "自分への依頼".into()
                } else {
                    format!("{reviewer} への依頼")
                });
            }
            if let Some(author) = author {
                out.push(format!("{author} の PR"));
            }
        }
        _ => {}
    }
    out
}

/// Where its session starts (gasho-web's `folderText`).
pub fn folder_text(folder: &AutomationFolder) -> &str {
    match folder {
        AutomationFolder::Path { path } => path,
        _ => "PR のブランチの worktree",
    }
}

fn kind(kind: &str) -> &str {
    match kind {
        "review" => "レビュー",
        "checks" => "CI の終了",
        "comment" => "コメント",
        "schedule" => "時刻",
        "reviewRequest" => "レビューの依頼",
        other => other,
    }
}

/// The event a run was for (gasho-web's `eventText`): 「レビュー #12 直す（approver・変更の要求）」, 「時刻 09:00」 (in
/// the time `offset` seconds east of UTC), 「レビューの依頼 #12 直す（alice への依頼・bob の PR）」.
pub fn event_text(event: &AutomationEvent, offset: i64) -> String {
    if event.kind == "schedule" {
        return format!("{} {}", kind("schedule"), local_time::clock_time(event.at, offset));
    }
    let what = [
        Some(kind(&event.kind).to_owned()),
        event.number.map(|n| format!("#{n}")),
        event.title.clone().filter(|t| !t.is_empty()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let detail: Vec<String> = if event.kind == "reviewRequest" {
        [
            event.reviewer.as_ref().map(|r| format!("{r} への依頼")),
            event.author.as_ref().map(|a| format!("{a} の PR")),
        ]
        .into_iter()
        .flatten()
        .collect()
    } else {
        [
            event.author.clone().filter(|a| !a.is_empty()),
            event.state.as_deref().map(|s| {
                if event.kind == "checks" {
                    conclusion(s).to_owned()
                } else {
                    review_state(s).to_owned()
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
        format!("{what}（{}）", detail.join("・"))
    }
}

/// Why a run started nothing; none for one that started a session (gasho-web's `skipText`).
pub fn skip_text(run: &AutomationRun) -> Option<&'static str> {
    Some(match run.skipped.as_deref()? {
        "noWorktree" => "worktree が無いので見送りました",
        "dailyLimit" => "1 日に起動できる数を超えたので見送りました",
        _ => "起動できませんでした",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trigger(json: &str) -> AutomationTrigger {
        serde_json::from_str(json).unwrap()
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
        assert_eq!(skip_text(&run), Some("1 日に起動できる数を超えたので見送りました"));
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
        assert_eq!(folder_text(&automations[0].folder), "PR のブランチの worktree");
        let absent: Told = serde_json::from_str("{}").unwrap();
        assert!(absent.automations.is_none());
    }
}
