// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The drafts of the fields of the plugins' views (crates/core/src/plugin_drafts.rs): 4rtofl/Gasho.GPUI#851 (8).

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui_test_support as common;

use gasho_gpui_core::config::{self, Config};
use gasho_gpui_core::plugin_drafts::{Drafts, MOST, OnDevice, Owner, OwnerOf, TOLD, Widths, column_width, left_of};
use serde_json::json;

fn of(of: OwnerOf) -> Owner {
    Owner {
        plugin: "gitview".into(),
        view: "item".into(),
        of,
    }
}

fn session(machine: &str, id: &str) -> Owner {
    of(OwnerOf::Session {
        machine: machine.into(),
        session_id: id.into(),
    })
}

fn worktree(path: &str) -> Owner {
    of(OwnerOf::Worktree {
        machine: "m1".into(),
        path: path.into(),
    })
}

#[test]
fn a_draft_belongs_to_the_plugin_the_view_what_it_is_of_and_the_key() {
    let mut drafts = Drafts::default();
    let owners = [
        session("m1", "s1"),
        session("m1", "s2"),
        session("m2", "s1"),
        worktree("/repo"),
        worktree("/repo-2"),
        of(OwnerOf::Plugin),
        Owner {
            plugin: "other".into(),
            ..of(OwnerOf::Plugin)
        },
        Owner {
            view: "list".into(),
            ..of(OwnerOf::Plugin)
        },
    ];
    for (i, owner) in owners.iter().enumerate() {
        for key in ["comment", "title"] {
            assert!(drafts.write(owner, key, &format!("{key} {i}"), i as f64));
        }
    }
    for (i, owner) in owners.iter().enumerate() {
        assert_eq!(drafts.text(owner, "comment"), Some(format!("comment {i}").as_str()));
        assert_eq!(drafts.keys(owner), ["title", "comment"]);
    }
    assert!(!drafts.write(&owners[0], "comment", "comment 0", 20.));
    assert!(drafts.write(&owners[0], "comment", "", 21.));
    assert!(!drafts.write(&owners[0], "comment", "", 22.));
    assert_eq!(drafts.text(&owners[0], "comment"), None);
    assert_eq!(drafts.keys(&owners[0]), ["title"]);
    assert_eq!(drafts.text(&owners[1], "comment"), Some("comment 1"));
}

#[test]
fn what_was_written_after_a_draft_was_sent_stays() {
    assert_eq!(left_of("直しました", "直しました"), None);
    assert_eq!(left_of("直しました。続き", "直しました。"), Some("続き"));
    assert_eq!(left_of("ほかの文", "直しました"), Some("ほかの文"));
    assert_eq!(left_of("ほかの文", ""), Some("ほかの文"));

    let mut drafts = Drafts::default();
    let owner = session("m1", "s1");
    drafts.write(&owner, "comment", "一つめ。二つめ", 1.);
    assert!(drafts.sent(&owner, "comment", "一つめ。", 2.));
    assert_eq!(drafts.text(&owner, "comment"), Some("二つめ"));
    assert!(!drafts.sent(&owner, "comment", "一つめ。", 3.));
    assert!(drafts.sent(&owner, "comment", "二つめ", 4.));
    assert!(drafts.is_empty());
    assert!(!drafts.sent(&owner, "comment", "二つめ", 5.));
}

#[test]
fn the_oldest_drafts_go_first_and_a_view_is_told_of_the_newest() {
    let mut drafts = Drafts::default();
    let owner = session("m1", "s1");
    for n in 0..MOST {
        drafts.write(&owner, &format!("k{n}"), "a", n as f64);
    }
    // Written once more, it is the newest.
    drafts.write(&owner, "k0", "b", MOST as f64);
    drafts.write(&owner, "one more", "a", MOST as f64 + 1.);
    assert_eq!(drafts.text(&owner, "k0"), Some("b"));
    assert_eq!(drafts.text(&owner, "k1"), None);
    assert_eq!(drafts.text(&owner, "k2"), Some("a"));
    let told = drafts.keys(&owner);
    assert_eq!(told.len(), TOLD);
    assert_eq!(told[..3], ["one more", "k0", "k499"]);
}

#[test]
fn the_drafts_of_a_session_go_on_with_it() {
    let mut drafts = Drafts::default();
    let (before, now) = (session("m1", "s1"), session("m1", "s2"));
    drafts.write(&before, "title", "前の題", 1.);
    drafts.write(&before, "comment", "前の文", 2.);
    drafts.write(&now, "comment", "今の文", 3.);
    drafts.write(&session("m2", "s1"), "title", "ほかの機械", 4.);
    assert!(drafts.session_changed("m1", "s1", "s2"));
    assert_eq!(drafts.text(&now, "title"), Some("前の題"));
    assert_eq!(drafts.text(&now, "comment"), Some("今の文"));
    assert_eq!(drafts.keys(&now), ["comment", "title"]);
    assert_eq!(drafts.text(&session("m2", "s1"), "title"), Some("ほかの機械"));
    // What a view of the session before sent is answered only now.
    assert!(drafts.sent(&before, "title", "前の題", 5.));
    assert_eq!(drafts.text(&now, "title"), None);
    // And once more, and back.
    assert!(drafts.session_changed("m1", "s2", "s3"));
    assert_eq!(drafts.text(&before, "comment"), Some("今の文"));
    assert!(drafts.session_changed("m1", "s3", "s1"));
    assert_eq!(drafts.text(&now, "comment"), Some("今の文"));
    assert!(!drafts.session_changed("m1", "s1", "s1"));
}

#[test]
fn the_drafts_are_kept_with_the_settings() {
    let path = common::temp_dir("plugin-drafts").join("gpui.json");
    let read = |json: serde_json::Value| -> Config { serde_json::from_value(json).unwrap() };
    let mut config = read(json!({"server": "http://127.0.0.1:7742"}));
    config::save(&path, &config).unwrap();
    let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(kept, json!({"server": "http://127.0.0.1:7742"}));

    let mut on_device = OnDevice::default();
    for (n, owner) in [session("m1", "s1"), worktree("/repo"), of(OwnerOf::Plugin)]
        .iter()
        .enumerate()
    {
        on_device
            .drafts
            .write(owner, "comment", &format!("書きかけ {n}"), n as f64);
    }
    on_device.widths.set(&board("board"), "todo", Some(300));
    config.plugin_views = on_device.clone();
    config::save(&path, &config).unwrap();
    let kept = config::load(&path).unwrap().unwrap();
    assert_eq!(kept.plugin_views, on_device);
    assert_eq!(
        kept.plugin_views.drafts.text(&worktree("/repo"), "comment"),
        Some("書きかけ 1")
    );
}

fn board(key: &str) -> [&str; 3] {
    ["gitview", "issues", key]
}

/// 4rtofl/Gasho.GPUI#851 (9): the widths the person gave the columns of a board, by the plugin, the view, the board and
/// the column.
#[test]
fn the_width_of_a_column_belongs_to_its_board() {
    let mut widths = Widths::default();
    assert!(widths.set(&board("board"), "todo", Some(300)));
    assert!(widths.set(&board("board"), "done", Some(200)));
    assert!(widths.set(&board("other"), "todo", Some(400)));
    assert!(widths.set(&["gitview", "pulls", "board"], "todo", Some(500)));
    assert!(!widths.set(&board("board"), "todo", Some(300)));
    let of = |widths: &Widths, key: &str, column: &str| widths.of(&board(key)).and_then(|of| of.get(column).copied());
    assert_eq!(of(&widths, "board", "todo"), Some(300));
    assert_eq!(of(&widths, "other", "todo"), Some(400));
    assert_eq!(of(&widths, "none", "todo"), None);
    // Set back, it is as the plugin has it; a board with none left is not kept.
    assert!(widths.set(&board("other"), "todo", None));
    assert!(!widths.set(&board("other"), "todo", None));
    assert_eq!(widths.of(&board("other")), None);
    for n in 0..MOST {
        widths.set(&board(&format!("b{n}")), "todo", Some(300));
    }
    assert_eq!(of(&widths, "board", "todo"), None, "the oldest goes");
    assert_eq!(of(&widths, "b0", "todo"), Some(300));
}

#[test]
fn a_column_is_neither_too_narrow_nor_too_wide() {
    assert_eq!([100., 180.4, 300., 5_000.].map(column_width), [180, 180, 300, 720]);
}
