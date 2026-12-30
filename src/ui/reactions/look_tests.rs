// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the Reactions say and how they look where they had stayed apart from gasho-web's (4rtofl/Gasho.Epic#1239, 6-18
//! to 6-32): each test goes the way its difference is seen, named by its number there. They are Gasho Canary's, as the
//! Reactions are; the 「自動処理」 screen's are with it ([`super::super::automations`]).

use std::time::Duration;

use gasho_gpui::automation::event_text;
use gasho_gpui::local_time;
use gasho_gpui::motion::Tween;
use gasho_gpui::turns;
use gpui::{AppContext as _, Entity, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::super::REACTION_NAME;
use super::super::automations::Column;
use super::super::dialogs::{Control, Dialog, Stop};
use super::super::input::{InputEvent, TextInput};
use super::super::markdown_view::COPIED_FOR;
use super::super::sidebar::heading::tests::{connect, connect_to};
use super::super::tooltip::said_over;
use super::super::{Root, Route, Screen};
use super::EMOJIS;
use super::screen_tests::{HOUR, T, answer, at, live, redraw, run, turn, window};

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let on = at(cx, selector).unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(on.center(), Modifiers::none());
    redraw(root, cx);
}

/// The name field heard as `Root::new` hears its fields, which the tests' window does not: Enter, Tab and what is typed.
fn hear_the_name(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update_in(cx, |root, window, cx| {
        let field = root.field(REACTION_NAME, cx).clone();
        cx.subscribe_in(&field, window, |root, _, event: &InputEvent, window, cx| {
            root.input_event(REACTION_NAME, event, window, cx)
        })
        .detach();
    });
}

/// The dialog of a new Reaction, opened with its name field ready to type in.
fn new_reaction(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update_in(cx, |root, window, cx| root.open_reaction_dialog(None, window, cx));
    redraw(root, cx);
}

/// Whether the dialog's 「作成する」 or 「変更する」 can be pressed.
fn can_send(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &root.screen else {
            panic!("expected connected screen");
        };
        let dialog = live.dialog(cx).expect("the dialog is open");
        let stops = dialog.stops(live, &root.overlay.read(cx).fields, &root.dialog_focus, cx);
        let stops = stops.expect("its stops");
        stops.contains(&(Stop::Control(Control::Confirm), true))
    })
}

fn dialog_error(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.update(cx, |root, cx| match live(root).dialog(cx) {
        Some(Dialog::Reaction(d)) => d.error.as_ref().map(ToString::to_string),
        _ => panic!("the dialog is open"),
    })
}

/// More working servers beside m1 that keep Reactions, by their id and name.
fn and_working_servers(root: &Entity<Root>, cx: &mut VisualTestContext, more: &[(&str, &str)]) {
    root.update(cx, |root, _| {
        let live = live(root);
        let mut list = live.machines.list.to_vec();
        list.extend(more.iter().map(|(id, name)| {
            serde_json::from_value(json!({
                "id": id, "name": name, "connected": true, "canAutomations": true, "canReactions": true,
                "sessions": [], "automations": []
            }))
            .unwrap()
        }));
        live.machines.list = list.into();
    });
    redraw(root, cx);
}

// 6-18 (gasho-web's `problem`): what is wrong with the name shows as it is typed, and 「作成する」 waits until it is
// right; nothing is sent.
#[gpui::test]
fn a_name_there_already_is_said_as_it_is_typed_and_cannot_be_sent(app: &mut TestAppContext) {
    const PROBLEM: &str = "reaction-dialog-problem-この working server に、同じ名前の Reaction があります。";
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| connect(root, "automation.create", cx));
    hear_the_name(&root, cx);
    new_reaction(&root, cx);
    assert!(at(cx, PROBLEM).is_none());
    assert!(!can_send(&root, cx), "no name yet");

    cx.simulate_input("ci-fix");
    redraw(&root, cx);
    assert!(at(cx, PROBLEM).is_some(), "said before it is sent");
    assert!(!can_send(&root, cx));
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(sent(), None);
    assert_eq!(dialog_error(&root, cx), None, "said once, in amber");

    cx.simulate_input("2");
    redraw(&root, cx);
    assert!(at(cx, PROBLEM).is_none(), "right again");
    assert!(can_send(&root, cx));
    cx.simulate_keystrokes("enter");
    assert_eq!(sent().expect("automation.create")["name"], json!("ci-fix2"));
}

// 6-18: a name too long is said as well. The field takes 80 characters at most, as gasho-web's `maxLength`: one longer
// is there only where the Reaction had it.
#[gpui::test]
fn a_name_too_long_is_said_and_cannot_be_sent(app: &mut TestAppContext) {
    const PROBLEM: &str = "reaction-dialog-problem-名前は 80 文字までです。";
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let long = "あ".repeat(81);
    root.update_in(cx, |root, window, cx| {
        let field = cx.new(|cx| TextInput::new(false, "", "", cx));
        root.overlay.as_mut(cx).fields.replace(REACTION_NAME, field);
        root.open_reaction_dialog(Some(("m1".into(), "a1".into())), window, cx);
        root.set_value(REACTION_NAME, &long, cx);
    });
    redraw(&root, cx);
    assert!(at(cx, PROBLEM).is_some());
    assert!(!can_send(&root, cx));
    root.update(cx, |root, cx| root.set_value(REACTION_NAME, &"あ".repeat(80), cx));
    redraw(&root, cx);
    assert!(at(cx, PROBLEM).is_none());
    assert!(can_send(&root, cx));
}

// 6-18 (gasho-web's `setError(undefined)` as the name changes): why it was refused goes as the name is typed again.
#[gpui::test]
fn why_it_was_refused_goes_as_the_name_is_typed_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| connect(root, "automation.create", cx));
    hear_the_name(&root, cx);
    new_reaction(&root, cx);
    cx.simulate_input("nightly");
    cx.simulate_keystrokes("enter");
    let wire = sent().expect("automation.create");
    answer(&root, cx, &wire, json!({"ok": false, "error": "この名前は使えません"}));
    assert_eq!(dialog_error(&root, cx).as_deref(), Some("この名前は使えません"));
    cx.simulate_input("2");
    redraw(&root, cx);
    assert_eq!(dialog_error(&root, cx), None);
}

// 6-12 (gasho-web's `RunsPane`): the time of a record says its date and seconds under the pointer, in the table and in
// the cards of a narrow window.
#[gpui::test]
fn the_time_of_a_record_says_its_date_and_seconds(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, cx| {
        let records = &mut live(root).reaction_records;
        records.told("m1", run("p1", T, Some("CI を直しました。")));
        root.open_reaction_runs(cx);
    });
    let whole = local_time::date_time(T, local_time::offset_seconds((T / 1000.) as i64));
    assert!(whole.starts_with("2026/12/") && whole.ends_with(":00"), "{whole}");
    for width in [1280., 600.] {
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        let (said, _) = said_over(cx, "automation-run-at-m1-p1").expect("it says something");
        assert_eq!(said, whole, "{width}");
    }
}

/// How opaque the border of the part `selector` is painted.
fn border_alpha(cx: &mut VisualTestContext, selector: &str) -> f32 {
    let on = at(cx, selector).unwrap_or_else(|| panic!("{selector} is drawn"));
    // The test's window has a scale factor of 2, and `painted_quads` gives device pixels.
    let near = |device: f32, logical: gpui::Pixels| (device - f32::from(logical) * 2.).abs() < 1.;
    let quads = cx.update(|window, _| window.painted_quads());
    let quad = quads.iter().find(|quad| {
        let b = quad.bounds;
        quad.border_widths.top.0 > 0.
            && near(b.left().0, on.left())
            && near(b.top().0, on.top())
            && near(b.size.width.0, on.size.width)
            && near(b.size.height.0, on.size.height)
    });
    quad.unwrap_or_else(|| panic!("{selector} has a border")).border_color.a
}

// 6-20 (gasho-web's `disabled`): with no working server connected that keeps Reactions, 「新しい Reaction」 is dim, at the
// list's top and in the middle of the screen with none.
#[gpui::test]
fn a_new_reaction_cannot_be_made_while_no_working_server_is_connected(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    for button in ["reaction-new", "reaction-start"] {
        root.update(cx, |root, cx| {
            let machine = &mut live(root).machines.list[0];
            machine.connected = true;
            if button == "reaction-start" {
                machine.automations = Some(Vec::new());
            }
            root.sync_reactions(cx);
        });
        redraw(&root, cx);
        let lit = border_alpha(cx, button);
        root.update(cx, |root, _| live(root).machines.list[0].connected = false);
        redraw(&root, cx);
        assert_eq!(border_alpha(cx, button), lit * 0.5, "{button}: `disabled:opacity-50`");
        click(&root, cx, button);
        root.update(cx, |root, cx| assert!(live(root).dialog(cx).is_none(), "{button}"));

        root.update(cx, |root, _| live(root).machines.list[0].connected = true);
        redraw(&root, cx);
        click(&root, cx, button);
        root.update(cx, |root, cx| {
            assert!(live(root).dialog(cx).is_some(), "{button}: connected again");
            root.close_modal(cx);
        });
        redraw(&root, cx);
    }
}

// 6-21 (gasho-web's `!synced`): before the Gasho server has told its state, the list says 「読み込み中…」 under 「記録」,
// also where it is alone, in a narrow window.
#[gpui::test]
fn the_list_says_it_is_being_read_until_it_is(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
    root.update(cx, |root, cx| {
        live(root).machines.received = false;
        root.open_reactions(cx);
    });
    for width in [1280., 600.] {
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        let runs = at(cx, "reaction-runs").expect("「記録」");
        let reading = at(cx, "reactions-list-reading").expect("「読み込み中…」");
        assert_eq!(reading.top(), runs.bottom(), "{width}: right under 「記録」");
    }
    root.update(cx, |root, _| live(root).machines.received = true);
    redraw(&root, cx);
    assert!(at(cx, "reactions-list-reading").is_none());
}

// 6-22 (gasho-web's `Conversation`): while the conversation is being had, a spinner turns before the line that says so,
// for one of the list and for one just made that is not listed yet.
#[gpui::test]
fn a_spinner_turns_while_the_conversation_is_being_had(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    assert!(at(cx, "reaction-preparing-spinner").is_none(), "it is there");
    root.update(cx, |root, cx| {
        let _ = connect_to(root, vec![], cx);
        live(root).machines.list[0].automations.as_mut().unwrap()[0].chat_session_id = None;
        root.sync_reactions(cx);
    });
    redraw(&root, cx);
    let spinner = at(cx, "reaction-preparing-spinner").expect("it turns");
    assert_eq!(
        (spinner.size.width, spinner.size.height),
        (px(16.), px(16.)),
        "`size-4`"
    );

    root.update(cx, |root, cx| root.reaction_made("m1", "a9", Some("c9"), cx));
    redraw(&root, cx);
    assert!(at(cx, "reaction-preparing-spinner").is_some(), "one just made");
}

// 6-23: a failure told with no reason says which of them it was, as gasho-web's.
#[gpui::test]
fn a_failure_with_no_reason_says_what_could_not_be_done(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let kinds = vec!["automation.set", "automation.run", "automation.remove"];
    let sent = root.update(cx, |root, cx| connect_to(root, kinds, cx));
    type Press = fn(&mut Root, &mut gpui::Context<Root>);
    let presses: [(Press, &str); 3] = [
        (
            |root, cx| root.switch_reaction("m1", "a1", false, cx),
            "変えられませんでした。",
        ),
        (|root, cx| root.run_reaction("m1", "a1", cx), "動かせませんでした。"),
        (
            |root, cx| root.remove_reaction("m1", "a1", cx),
            "削除できませんでした。",
        ),
    ];
    for (press, said) in presses {
        root.update(cx, press);
        let wire = sent().expect("what was asked");
        answer(&root, cx, &wire, json!({"ok": false}));
        root.update(cx, |root, _| assert_eq!(root.reactions.error("m1/a1"), Some(said)));
    }
    root.update(cx, |root, cx| root.run_reaction("m1", "a1", cx));
    let wire = sent().expect("automation.run");
    answer(&root, cx, &wire, json!({"ok": false, "error": "上限です"}));
    root.update(cx, |root, _| {
        assert_eq!(
            root.reactions.error("m1/a1"),
            Some("上限です"),
            "a reason is said as it is"
        )
    });
}

// 6-24 (gasho-web's `busy === "remove"`): 「削除する」 says 「削除しています…」 until the answer comes.
#[gpui::test]
fn the_button_says_it_is_being_removed_until_the_answer_comes(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    let sent = root.update(cx, |root, cx| connect(root, "automation.remove", cx));
    click(&root, cx, "reaction-remove");
    let asked = at(cx, "reaction-remove-yes").expect("「削除する」").size.width;
    click(&root, cx, "reaction-remove-yes");
    let wire = sent().expect("automation.remove");
    let removing = at(cx, "reaction-remove-yes").expect("still there").size.width;
    assert!(removing > asked, "the longer 「削除しています…」: {removing} > {asked}");
    answer(&root, cx, &wire, json!({"ok": true}));
    assert!(at(cx, "reaction-remove-yes").is_none(), "removed");
}

// 6-25 (gasho-web's `choices`): an emoji picked elsewhere (`gasho-daemon automation edit --emoji`) has a cell of its own
// at the end, and can be picked again after another.
#[gpui::test]
fn an_emoji_not_offered_has_its_own_cell_at_the_end(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    hear_the_name(&root, cx);
    let edit = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.update_in(cx, |root, window, cx| {
            root.open_reaction_dialog(Some(("m1".into(), "a1".into())), window, cx)
        });
        redraw(root, cx);
    };
    let picked = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| match live(root).dialog(cx) {
            Some(Dialog::Reaction(d)) => d.emoji.clone(),
            _ => panic!("the dialog is open"),
        })
    };
    edit(&root, cx);
    assert!(at(cx, "reaction-emoji-23").is_none(), "🩹 is offered");
    root.update(cx, |root, cx| root.close_modal(cx));

    root.update(cx, |root, _| {
        live(root).machines.list[0].automations.as_mut().unwrap()[0].emoji = Some("🦀".into())
    });
    edit(&root, cx);
    // Until the dialog has come in: as it starts to, it is transparent, and gpui keeps no quad of what cannot be seen.
    cx.executor().advance_clock(Tween::ANIMATE_IN.duration);
    redraw(&root, cx);
    let elsewhere = at(cx, "reaction-emoji-23").expect("after the 23 offered");
    // The one above it: gpui rounds the edges of each to the screen's pixels, so that columns of one width differ by one.
    let above = at(cx, "reaction-emoji-15").expect("offered");
    assert_eq!(elsewhere.left(), above.left(), "under it");
    assert_eq!(elsewhere.size, above.size, "as wide, alone in its row");
    let picked_look = border_alpha(cx, "reaction-emoji-23");
    assert!(picked_look > 0., "shown as the one picked");
    click(&root, cx, "reaction-emoji-0");
    assert_eq!(picked(&root, cx).as_deref(), Some("👀"));
    click(&root, cx, "reaction-emoji-23");
    assert_eq!(picked(&root, cx).as_deref(), Some("🦀"));
    // Its name's field, then Tab to the emoji: the arrows reach it as the others.
    root.update_in(cx, |root, window, cx| {
        window.focus(&root.focus(REACTION_NAME, cx), cx);
    });
    for (keys, emoji) in [("tab", "🦀"), ("left", EMOJIS[22]), ("right", "🦀")] {
        cx.simulate_keystrokes(keys);
        redraw(&root, cx);
        assert_eq!(picked(&root, cx).as_deref(), Some(emoji), "{keys}");
    }
}

// 6-27 (gasho-web's form): the working server it is made on, then its name, then its emoji.
#[gpui::test]
fn a_new_reaction_asks_its_working_server_then_its_name_then_its_emoji(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    and_working_servers(&root, cx, &[("m2", "mini")]);
    new_reaction(&root, cx);
    let server = at(cx, "reaction-server-field").expect("two working servers: which one");
    let name = at(cx, "reaction-dialog-glyph").expect("its glyph, beside its name");
    let emoji = at(cx, "reaction-emoji-none").expect("the emoji");
    assert!(server.bottom() < name.top(), "{server:?} over {name:?}");
    assert!(name.bottom() < emoji.top(), "{name:?} over {emoji:?}");
    root.update_in(cx, |root, window, cx| {
        assert!(
            root.focus(REACTION_NAME, cx).is_focused(window),
            "its name is typed first"
        );
    });
}

/// ci-fix's conversation at the post p1, done, of its session r1 that ran on `model`.
fn at_the_post(root: &Entity<Root>, cx: &mut VisualTestContext, model: &str, cvp: Value) {
    root.update(cx, |root, cx| {
        let live = live(root);
        live.detail
            .as_mut()
            .expect("the conversation is open")
            .transcript_mut()
            .turns = Some(vec![turn(0, T - HOUR)]);
        live.reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")));
        let sessions = &mut live.machines.list[0].sessions;
        sessions.retain(|s| s.session_id != "r1");
        let session = json!({"sessionId": "r1", "cwd": "/repo", "status": "idle", "managed": true, "model": model,
            "cvp": cvp});
        sessions.push(serde_json::from_value(session).unwrap());
        root.go_page(1, cx);
    });
    redraw(root, cx);
}

// 6-28 (gasho-web's `modelLabel` and `cvpModelName`): the card of a post says its session's model as a reply's card does.
#[gpui::test]
fn the_card_of_a_post_names_its_model_as_a_reply_s_card(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    at_the_post(&root, cx, "Sonnet 5.5 (default)", Value::Null);
    assert!(at(cx, "post-model-Sonnet 5.5").is_some());
    let cvp = json!({"enabled": true, "source": "account"});
    at_the_post(&root, cx, "Sonnet 5.5 (default)", cvp);
    assert!(at(cx, "post-model-Sonnet 5.5 CVP").is_some());
}

// 6-29 (gasho-web's `AIResponseActions`): the copy button of a post's card shows ✓ once pressed, for a while.
#[gpui::test]
fn the_copy_button_of_a_post_shows_it_copied(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    at_the_post(&root, cx, "Sonnet 5.5", Value::Null);
    assert!(at(cx, "post-copied").is_none());
    click(&root, cx, "post-copy");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("CI を直しました。"));
    assert!(at(cx, "post-copied").is_some(), "✓");
    cx.executor().advance_clock(COPIED_FOR + Duration::from_millis(10));
    redraw(&root, cx);
    assert!(at(cx, "post-copied").is_none(), "as it was");
}

// 6-30 (gasho-web's `PagePost`, `postTurn`): a post's tick and its row in the list are headed 「{名前} が動いた」, with
// 「出来事：…」 under it, whatever its session replied.
#[gpui::test]
fn a_post_is_headed_by_what_ran_and_its_event(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    at_the_post(&root, cx, "Sonnet 5.5", Value::Null);
    root.update(cx, |root, _| {
        let pages = live(root).pages().expect("its pages");
        let post = &pages.turns[1];
        assert_eq!(turns::heading_of(post), "ci-fix が動いた");
        let event = event_text(&run("p1", T, None).event, 0);
        assert_eq!(post.prompt, format!("出来事：{event}"));
        assert_eq!(
            turns::listed(&pages.turns, "ci-fix が動いた"),
            [1],
            "found by it in the list"
        );
    });
}

/// The records asked for, each answered: ones of the working server whose runs `runs` has, else 「読めません」.
fn answer_records(root: &Entity<Root>, cx: &mut VisualTestContext, wires: &[Value], runs: &[(&str, Value)]) {
    for wire in wires {
        let read = runs.iter().find(|(machine, _)| wire["machine"] == *machine);
        let result = match read {
            Some((_, runs)) => json!({"ok": true, "automationRuns": runs}),
            None => json!({"ok": false, "error": "読めません"}),
        };
        answer(root, cx, wire, result);
    }
}

// 6-31 (gasho-web's `RunsPane`): the rows read show without waiting for the other working servers, and each working
// server whose records could not be read says why under its own name.
#[gpui::test]
fn the_records_read_show_at_once_and_each_working_server_not_read_says_why(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Home);
    and_working_servers(&root, cx, &[("m2", "mini"), ("m3", "lab")]);
    let sent = root.update(cx, |root, cx| {
        let sent = connect(root, "automation.runs", cx);
        root.open_reaction_runs(cx);
        sent
    });
    let wires: Vec<Value> = (0..3).map(|_| sent().expect("automation.runs")).collect();
    redraw(&root, cx);
    assert!(at(cx, "records-reading").is_some(), "nothing to show yet");

    let one =
        json!([{"id": "p1", "automationId": "a1", "name": "ci-fix", "at": T, "event": {"kind": "manual", "at": T}}]);
    answer_records(&root, cx, &wires[..1], &[("m1", one)]);
    assert!(
        at(cx, "automation-name-m1-p1").is_some(),
        "the others are not waited for"
    );
    assert!(at(cx, "records-reading").is_none());

    answer_records(&root, cx, &wires[1..], &[]);
    for error in ["records-error-mini：読めません", "records-error-lab：読めません"] {
        assert!(at(cx, error).is_some(), "{error}");
    }
    assert!(at(cx, "automation-name-m1-p1").is_some(), "the rows read stay");

    // What the Gasho server tells next asks for nothing again; the screen opened anew asks for those not read.
    root.update(cx, |root, cx| root.sync_reactions(cx));
    assert_eq!(sent(), None);
    root.update(cx, |root, cx| {
        root.go(Route::Home, cx);
        root.open_reaction_runs(cx);
    });
    let again: Vec<Value> = std::iter::from_fn(&sent).collect();
    let mut machines: Vec<&str> = again.iter().filter_map(|wire| wire["machine"].as_str()).collect();
    machines.sort_unstable();
    assert_eq!(machines, ["m2", "m3"]);
    answer_records(&root, cx, &again, &[("m2", json!([])), ("m3", json!([]))]);
    assert!(at(cx, "records-error-mini：読めません").is_none(), "read now");
}

// 6-32 (gasho-web's `r.automation?.name ?? r.name`): the records of a Reaction renamed since are found and sorted by the
// name it has now, as they show it.
#[gpui::test]
fn the_records_are_found_and_sorted_by_the_name_a_reaction_has_now(app: &mut TestAppContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, cx| {
        let live = live(root);
        // By the names they had as they ran, ci-fix comes before epic-review; ci-fix is called zebra now.
        live.machines.list[0].automations.as_mut().unwrap()[0].name = "zebra".into();
        let mut other = run("p2", T + HOUR, Some("見ました。"));
        (other.automation_id, other.name) = ("a2".into(), "epic-review".into());
        live.reaction_records
            .told("m1", run("p1", T, Some("CI を直しました。")));
        live.reaction_records.told("m1", other);
        root.open_reaction_runs(cx);
        root.automations
            .update(cx, |automations, _| automations.page.change_sort(Column::Name));
    });
    redraw(&root, cx);
    let (zebra, epic) = ("automation-name-m1-p1", "automation-name-m1-p2");
    let rows = [epic, zebra].map(|row| at(cx, row).expect("its row").top());
    assert!(rows[0] < rows[1], "epic-review, then zebra: {rows:?}");

    let search = at(cx, "records-search").expect("the search box").center();
    cx.simulate_click(point(search.x + px(20.), search.y), Modifiers::none());
    cx.simulate_input("zebra");
    redraw(&root, cx);
    assert!(at(cx, zebra).is_some(), "found by its name now");
    assert!(at(cx, epic).is_none());
}
