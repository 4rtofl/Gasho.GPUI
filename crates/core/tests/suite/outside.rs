// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::outside::{MAX_DISMISSED, OutsideDismissed, end_notice, outside_sessions};
use gasho_gpui_core::state::{MachineInfo, SessionInfo, SessionProfile, SessionWorktree};

fn make_session(
    session_id: &str,
    managed: bool,
    pid: Option<u32>,
    cwd: &str,
    worktree_path: Option<&str>,
    started_at: Option<f64>,
) -> SessionInfo {
    SessionInfo {
        session_id: session_id.to_string(),
        managed,
        pid,
        cwd: cwd.to_string(),
        worktree: worktree_path.map(|p| SessionWorktree {
            path: p.to_string(),
            repo: String::new(),
            branch: None,
        }),
        started_at,
        ..Default::default()
    }
}

#[test]
fn outside_sessions_filters_and_sorts() {
    let machine = MachineInfo {
        id: "m1".into(),
        sessions: vec![
            make_session("managed", true, Some(10), "/work", None, Some(1.0)),
            make_session("no-pid", false, None, "/work", None, Some(1.0)),
            make_session("zero-pid", false, Some(0), "/work", None, Some(1.0)),
            make_session("other-wt", false, Some(20), "/other", None, Some(1.0)),
            make_session("late", false, Some(30), "/work", None, Some(5.0)),
            make_session("tie-b", false, Some(31), "/work", None, Some(2.0)),
            make_session("tie-a", false, Some(32), "/work", None, Some(2.0)),
            make_session("no-start", false, Some(33), "/other-cwd", Some("/work"), None),
        ],
        ..Default::default()
    };

    let result = outside_sessions(&machine, "/work");
    let ids: Vec<&str> = result.iter().map(|s| s.session_id.as_str()).collect();
    assert_eq!(ids, vec!["no-start", "tie-a", "tie-b", "late"]);

    // Session with explicit worktree.path does not match its cwd.
    assert!(outside_sessions(&machine, "/other-cwd").is_empty());
}

#[test]
fn outside_dismissed_visibility_and_lru_cap() {
    let mut d = OutsideDismissed::default();
    assert!(d.is_empty());
    assert!(!d.is_visible("wt1", &[]));

    let ids = vec!["a".to_string(), "b".to_string()];
    assert!(d.is_visible("wt1", &ids));

    d.dismiss("wt1", ids.clone());
    assert!(!d.is_visible("wt1", &ids));
    // Subset stays hidden.
    assert!(!d.is_visible("wt1", &["a".to_string()]));
    // Newly opened outside session makes the banner reappear.
    assert!(d.is_visible("wt1", &["a".to_string(), "c".to_string()]));

    // Cap at MAX_DISMISSED (100), evicting the oldest dismissed worktree.
    d.clear();
    for i in 0..=MAX_DISMISSED {
        d.dismiss(&format!("wt{i}"), vec![format!("id{i}")]);
    }
    assert_eq!(d.len(), MAX_DISMISSED);
    // wt0 was evicted so its banner becomes visible again, while wt1..=wt100 stay hidden.
    assert!(d.is_visible("wt0", &["id0".to_string()]));
    assert!(!d.is_visible("wt1", &["id1".to_string()]));
    assert!(!d.is_visible(&format!("wt{MAX_DISMISSED}"), &[format!("id{MAX_DISMISSED}")]));

    d.clear();
    assert!(d.is_empty());
    assert!(d.is_visible("wt1", &["id1".to_string()]));
}

#[test]
fn end_notice_formats_with_and_without_warning() {
    assert_eq!(
        end_notice(2, None),
        "2 件の会話の Claude Code を終了しました。タブの左の過去の会話から、Gasho で開き直せます。"
    );
    assert_eq!(
        end_notice(1, Some("   ")),
        "1 件の会話の Claude Code を終了しました。タブの左の過去の会話から、Gasho で開き直せます。"
    );
    assert_eq!(
        end_notice(1, Some("1 件は応答がありませんでした。")),
        "1 件の会話の Claude Code を終了しました。タブの左の過去の会話から、Gasho で開き直せます。 1 件は応答がありませんでした。"
    );
}

#[test]
fn outside_sessions_leaves_out_a_session_with_a_profile() {
    let chat = SessionInfo {
        profile: Some(SessionProfile::Chat),
        ..make_session("chat", false, Some(10), "/work", None, Some(1.0))
    };
    let machine = MachineInfo {
        id: "m1".into(),
        sessions: vec![chat, make_session("plain", false, Some(11), "/work", None, Some(2.0))],
        ..Default::default()
    };
    let ids: Vec<_> = outside_sessions(&machine, "/work")
        .iter()
        .map(|s| s.session_id.as_str())
        .collect();
    assert_eq!(ids, ["plain"]);
}

// Kept in the app's file as gasho-web keeps `gasho.outsideSessions.dismissed` in localStorage: the worktree closed
// last first, each with the conversations open then.
#[test]
fn outside_dismissed_is_kept_as_gasho_web_keeps_it() {
    let mut d = OutsideDismissed::default();
    d.dismiss("wt1", vec!["a".into()]);
    d.dismiss("wt2", vec!["b".into(), "c".into()]);
    let kept = serde_json::to_value(&d).unwrap();
    assert_eq!(
        kept,
        serde_json::json!([
            {"worktree": "wt2", "sessions": ["b", "c"]},
            {"worktree": "wt1", "sessions": ["a"]}
        ])
    );
    let read: OutsideDismissed = serde_json::from_value(kept).unwrap();
    assert_eq!(read, d);
    assert!(!read.is_visible("wt2", &["b".into()]));
}
