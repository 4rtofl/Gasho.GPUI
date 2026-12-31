// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialogs that do not ask to confirm, and the launch form as a dialog, as they are used in the window
//! (4rtofl/Gasho.GPUI#1131): where Tab goes, what Esc and a press beside them do, and where the focus goes. Nothing
//! here tells what draws them.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{Entity, EntityInputHandler as _, FocusHandle, Modifiers, TestAppContext, VisualTestContext, point, size};
use serde_json::{Value, json};

use super::super::devices::DeviceDialog;
use super::super::devices::register::{RegisterDialog, RegisterTab};
use super::super::input::InputEvent;
use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, hub_event, root_for_test};
use super::super::{INPUT, LAUNCH_FIELDS, LAUNCH_NAME, LaunchPlacement, REACTION_NAME, SESSION_NAME};
use super::*;
use gasho_gpui::launch::{Launch, LaunchFlow};

type Opens = fn(&mut Root, &mut Window, &mut Context<Root>);

struct Kind {
    id: &'static str,
    /// What Tab goes through, from what has the focus as it opens.
    goes: fn() -> Vec<Stop>,
    /// The same while it waits for its answer.
    waits: fn() -> Vec<Stop>,
    open: Opens,
}

const KINDS: &[Kind] = &[
    Kind {
        id: "repos",
        goes: || {
            use Control::*;
            vec![
                Stop::RepoField("m1".into()),
                Stop::Control(Tip),
                Stop::Control(Close),
                Stop::Control(Unregister("m1".into(), "/repo".into())),
                Stop::Search("m1".into()),
            ]
        },
        waits: || {
            use Control::*;
            vec![Stop::Control(Tip), Stop::Search("m1".into())]
        },
        open: |root, window, cx| root.open_repos(window, cx),
    },
    Kind {
        id: "account-add",
        goes: || {
            use Control::*;
            vec![
                Stop::AccountAdd(AddField::Name),
                Stop::AccountAdd(AddField::Url),
                Stop::AccountAdd(AddField::Model),
                Stop::AccountAdd(AddField::Tokens),
                Stop::AccountAdd(AddField::Key),
                Stop::Control(AccountKeyShown),
                Stop::Control(Cancel),
                Stop::Control(Close),
            ]
        },
        waits: || {
            use Control::*;
            vec![
                Stop::AccountAdd(AddField::Name),
                Stop::AccountAdd(AddField::Url),
                Stop::AccountAdd(AddField::Model),
                Stop::AccountAdd(AddField::Tokens),
                Stop::AccountAdd(AddField::Key),
                Stop::Control(AccountKeyShown),
            ]
        },
        open: |root, window, cx| root.open_account_add("m1", Provider::Api, window, cx),
    },
    Kind {
        id: "worktree-name",
        goes: || {
            use Control::*;
            vec![Stop::Field(WORKTREE_NAME), Stop::Control(Cancel)]
        },
        waits: || vec![Stop::Field(WORKTREE_NAME)],
        open: |root, window, cx| root.open_worktree_name(&wt(), window, cx),
    },
    Kind {
        id: "worktree-names",
        goes: || {
            use Control::*;
            vec![
                Stop::Field(NAMES_SEARCH),
                Stop::Field(NAMES_REPLACE),
                Stop::Control(Cancel),
            ]
        },
        waits: || vec![Stop::Field(NAMES_SEARCH), Stop::Field(NAMES_REPLACE)],
        open: |root, _, cx| {
            root.open_worktree_names(vec![wt()], cx);
        },
    },
    Kind {
        id: "device-rename",
        goes: || {
            use Control::*;
            vec![Stop::DeviceName, Stop::Control(Cancel)]
        },
        waits: Vec::new,
        open: |root, _, cx| {
            let device = serde_json::from_value(json!({"id": "d9", "name": "電話", "kind": "browser", "createdAt": 0}))
                .expect("a device");
            let name = root.devices.read(cx).name.clone();
            name.update(cx, |input, cx| input.set_text("電話", cx));
            root.open_dialog(Dialog::DeviceRename(DeviceDialog::new(&device), name), cx);
        },
    },
    Kind {
        id: "device-register",
        goes: || {
            use Control::*;
            vec![Stop::Control(Close), Stop::Control(Issue)]
        },
        waits: Vec::new,
        open: |root, _, cx| {
            let dialog = RegisterDialog {
                tab: RegisterTab::Machine,
                code: None,
                error: Some("だめ".into()),
                copied_at: None,
            };
            root.open_dialog(Dialog::DeviceRegister(dialog), cx);
        },
    },
    Kind {
        id: "session-fork",
        goes: || {
            use Control::*;
            vec![
                Stop::Field(FORK_NAME),
                Stop::Control(LaunchAccount),
                Stop::Control(Cancel),
                Stop::Control(Confirm),
            ]
        },
        waits: Vec::new,
        open: |root, window, cx| root.ask_fork("m1", "s1", window, cx),
    },
    Kind {
        id: "session-rename",
        goes: || {
            use Control::*;
            vec![Stop::Field(SESSION_NAME), Stop::Control(Cancel), Stop::Control(Tip)]
        },
        waits: || {
            use Control::*;
            vec![Stop::Control(Tip)]
        },
        open: |root, window, cx| root.ask_rename("m1", "s1", window, cx),
    },
    Kind {
        id: "screen-grant",
        // Gasho shows no Senju to pick, only the levels, and has none to grant.
        goes: || {
            use Control::*;
            let controls = if cfg!(feature = "canary") {
                vec![Choices(0), Choices(1), Cancel, Confirm]
            } else {
                vec![Choices(1), Cancel]
            };
            controls.into_iter().map(Stop::Control).collect()
        },
        waits: || {
            vec![Stop::Control(Control::Choices(usize::from(cfg!(not(
                feature = "canary"
            )))))]
        },
        open: |root, window, cx| root.open_screen_grant("m1", "s1", window, cx),
    },
    Kind {
        id: "reaction",
        goes: || {
            use Control::*;
            vec![
                Stop::Field(REACTION_NAME),
                Stop::Control(Choices(0)),
                Stop::Control(Cancel),
                Stop::Control(Close),
            ]
        },
        waits: || vec![Stop::Field(REACTION_NAME)],
        open: |root, window, cx| root.open_reaction_dialog(None, window, cx),
    },
    #[cfg(feature = "canary")]
    Kind {
        id: "schedule",
        goes: || {
            use Control::*;
            // The days left of December.
            let days = (20804..=20818).map(ScheduleDay);
            let controls = [Close, ScheduleMonth(true)].into_iter().chain(days);
            (controls.chain([ScheduleTime, Cancel, Confirm]))
                .map(Stop::Control)
                .collect()
        },
        waits: Vec::new,
        open: |root, _, cx| {
            // 2026-12-17 in Japan: sent at 10:00, asked at 9:07.
            let pick = SchedulePick::new("m1", None, 1_797_469_200_000, 1_797_466_020_000, |_| 9 * 3600);
            root.open_dialog(Dialog::Schedule(pick), cx);
        },
    },
    #[cfg(feature = "canary")]
    Kind {
        id: "switch-account",
        goes: || {
            use Control::*;
            vec![Stop::Control(Choices(0)), Stop::Control(Cancel), Stop::Control(Confirm)]
        },
        waits: || {
            use Control::*;
            vec![Stop::Control(Choices(0))]
        },
        open: |root, window, cx| root.ask_switch_account(window, cx),
    },
    Kind {
        id: "launcher",
        goes: || {
            use Control::*;
            vec![
                Stop::Field(LAUNCH_NAME),
                Stop::Control(LaunchAccount),
                Stop::Control(Tip),
                Stop::Control(LaunchFolder),
                Stop::Control(ToolFolder),
                Stop::Control(ToolClone),
                Stop::Control(Launch),
                Stop::Control(Close),
                Stop::Control(LaunchMachine),
            ]
        },
        waits: || {
            use Control::*;
            vec![Stop::Field(LAUNCH_NAME), Stop::Control(Tip)]
        },
        open: |root, _, cx| root.new_session(LaunchPlacement::Modal, cx),
    },
];

fn wt() -> String {
    gasho_gpui::worktree::key("m1", "/repo-wt")
}

/// The session s1 open with the focus in its message box, on a working server that can do what the dialogs are for.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx, _) = window_heard(app, &[]);
    (root, cx)
}

/// [`window`], connected to a hub that hands over what it is sent of `kinds`.
fn window_heard<'a>(
    app: &'a mut TestAppContext,
    kinds: &'static [&'static str],
) -> (Entity<Root>, &'a mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(kinds);
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let live = root.live_mut().expect("the tests' window is connected");
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0", "canLaunch": true,
            "canFork": true, "canReactions": true, "automations": [], "canManageAccounts": true, "canAddApiAccount": true,
            "canSwitchAccount": true, "canPickAccount": true, "folders": ["/repo"],
            "accounts": {"claude": {"accounts": [
                {"id": "home", "status": "available", "email": "home@example.com", "default": true},
                {"id": "work", "status": "available", "email": "work@example.com", "default": false}
            ]}},
            "repos": [{"path": "/repo", "worktrees": [{"path": "/repo-wt", "branch": "feat"}]}],
            "folderRepos": [{"path": "/other", "worktreeCount": 1}],
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "name": "一つ目"}]
        }]))
        .expect("a machine");
        live.machines.senju = serde_json::from_value(json!([
            {"id": "d1", "name": "DELL-PC", "connected": true, "screens": [], "policy": "ask"}
        ]))
        .expect("the Senjus");
        root
    });
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(1000.)));
    let message = message_box(&root, cx);
    cx.update(|window, cx| window.focus(&message, cx));
    confirm_tests::settle_until(&root, cx, "message box focused", on_message);
    (root, cx, next)
}

fn message_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> FocusHandle {
    root.read_with(cx, |root, cx| root.focus(INPUT, cx))
}

fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    confirm_tests::draw(root, cx);
}

fn settle_motion(root: &Entity<Root>, cx: &mut VisualTestContext) {
    confirm_tests::settle_motion(root, cx);
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, kind: &Kind) {
    cx.update(|window, cx| root.update(cx, |root, cx| (kind.open)(root, window, cx)));
    settle_motion(root, cx);
}

fn is_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.dialog_open(cx))
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &'static str) {
    cx.simulate_keystrokes(keys);
    settle_motion(root, cx);
}

fn press_key(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &'static str) {
    cx.simulate_keystrokes(keys);
    draw(root, cx);
}

/// What of the dialog has the focus.
fn at(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Stop> {
    key_tests::at(root, cx).or_else(|| {
        cx.update(|window, cx| {
            let root = root.read(cx);
            let focus = &root.dialog_focus;
            let field = (focus.repo_fields.iter())
                .find(|(_, field)| field.read(cx).focus_handle(cx).is_focused(window))
                .map(|(machine, _)| Stop::RepoField(machine.clone()));
            let search = || {
                (focus.lists.iter())
                    .find(|(_, list)| list.combobox.read(cx).focus_handle(cx).is_focused(window))
                    .map(|(machine, _)| Stop::Search(machine.clone()))
            };
            let name = root.devices.read(cx).name.read(cx).focus_handle(cx).is_focused(window);
            let launch = || {
                (LAUNCH_FIELDS.into_iter())
                    .find(|&i| root.focus(i, cx).is_focused(window))
                    .map(Stop::Field)
            };
            field
                .or_else(search)
                .or(name.then_some(Stop::DeviceName))
                .or_else(launch)
        })
    })
}

/// Tab (Shift+Tab, `back`), told by the field that has the focus where the tests' window does not hear it.
fn tab(root: &Entity<Root>, cx: &mut VisualTestContext, back: bool) -> Option<Stop> {
    let was = at(root, cx);
    press_key(root, cx, if back { "shift-tab" } else { "tab" });
    if at(root, cx) == was {
        let event = InputEvent::Tab { back };
        cx.update(|window, cx| {
            root.update(cx, |root, cx| match was {
                Some(Stop::Field(field)) => root.input_event(field, &event, window, cx),
                Some(Stop::AccountAdd(field)) => root.account_add_event(field, &event, window, cx),
                Some(Stop::DeviceName) => root.device_name_event(&event, window, cx),
                _ => {}
            })
        });
        draw(root, cx);
    }
    at(root, cx)
}

/// The dialog open waits for an answer, that never comes.
fn waits(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let asked = || Some("r1".to_owned());
        if let Some(dialog) = &mut root.overlay.as_mut(cx).dialog {
            match dialog {
                Dialog::Repos(d) => d.busy.push(RepoRequest {
                    request_id: "r1".into(),
                    machine: "m1".into(),
                    path: "/other".into(),
                    action: RepoAction::Register { typed: true },
                }),
                Dialog::AccountAdd(d, _) => d.wait_for_test(),
                Dialog::WorktreeName(d) => d.busy = asked(),
                Dialog::WorktreeNames(d) => d.busy.push(("r1".into(), wt())),
                Dialog::DeviceRename(d, _) => d.busy = true,
                Dialog::SessionFork(d) => d.busy = asked(),
                Dialog::SessionRename(d) => d.busy = asked(),
                Dialog::ScreenGrant(d) => d.busy = asked(),
                Dialog::Reaction(d) => d.busy = asked(),
                #[cfg(feature = "canary")]
                Dialog::Schedule(d) => d.busy = asked(),
                #[cfg(feature = "canary")]
                Dialog::SwitchAccount(d) => d.busy = asked(),
                _ => {}
            }
        }
        root.change_launcher(cx, |launcher| {
            launcher.flow = LaunchFlow::Sending {
                launch: Launch::at("m1", "/repo"),
                request_id: "r1".into(),
                trusted: false,
            };
        });
        cx.notify();
    });
    draw(root, cx);
}

/// What it waits for has failed.
fn fails(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        if let Some(dialog) = &mut root.overlay.as_mut(cx).dialog {
            match dialog {
                Dialog::DeviceRename(d, _) => d.busy = false,
                dialog => dialog.connection_lost(),
            }
        }
        root.change_launcher(cx, |launcher| launcher.flow = LaunchFlow::Idle);
        cx.notify();
    });
    draw(root, cx);
}

fn beside(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.simulate_click(point(px(30.), px(990.)), Modifiers::none());
    settle_motion(root, cx);
}

fn on_message(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    let message = message_box(root, cx);
    cx.update(|window, _| message.is_focused(window))
}

fn palette_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.palette_open(cx))
}

/// Its socket goes, which the tests' app would wait for otherwise.
fn leave(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| {
        if let Screen::Connected(live) = &mut root.screen {
            live.ws = None;
        }
    });
}

/// `check` of each kind, in a window of its own.
fn each(check: impl Fn(&Kind, &Entity<Root>, &mut VisualTestContext)) {
    for kind in KINDS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        check(kind, &root, cx);
        leave(&root, cx);
    }
}

fn panel(cx: &mut VisualTestContext) -> Option<gpui::Bounds<Pixels>> {
    cx.debug_bounds("modal-panel")
}

fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<&'static str> {
    root.read_with(cx, |root, cx| root.shown_plain(cx))
}

// 完了の条件 1.
#[test]
fn tab_goes_round_each_in_its_order() {
    each(|kind, root, cx| {
        open(root, cx, kind);
        assert!(is_open(root, cx), "{}", kind.id);
        let goes = (kind.goes)();
        if kind.id == "schedule" {
            // Of no field and no list of choices, it opens on none of its controls.
            assert_eq!(at(root, cx), None);
            assert_eq!(tab(root, cx, false).as_ref(), goes.first());
        }
        for (i, stop) in goes.iter().enumerate() {
            assert_eq!(at(root, cx).as_ref(), Some(stop), "{}: {i}", kind.id);
            tab(root, cx, false);
        }
        assert_eq!(at(root, cx).as_ref(), goes.first(), "{}: round its end", kind.id);
        for stop in goes.iter().rev() {
            assert_eq!(tab(root, cx, true).as_ref(), Some(stop), "{}: back", kind.id);
        }
    });
}

#[test]
fn esc_and_a_press_beside_each_close_it_and_the_focus_goes_back() {
    each(|kind, root, cx| {
        open(root, cx, kind);
        press(root, cx, "escape");
        assert!(!is_open(root, cx), "{}: Esc", kind.id);
        assert!(on_message(root, cx), "{}: Esc", kind.id);

        // From its last control too.
        open(root, cx, kind);
        tab(root, cx, true);
        press(root, cx, "escape");
        assert!(!is_open(root, cx), "{}: Esc from its last", kind.id);
        assert!(on_message(root, cx), "{}: Esc from its last", kind.id);

        open(root, cx, kind);
        let first = at(root, cx);
        let bounds = panel(cx).expect("it is drawn");
        cx.simulate_click(bounds.origin + point(px(6.), px(6.)), Modifiers::none());
        draw(root, cx);
        assert!(is_open(root, cx), "{}: pressed in it", kind.id);
        assert_eq!(at(root, cx), first, "{}: pressed in it", kind.id);
        beside(root, cx);
        assert!(!is_open(root, cx), "{}: beside", kind.id);
        assert!(on_message(root, cx), "{}: beside", kind.id);
    });
}

#[test]
fn each_opened_over_a_button_takes_the_focus_and_gives_it_back() {
    each(|kind, root, cx| {
        tab(root, cx, true);
        let under = cx.update(|window, cx| window.focused(cx)).expect("a button");
        assert!(!on_message(root, cx));
        for keys in [&["escape"][..], &["tab", "escape"], &["beside"]] {
            let of = format!("{}, {keys:?}", kind.id);
            open(root, cx, kind);
            let host = root
                .read_with(cx, |root, cx| root.shown_host(cx).cloned())
                .expect("it is open");
            assert!(
                cx.update(|window, cx| host.read(cx).has_focus(window, cx) || at_rest(root, window, cx)),
                "{of}"
            );
            for key in keys {
                match *key {
                    "beside" => beside(root, cx),
                    "tab" => press_key(root, cx, "tab"),
                    key => press(root, cx, key),
                }
            }
            assert!(!is_open(root, cx), "{of}");
            assert!(cx.update(|window, _| under.is_focused(window)), "{of}");
        }
    });
}

/// The keys come to what has the focus, once no dialog is open: it is drawn, and a letter goes into the message box, if
/// that has it.
fn assert_keys_come(root: &Entity<Root>, cx: &mut VisualTestContext, of: &str) {
    assert!(!is_open(root, cx), "{of}");
    let drawn = cx.update(|window, cx| {
        let focused = window.focused(cx).expect("something has the focus");
        root.read(cx).focus.contains(&focused, window)
    });
    assert!(drawn, "{of}: what has the focus is drawn");
    if on_message(root, cx) {
        let box_ = root.read_with(cx, |root, cx| root.field(INPUT, cx).clone());
        box_.update(cx, |field, cx| field.set_text("", cx));
        press_key(root, cx, "x");
        assert_eq!(box_.read_with(cx, |field, _| field.text().to_owned()), "x", "{of}");
        box_.update(cx, |field, cx| field.set_text("", cx));
    }
}

#[test]
fn a_field_focused_as_its_dialog_opens_is_not_what_gets_the_focus_back() {
    each(|kind, root, cx| {
        let is_field = |stop: &Stop| !matches!(stop, Stop::Control(_));
        for keys in ["escape", "tab escape", "beside"] {
            let of = format!("{}, {keys}", kind.id);
            let message = message_box(root, cx);
            cx.update(|window, cx| window.focus(&message, cx));
            let focused = cx.update(|window, cx| {
                root.update(cx, |root, cx| {
                    (kind.open)(root, window, cx);
                    root.dialog_opener = None;
                    let stops = root.dialog_stops(cx).unwrap_or_default();
                    let field = stops.iter().find(|(stop, _)| is_field(stop));
                    let focus = field.and_then(|(stop, _)| root.dialog_stop_focus(stop, cx));
                    if let Some(focus) = &focus {
                        window.focus(focus, cx);
                    }
                    focus.is_some()
                })
            });
            settle_motion(root, cx);
            if focused {
                assert!(at(root, cx).is_some_and(|stop| is_field(&stop)), "{of}");
            }
            for key in keys.split(' ') {
                match key {
                    "beside" => beside(root, cx),
                    "tab" => press_key(root, cx, "tab"),
                    _ => press(root, cx, "escape"),
                }
            }
            assert_keys_come(root, cx, &of);
            assert!(on_message(root, cx), "{of}");
        }
    });
}

// Those that do not say what opened them, which is then what had the focus, and the launch form, which has its own way.
#[test]
fn what_opened_the_first_gets_the_focus_back_from_the_one_in_its_place() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let untold = ["worktree-names", "device-rename", "schedule", "launcher"];
    for first in KINDS {
        for then in KINDS.iter().filter(|kind| untold.contains(&kind.id)) {
            if std::ptr::eq(first, then) {
                continue;
            }
            let of = format!("{} after {}", then.id, first.id);
            let message = message_box(&root, cx);
            cx.update(|window, cx| window.focus(&message, cx));
            draw(&root, cx);
            tab(&root, cx, true);
            let under = cx.update(|window, cx| window.focused(cx)).expect("a button");
            open(&root, cx, first);
            press_key(&root, cx, "tab");
            assert!(at(&root, cx).is_some(), "{of}: in the first");
            open(&root, cx, then);
            press(&root, cx, "escape");
            assert_keys_come(&root, cx, &of);
            let back = cx.update(|window, _| under.is_focused(window));
            assert!(back || on_message(&root, cx), "{of}");
        }
    }
    leave(&root, cx);
}

/// Whether the dialog open has the focus with none of its controls having it.
fn at_rest(root: &Entity<Root>, window: &Window, cx: &App) -> bool {
    (root.read(cx).dialog_rest(cx)).is_some_and(|rest| rest.is_focused(window))
}

// While it waits, what was sent is not to be changed: Tab passes over it, and where nothing is left the focus is on
// none of it. Once it has failed, the field sent has it again.
#[test]
fn each_stays_while_it_waits_and_has_the_focus_again_once_it_failed() {
    each(|kind, root, cx| {
        if kind.id == "device-register" {
            // It waits for nothing.
            return;
        }
        let (goes, left) = ((kind.goes)(), (kind.waits)());
        open(root, cx, kind);
        let first = at(root, cx);
        waits(root, cx);
        let kept = first.clone().filter(|first| left.contains(first));
        assert_eq!(at(root, cx), kept, "{}", kind.id);
        press_key(root, cx, "escape");
        cx.simulate_click(point(px(30.), px(990.)), Modifiers::none());
        draw(root, cx);
        assert!(is_open(root, cx), "{}", kind.id);
        assert_eq!(at(root, cx), kept, "{}", kind.id);

        fails(root, cx);
        // The field of a folder to register has it no more: Tab goes to the first.
        let back = first.filter(|_| kind.id != "repos");
        assert_eq!(at(root, cx), back, "{}: failed", kind.id);
        waits(root, cx);
        if left.is_empty() {
            assert_eq!(tab(root, cx, false), None, "{}", kind.id);
        } else {
            let from = goes.iter().filter(|stop| left.contains(stop));
            let order: Vec<_> = from.cloned().collect();
            let mut gone = vec![];
            for _ in 0..=order.len() {
                gone.push(tab(root, cx, false).expect("it goes on"));
            }
            assert_eq!(gone.last(), gone.first(), "{}: round", kind.id);
            gone.pop();
            assert!(order.iter().all(|stop| gone.contains(stop)), "{}: {gone:?}", kind.id);
        }
        fails(root, cx);
        press(root, cx, "escape");
        assert!(!is_open(root, cx), "{}: failed", kind.id);
        assert!(on_message(root, cx), "{}: failed", kind.id);
    });
}

// 完了の条件 2.
#[test]
fn esc_closes_the_palette_over_each_before_it() {
    each(|kind, root, cx| {
        open(root, cx, kind);
        let first = at(root, cx);
        cx.update(|window, cx| root.update(cx, |root, cx| root.toggle_palette(window, cx)));
        settle_motion(root, cx);
        assert!(palette_open(root, cx), "{}", kind.id);
        assert_eq!(confirm_tests::backdrops(cx).len(), 2, "{}", kind.id);

        press(root, cx, "escape");
        assert!(!palette_open(root, cx), "{}", kind.id);
        assert!(is_open(root, cx), "{}: the palette alone", kind.id);
        assert_eq!(at(root, cx), first, "{}", kind.id);
        press(root, cx, "escape");
        assert!(!is_open(root, cx), "{}", kind.id);
        assert!(on_message(root, cx), "{}", kind.id);
    });
}

fn each_in_slice_takes_the_place_of_the_one_open(firsts: &[Kind]) {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    for first in firsts {
        for then in KINDS {
            if std::ptr::eq(first, then) {
                continue;
            }
            let of = format!("{} after {}", then.id, first.id);
            open(&root, cx, first);
            assert_eq!(shown(&root, cx), Some(first.id), "{of}");
            cx.update(|window, cx| root.update(cx, |root, cx| (then.open)(root, window, cx)));
            draw(&root, cx);
            assert!(confirm_tests::backdrops(cx).len() <= 1, "{of}");
            cx.executor().advance_clock(Duration::from_millis(75));
            draw(&root, cx);
            assert!(confirm_tests::backdrops(cx).len() <= 1, "{of}");
            cx.executor().advance_clock(Duration::from_secs(1));
            draw(&root, cx);
            assert_eq!(confirm_tests::backdrops(cx).len(), 1, "{of}");
            assert_eq!(shown(&root, cx), Some(then.id), "{of}");
            press(&root, cx, "escape");
            assert!(!is_open(&root, cx), "{of}");
            assert!(on_message(&root, cx), "{of}");
        }
    }
    leave(&root, cx);
}

// The launch form too, which is none of the dialogs [`OverlayHost`] keeps.
#[test]
fn each_of_first_half_takes_the_place_of_the_one_open() {
    each_in_slice_takes_the_place_of_the_one_open(&KINDS[..KINDS.len() / 2]);
}

#[test]
fn each_of_second_half_takes_the_place_of_the_one_open() {
    each_in_slice_takes_the_place_of_the_one_open(&KINDS[KINDS.len() / 2..]);
}

#[test]
fn the_bubble_of_an_i_closes_before_its_dialog() {
    each(|kind, root, cx| {
        let (mark, bubble) = match kind.id {
            "repos" => ("info-tip-repos", "info-tip-bubble-repos"),
            "session-rename" => ("info-tip-session-rename", "info-tip-bubble-session-rename"),
            "launcher" => ("info-tip-launch-folder", "info-tip-bubble-launch-folder"),
            _ => return,
        };
        open(root, cx, kind);
        let mark = cx.debug_bounds(mark).expect("its 「i」 is drawn").center();
        for by_key in [true, false] {
            cx.simulate_click(mark, Modifiers::none());
            draw(root, cx);
            assert!(cx.debug_bounds(bubble).is_some(), "{}", kind.id);
            if by_key {
                press_key(root, cx, "escape");
            } else {
                cx.simulate_click(point(px(30.), px(990.)), Modifiers::none());
                draw(root, cx);
            }
            assert!(cx.debug_bounds(bubble).is_none(), "{}", kind.id);
            assert!(is_open(root, cx), "{}: the bubble alone", kind.id);
            assert_eq!(at(root, cx), Some(Stop::Control(Control::Tip)), "{}", kind.id);
        }
        beside(root, cx);
        assert!(!is_open(root, cx), "{}", kind.id);
    });
}

// The list of a field, opened in the dialog, has Esc and the presses beside it first.
#[test]
fn a_list_open_in_a_dialog_closes_before_it() {
    each(|kind, root, cx| {
        let (control, list) = match kind.id {
            "session-fork" => (Control::LaunchAccount, "session-fork-account-list"),
            "launcher" => (Control::LaunchAccount, "launch-account-list"),
            _ => return,
        };
        open(root, cx, kind);
        while at(root, cx) != Some(Stop::Control(control.clone())) {
            tab(root, cx, false);
        }
        press_key(root, cx, "enter");
        assert!(cx.debug_bounds(list).is_some(), "{}", kind.id);
        press_key(root, cx, "escape");
        assert!(cx.debug_bounds(list).is_none(), "{}", kind.id);
        assert!(is_open(root, cx), "{}: the list alone", kind.id);
        assert_eq!(at(root, cx), Some(Stop::Control(control.clone())), "{}", kind.id);

        // Tab closes it and goes on.
        press_key(root, cx, "enter");
        assert!(cx.debug_bounds(list).is_some(), "{}", kind.id);
        let goes = (kind.goes)();
        let after = goes.iter().position(|stop| *stop == Stop::Control(control.clone()));
        press_key(root, cx, "tab");
        assert!(cx.debug_bounds(list).is_none(), "{}: Tab", kind.id);
        assert_eq!(at(root, cx).as_ref(), after.map(|i| &goes[i + 1]), "{}: Tab", kind.id);
        press(root, cx, "escape");
        assert!(!is_open(root, cx), "{}", kind.id);
    });
}

/// The field that has the focus.
fn field_in_focus(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Entity<TextInput>> {
    let stop = at(root, cx)?;
    root.read_with(cx, |root, cx| match stop {
        Stop::Field(field) => Some(root.field(field, cx).clone()),
        Stop::RepoField(machine) => root.dialog_focus.repo_fields.get(&machine).cloned(),
        Stop::DeviceName => Some(root.devices.read(cx).name.clone()),
        Stop::AccountAdd(field) => Some(root.accounts.read(cx).add[field].clone()),
        Stop::Search(_) | Stop::Control(_) => None,
    })
}

/// The IME converts へんかん in `field`, empty before.
fn converts(root: &Entity<Root>, cx: &mut VisualTestContext, field: &Entity<TextInput>) {
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.set_text("", cx);
            field.replace_and_mark_text_in_range(None, "へんかん", None, window, cx);
        })
    });
    draw(root, cx);
}

// Enter and Esc are the IME's while it converts: nothing is sent, and neither the dialog nor the focus goes.
#[test]
fn enter_and_esc_are_the_ime_s_while_a_field_of_each_converts() {
    each(|kind, root, cx| {
        open(root, cx, kind);
        let first = at(root, cx);
        let Some(field) = field_in_focus(root, cx) else {
            return;
        };
        let sent = Rc::new(Cell::new(0));
        let _heard = cx.update(|_, cx| {
            let sent = sent.clone();
            cx.subscribe(&field, move |_, event, _| {
                if matches!(event, InputEvent::Submit) {
                    sent.set(sent.get() + 1);
                }
            })
        });
        converts(root, cx, &field);
        for key in ["enter", "escape"] {
            press_key(root, cx, key);
            assert!(is_open(root, cx), "{}: {key}", kind.id);
            assert_eq!(at(root, cx), first, "{}: {key}", kind.id);
            assert_eq!(sent.get(), 0, "{}: {key}", kind.id);
            assert!(
                field.read_with(cx, |field, _| field.is_composing()),
                "{}: {key}",
                kind.id
            );
        }
        cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
        press(root, cx, "escape");
        assert!(!is_open(root, cx), "{}: once it is done", kind.id);
        assert!(on_message(root, cx), "{}", kind.id);
    });
}

// Decided for 4rtofl/Gasho.GPUI#1131: Tab, where the IME leaves it to the window, left the field before.
#[test]
fn tab_is_the_ime_s_while_a_field_of_each_converts() {
    each(|kind, root, cx| {
        open(root, cx, kind);
        let first = at(root, cx);
        let Some(field) = field_in_focus(root, cx) else {
            return;
        };
        converts(root, cx, &field);
        for back in [false, true] {
            assert_eq!(tab(root, cx, back), first, "{}", kind.id);
            let (text, composing) = field.read_with(cx, |field, _| (field.text().to_owned(), field.is_composing()));
            assert_eq!((text.as_str(), composing), ("へんかん", true), "{}", kind.id);
        }
        cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
        draw(root, cx);
        assert_ne!(tab(root, cx, false), first, "{}: once it is done", kind.id);
        assert_eq!(
            field.read_with(cx, |field, _| field.text().to_owned()),
            "へんかん",
            "{}",
            kind.id
        );
    });
}

// The search of the repositories offered is egpui's.
#[test]
fn esc_in_the_search_of_the_repositories_offered_closes_the_dialog_unless_the_ime_converts() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let repos = &KINDS[0];
    let on_search = |cx: &mut VisualTestContext| {
        open(&root, cx, repos);
        while !matches!(at(&root, cx), Some(Stop::Search(_))) {
            tab(&root, cx, false);
        }
        root.read_with(cx, |root, cx| {
            root.dialog_focus.searches(cx).next().expect("the search").clone()
        })
    };
    let search = on_search(cx);
    cx.update(|window, cx| {
        search.update(cx, |search, cx| {
            search.replace_and_mark_text_in_range(None, "おt", None, window, cx);
        })
    });
    draw(&root, cx);
    press_key(&root, cx, "escape");
    assert!(is_open(&root, cx), "the IME's");
    assert!(matches!(at(&root, cx), Some(Stop::Search(_))));
    cx.update(|window, cx| search.update(cx, |search, cx| search.unmark_text(window, cx)));
    draw(&root, cx);
    press(&root, cx, "escape");
    assert!(!is_open(&root, cx), "with what is written in it");
    assert!(on_message(&root, cx));
    leave(&root, cx);
}

// In a window lower than the dialog, Tab brings the control it comes to into view (decided for 4rtofl/Gasho.GPUI#1131:
// most dialogs did not before).
#[test]
fn tab_brings_each_control_into_view_in_a_low_window() {
    each(|kind, root, cx| {
        cx.simulate_resize(size(px(1200.), px(200.)));
        open(root, cx, kind);
        for _ in (kind.goes)() {
            tab(root, cx, false);
            let Some(Stop::Control(control)) = at(root, cx) else {
                continue;
            };
            let drawn = root.read_with(cx, |root, _| root.dialog_focus.controls[&control].layout.bounds());
            assert!(
                drawn.top() >= px(16.) && drawn.bottom() <= px(200. - 16.),
                "{}: {control:?} is at {drawn:?}",
                kind.id
            );
        }
    });
}

// Tab goes to the radio buttons as one; the arrows move among them.
#[test]
fn the_arrows_bring_each_radio_button_into_view_in_a_low_window() {
    let kind = KINDS.iter().find(|kind| kind.id == "reaction").expect("it has them");
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    cx.simulate_resize(size(px(1200.), px(200.)));
    open(&root, cx, kind);
    while !matches!(at(&root, cx), Some(Stop::Control(Control::Choices(_)))) {
        tab(&root, cx, false);
    }
    let mut rows = Vec::new();
    for _ in 0..40 {
        press_key(&root, cx, "right");
        let picked = root.read_with(cx, |root, cx| match &root.overlay.read(cx).dialog {
            Some(Dialog::Reaction(d)) => {
                (d.emoji.as_ref()).and_then(|emoji| d.choices().iter().position(|e| e == emoji))
            }
            _ => panic!("it is open"),
        });
        // Back at the first, which is of none.
        let Some(picked) = picked else {
            break;
        };
        let drawn = cx
            .debug_bounds(Box::leak(format!("reaction-emoji-{picked}").into_boxed_str()))
            .expect("it is drawn");
        let seen = drawn.top() >= px(16.) && drawn.bottom() <= px(200. - 16.);
        assert!(seen, "{picked} is at {drawn:?}");
        rows.push(picked);
    }
    assert!(rows.len() > 8, "more than a row: {rows:?}");
    leave(&root, cx);
}

// Closed by the window's keys, the focus being under it, or by its answer: not by the [`ModalHost`] itself.
#[test]
fn one_closed_from_outside_leaves_nothing_to_the_next() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    for by_answer in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        let message = message_box(&root, cx);
        tab(&root, cx, true);
        let first = if by_answer { &KINDS[1] } else { launcher };
        open(&root, cx, first);
        if by_answer {
            root.update(cx, |root, cx| {
                root.live_mut().expect("it is connected").drop_dialog(cx);
                cx.notify();
            });
            settle_motion(&root, cx);
        } else {
            press(&root, cx, "escape");
        }
        assert!(!is_open(&root, cx));

        cx.update(|window, cx| window.focus(&message, cx));
        draw(&root, cx);
        open(&root, cx, launcher);
        tab(&root, cx, false);
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx));
        assert!(
            on_message(&root, cx),
            "not to what opened the first, by its answer: {by_answer}"
        );
        leave(&root, cx);
    }
}

// As opened from the message box: on the name, which what is typed goes into.
#[test]
fn the_launch_form_opened_over_a_button_goes_on_as_from_the_message_box() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    let goes = (launcher.goes)();
    for (keys, comes_to) in [("tab", 1), ("shift-tab", goes.len() - 1)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        tab(&root, cx, true);
        let under = cx.update(|window, cx| window.focused(cx)).expect("a button");
        assert!(!on_message(&root, cx));
        open(&root, cx, launcher);
        assert_eq!(at(&root, cx).as_ref(), goes.first(), "{keys}");
        assert_eq!(
            tab(&root, cx, keys == "shift-tab").as_ref(),
            Some(&goes[comes_to]),
            "{keys}"
        );
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx));
        assert!(cx.update(|window, _| under.is_focused(window)), "{keys}: back to it");
        leave(&root, cx);
    }
}

/// The session s1 has an answer, and the focus is on the button that sends its message again.
fn on_send_again(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        let mut transcript = detail.transcript_mut();
        transcript.loaded = true;
        transcript.asked_turns = true;
        transcript.entries = serde_json::from_value(json!([
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "最初の質問"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "答えです。"}]}
        ]))
        .expect("the entries");
        transcript.revision += 1;
    });
    draw(root, cx);
    for _ in 0..20 {
        if sends_again(root, cx) {
            return;
        }
        tab(root, cx, true);
    }
    panic!("Shift+Tab comes to it");
}

/// Whether the button that sends the message again has the focus.
fn sends_again(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| root.read(cx).focus_described(window, cx))
        .contains("reply-regenerate")
}

/// The form's name, heard by its window: the tests' does not hear its fields.
fn name_heard(root: &Entity<Root>, cx: &mut VisualTestContext) -> gpui::Subscription {
    cx.update(|window, cx| {
        let (root, field) = (root.clone(), root.read(cx).field(LAUNCH_NAME, cx).clone());
        window.subscribe(&field, cx, move |_, event, window, cx| {
            root.update(cx, |root, cx| root.input_event(LAUNCH_NAME, event, window, cx));
        })
    })
}

/// How many messages are on their way to the sessions once `key` is pressed and let go, which is what presses a button.
fn inputs_after(root: &Entity<Root>, cx: &mut VisualTestContext, key: &'static str) -> usize {
    cx.simulate_keystrokes(key);
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse(key).expect("a key"),
    });
    draw(root, cx);
    root.read_with(cx, |root, _| root.pending_inputs.values().flatten().count())
}

// 4rtofl/Gasho.Epic#2096: the button under the form had the keys still, and sent its message again.
#[test]
fn a_key_pressed_in_the_launch_form_over_the_button_that_sends_again_is_the_form_s() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    for key in ["enter", "space"] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = window_heard(&mut app, &["session.input", "session.launch"]);
        let _heard = name_heard(&root, cx);
        on_send_again(&root, cx);
        let pressed = |cx: &mut VisualTestContext| inputs_after(&root, cx, key);

        open(&root, cx, launcher);
        assert_eq!(pressed(cx), 0, "{key}: nothing is sent to the session under it");
        assert!(is_open(&root, cx), "{key}");
        if key == "enter" {
            assert_eq!(next()["type"], "session.launch");
            fails(&root, cx);
            assert_eq!(at(&root, cx), Some(Stop::Field(LAUNCH_NAME)), "it did not start");
        } else {
            let name = root.read_with(cx, |root, cx| root.field(LAUNCH_NAME, cx).read(cx).text().to_owned());
            assert_eq!(name, " ", "typed in the form");
        }

        press(&root, cx, "escape");
        assert!(sends_again(&root, cx), "{key}: back to it");
        assert_eq!(pressed(cx), 1, "{key}: sent, with the form closed");
        // The next heard: the launch was asked for once.
        let sent = next();
        assert_eq!(
            (&sent["type"], &sent["text"]),
            (&json!("session.input"), &json!("最初の質問")),
            "{key}"
        );
        leave(&root, cx);
    }
}

// It comes by itself, over what is used by then: a key meant for that neither trusts the folder nor starts anything.
#[test]
fn enter_as_the_trust_is_asked_for_over_another_session_sends_nothing() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    let mut app = TestAppContext::single();
    let (root, cx, next) = window_heard(&mut app, &["session.input", "session.launch"]);
    let _heard = name_heard(&root, cx);
    open(&root, cx, launcher);
    waits(&root, cx);
    root.update(cx, |root, cx| {
        let live = root.live_mut().expect("it is connected");
        let mut machines = live.machines.list.to_vec();
        let s2 = SessionInfo {
            session_id: "s2".into(),
            ..machines[0].sessions[0].clone()
        };
        machines[0].sessions.push(s2);
        live.machines.list = machines.into();
        root.open_session("m1", "s2", cx);
        // Nothing answers what it asks to read.
        root.live_mut().expect("it is connected").detail = Some(crate::ui::Detail::new("m1", "s2", false));
    });
    draw(&root, cx);
    on_send_again(&root, cx);

    let answer = json!({
        "type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": false, "needsTrust": true}
    });
    root.update(cx, |root, cx| root.ws_event(hub_event(answer), cx));
    settle_motion(&root, cx);
    let asked = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            root.launcher(cx)
                .is_some_and(|launcher| launcher.flow.to_trust().is_some())
        })
    };
    assert!(asked(cx));
    assert_eq!(at(&root, cx), Some(Stop::Field(LAUNCH_NAME)));
    assert_eq!(inputs_after(&root, cx, "enter"), 0);
    assert!(asked(cx), "it is asked still");

    press(&root, cx, "escape");
    assert!(sends_again(&root, cx), "back to it");
    assert_eq!(inputs_after(&root, cx, "enter"), 1);
    assert_eq!(next()["type"], "session.input", "the first thing sent");
    leave(&root, cx);
}

// Opened in place of the form, from its ✕, which those have too.
#[test]
fn what_opened_the_launch_form_gets_the_focus_back_from_the_dialog_in_its_place() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    for then in ["repos", "account-add", "session-rename"] {
        let then = KINDS.iter().find(|kind| kind.id == then).expect("the dialog");
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app);
        tab(&root, cx, true);
        let under = cx.update(|window, cx| window.focused(cx)).expect("a button");
        open(&root, cx, launcher);
        while at(&root, cx) != Some(Stop::Control(Control::Close)) {
            tab(&root, cx, true);
        }
        open(&root, cx, then);
        press(&root, cx, "escape");
        assert!(!is_open(&root, cx), "{}", then.id);
        assert!(cx.update(|window, _| under.is_focused(window)), "{}", then.id);
        leave(&root, cx);
    }
}

// The page gone to has the focus, though the button the form was opened from is still beside it.
#[test]
fn a_page_gone_to_over_the_launch_form_does_not_give_the_focus_back_to_what_opened_it() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let home = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).stops.get("nav-home", cx));
    cx.update(|window, cx| window.focus(&home, cx));
    draw(&root, cx);
    open(&root, cx, launcher);
    assert!(at(&root, cx).is_some());
    root.update(cx, |root, cx| root.go(Route::Plugins, cx));
    settle_motion(&root, cx);
    assert!(!is_open(&root, cx));
    assert!(!cx.update(|window, _| home.is_focused(window)));
    leave(&root, cx);
}

// The button it was opened from is still there, but the session started is what is written to.
#[test]
fn a_session_the_launch_form_started_has_the_focus_in_its_message_box() {
    let launcher = KINDS.iter().find(|kind| kind.id == "launcher").expect("the form");
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let attach = root.read_with(cx, |root, cx| root.composer.read(cx).toolbar_focus.attach.clone());
    cx.update(|window, cx| window.focus(&attach, cx));
    draw(&root, cx);
    open(&root, cx, launcher);
    tab(&root, cx, false);
    waits(&root, cx);
    root.update(cx, |root, cx| {
        let answer = json!({
            "type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": true, "sessionId": "s2"}
        });
        let live = root.live_mut().expect("it is connected");
        let mut machines = live.machines.list.to_vec();
        let s2 = SessionInfo {
            session_id: "s2".into(),
            ..machines[0].sessions[0].clone()
        };
        machines[0].sessions.push(s2);
        live.machines.list = machines.into();
        root.ws_event(hub_event(answer), cx);
    });
    settle_motion(&root, cx);
    assert!(!is_open(&root, cx));
    let shown = root.read_with(cx, |root, _| {
        root.detail_ref().map(|detail| detail.transcript().session_id.clone())
    });
    assert_eq!(shown.as_deref(), Some("s2"));
    assert!(on_message(&root, cx));
    leave(&root, cx);
}
