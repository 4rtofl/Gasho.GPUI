// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a dialog cuts where it does not fit is told in full under the pointer, as gasho-web's `title`s, and what was
//! said of a name goes once another is typed.

use std::time::Duration;

use gasho_gpui::worktree;
use gpui::{App, Context, Entity, SharedString, TestAppContext, VisualTestContext, Window, px, size};
use serde_json::json;

use super::super::input::InputEvent;
use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::tooltip::said_over;
use super::super::{NAMES_REPLACE, NAMES_SEARCH, Root, Screen, WORKTREE_NAME};
use super::Dialog;

const WORKTREE: &str = "/home/me/Projects/repo-worktrees/feat";
const REPO: &str = "/home/me/Projects/repo";
const SESSION: &str = "ダイアログの行には入りきらない会話の名前";

/// A window on m1, whose repository is registered with a worktree of its branch feat, where s1 runs.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canRemoveWorktree": true,
            "repos": [{"path": REPO, "worktrees": [
                {"path": REPO, "branch": "main"}, {"path": WORKTREE, "branch": "feat"}
            ]}],
            "sessions": [{
                "sessionId": "s1", "managed": true, "status": "idle", "cwd": WORKTREE, "name": SESSION,
                "worktree": {"path": WORKTREE, "repo": REPO, "branch": "feat"}
            }]
        }]))
        .unwrap();
        root
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    (root, cx)
}

/// Opens a dialog as `ask` does, in place of the one open, and draws it once it has come in.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext, ask: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>)) {
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.close_modal(cx);
            ask(root, window, cx);
        })
    });
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

#[track_caller]
fn says(cx: &mut VisualTestContext, selector: &'static str, title: &str) {
    let said = said_over(cx, selector).map(|(text, _)| text);
    assert_eq!(said.as_deref(), Some(title), "over {selector}");
}

#[test]
fn the_names_and_places_the_dialogs_cut_are_told_in_full_under_the_pointer() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let [feat, main] = [WORKTREE, REPO].map(|path| worktree::key("m1", path));

    open(&root, cx, |root, window, cx| root.ask_fork("m1", "s1", window, cx));
    says(cx, "session-fork-place", WORKTREE);

    open(&root, cx, |root, window, cx| root.open_worktree_name(&feat, window, cx));
    says(cx, "worktree-name-place", WORKTREE);

    open(&root, cx, |root, _, cx| root.open_worktree_remove(&feat, cx));
    says(cx, "worktree-remove-name-s1", SESSION);

    let renamed = |root: &mut Root, to: &str, cx: &mut Context<Root>| {
        assert!(root.open_worktree_names(vec![feat.clone()], cx));
        root.set_value(NAMES_SEARCH, "feat", cx);
        root.set_value(NAMES_REPLACE, to, cx);
    };
    open(&root, cx, |root, _, cx| renamed(root, "feature", cx));
    says(cx, "worktree-names-before-0", "feat");
    says(cx, "worktree-names-after-0", "feature");
    // One refused for its length too.
    let long = "長".repeat(worktree::MAX_NAME + 1);
    open(&root, cx, |root, _, cx| renamed(root, &long, cx));
    says(cx, "worktree-names-after-0", &long);

    // Those that go, and those that cannot: where each is.
    open(&root, cx, |root, _, cx| {
        root.open_bulk_remove(&[feat.clone(), main.clone()], cx)
    });
    says(cx, "worktrees-remove-name-0", WORKTREE);
    says(cx, "worktrees-remove-name-1", REPO);
}

/// What the name's dialog says of the name sent last.
fn refusal<T>(root: &Root, cx: &mut App, of: impl FnOnce(&mut Option<SharedString>) -> T) -> T {
    match &mut root.overlay.as_mut(cx).dialog {
        Some(Dialog::WorktreeName(d)) => of(&mut d.error),
        _ => panic!("the name's dialog is open"),
    }
}

// gasho-web's `onChange` of the name's field.
#[test]
fn why_a_name_was_refused_goes_once_another_is_typed() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let feat = worktree::key("m1", WORKTREE);
    open(&root, cx, |root, window, cx| root.open_worktree_name(&feat, window, cx));
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            refusal(root, cx, |error| {
                *error = Some("同じ名前の worktree があります。".into())
            });
            root.input_event(WORKTREE_NAME, &InputEvent::Edited, window, cx);
            assert_eq!(refusal(root, cx, |error| error.clone()), None);
        })
    });
}
