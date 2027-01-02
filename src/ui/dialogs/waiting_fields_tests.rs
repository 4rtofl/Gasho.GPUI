// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The fields of what is sent while its answer is waited for (4rtofl/Gasho.Epic#1221): nothing is typed in them, a
//! click gives them no focus, and they are faded; refused, they hold what was written, and are typed in again. Those of
//! a session's and a device's name are with the dialogs' and the devices' own tests.

use std::time::Duration;

use gasho_gpui::motion::Tween;
use gpui::{CursorStyle, Entity, Focusable, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, size};
use serde_json::{Value, json};

use super::super::launcher::Tool;
use super::super::parts::{cursor_at, painted_boxes, window_for_test};
use super::super::sidebar::heading::tests::connect_to;
use super::super::tests::{hub_event, root_for_test};
use super::super::{
    ANSWERED_FOR, CLONE_AS, CLONE_REPO, FOLDER, FOLDER_NAME, INPUT, LAUNCH_NAME, LaunchPlacement, Route,
};
use super::*;

/// A window on the session s1 of `machines`, the first of which is m1, and what a hub is sent of `kinds`, one by one.
fn window<'a>(
    app: &'a mut TestAppContext,
    machines: Value,
    kinds: Vec<&'static str>,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let live = root.live_mut().expect("the tests' window is connected");
        live.machines.list = serde_json::from_value(machines).expect("the working servers");
        live.follow_open_session();
        root
    });
    let sent = root.update(cx, |root, cx| {
        root.sync_forms(cx);
        connect_to(root, kinds, cx)
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(1000.)));
    draw(&root, cx);
    (root, cx, sent)
}

/// Drawn, a dialog that opens come in whole: it fades in.
fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    cx.executor().advance_clock(Tween::ANIMATE_IN.duration);
    for _ in 0..2 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

/// gasho-hub's answer to `wire`.
fn reply(root: &Entity<Root>, cx: &mut VisualTestContext, wire: &Value, result: Value) {
    let event = hub_event(json!({
        "type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result
    }));
    root.update(cx, |root, cx| root.ws_event(event, cx));
    draw(root, cx);
}

fn refuse(root: &Entity<Root>, cx: &mut VisualTestContext, wire: &Value) {
    reply(root, cx, wire, json!({"ok": false, "error": "refused"}));
}

fn field_of(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize) -> Entity<TextInput> {
    root.read_with(cx, |root, cx| root.field(index, cx).clone())
}

fn write(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize, text: &str) {
    root.update(cx, |root, cx| root.set_value(index, text, cx));
}

/// How much of the ground at `at` is seen, of 255: that of the innermost box as high as a field.
fn ground(cx: &mut VisualTestContext, at: Point<Pixels>) -> u32 {
    let area = |b: &gpui::Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
    let boxes = painted_boxes(cx).into_iter().filter(|b| {
        let size = b.bounds.size;
        b.ground != 0 && size.width >= px(28.) && size.height >= px(28.) && b.bounds.contains(&at)
    });
    let innermost = boxes.min_by(|a, b| area(&a.bounds).total_cmp(&area(&b.bounds)));
    innermost.expect("a box is there").ground & 0xff
}

/// A field, and how it was drawn before it was sent.
struct Sent {
    name: &'static str,
    field: Entity<TextInput>,
    ground: u32,
}

impl Sent {
    fn new(cx: &mut VisualTestContext, name: &'static str, field: Entity<TextInput>) -> Self {
        let at = Self::place(cx, name, &field);
        let ground = ground(cx, at);
        Self { name, field, ground }
    }

    /// Where its text is.
    fn place(cx: &mut VisualTestContext, name: &str, field: &Entity<TextInput>) -> Point<Pixels> {
        let painted = field.read_with(cx, |field, _| field.painted().map(|(at, ..)| at));
        painted.unwrap_or_else(|| panic!("{name} is drawn")) + point(px(2.), px(2.))
    }

    fn text(&self, cx: &mut VisualTestContext) -> String {
        self.field.read_with(cx, |field, _| field.text().to_owned())
    }

    fn focused(&self, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| self.field.focus_handle(cx).is_focused(window))
    }

    fn click(&self, cx: &mut VisualTestContext) {
        let at = Self::place(cx, self.name, &self.field);
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    }

    /// Seen, but not to be typed in: what is written stays.
    fn waits(&self, cx: &mut VisualTestContext, why: &str) {
        let name = self.name;
        let written = self.text(cx);
        cx.simulate_input("7");
        self.click(cx);
        cx.simulate_input("7");
        cx.run_until_parked();
        assert_eq!(self.text(cx), written, "{name}, {why}: nothing is typed in it");
        let at = Self::place(cx, name, &self.field);
        assert_eq!(cursor_at(cx, at), CursorStyle::Arrow, "{name}, {why}");
        let faded = (self.ground as f32 * 0.6).round() as u32;
        assert!(ground(cx, at).abs_diff(faded) <= 1, "{name}, {why}: faded");
    }

    /// It holds `written`, and is typed in as before it was sent.
    fn typed_again(&self, cx: &mut VisualTestContext, written: &str) {
        let name = self.name;
        assert_eq!(self.text(cx), written, "{name}: what was written stays");
        let at = Self::place(cx, name, &self.field);
        assert_eq!(cursor_at(cx, at), CursorStyle::IBeam, "{name}");
        assert_eq!(ground(cx, at), self.ground, "{name}: no longer faded");
        self.click(cx);
        assert!(self.focused(cx), "{name}: a click gives it the focus");
        cx.simulate_input("7");
        cx.run_until_parked();
        assert_eq!(self.text(cx).len(), written.len() + 1, "{name}: typed in");
        self.field.update(cx, |field, cx| field.set_text(written, cx));
        cx.run_until_parked();
    }
}

/// Whether Tab comes to `stop` of the dialog, or of the launch form.
fn tab_comes(root: &Entity<Root>, cx: &mut VisualTestContext, stop: Stop) -> bool {
    root.read_with(cx, |root, cx| {
        let stops = root.dialog_stops(cx).expect("a dialog or a form is open");
        stops.contains(&(stop, true))
    })
}

fn worktrees() -> Value {
    json!([{
        "id": "m1", "name": "box", "connected": true, "worktreeNames": {"/repo": "feat-a"},
        "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
    }])
}

#[gpui::test]
fn the_name_of_a_worktree_takes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, worktrees(), vec!["worktree.name"]);
    let key = worktree::key("m1", "/repo");
    root.update_in(cx, |root, window, cx| root.open_worktree_name(&key, window, cx));
    write(&root, cx, WORKTREE_NAME, "調べもの");
    draw(&root, cx);
    let field = field_of(&root, cx, WORKTREE_NAME);
    let name = Sent::new(cx, "the name", field);
    root.update(cx, |root, cx| root.save_worktree_name(false, cx));
    let wire = sent().expect("worktree.name");
    draw(&root, cx);
    name.waits(cx, "sent");
    assert!(!name.focused(cx), "it lets the focus go");
    assert!(!tab_comes(&root, cx, Stop::Field(WORKTREE_NAME)));

    refuse(&root, cx, &wire);
    assert!(tab_comes(&root, cx, Stop::Field(WORKTREE_NAME)));
    name.typed_again(cx, "調べもの");
}

#[gpui::test]
fn the_names_of_worktrees_changed_together_take_nothing_while_they_are_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app, worktrees(), vec!["worktree.name"]);
    let key = worktree::key("m1", "/repo");
    root.update(cx, |root, cx| assert!(root.open_worktree_names(vec![key], cx)));
    let written = [(NAMES_SEARCH, "feat-"), (NAMES_REPLACE, "fix-")];
    for (index, text) in written {
        write(&root, cx, index, text);
    }
    draw(&root, cx);
    let fields = written.map(|(index, text)| {
        let field = field_of(&root, cx, index);
        (index, Sent::new(cx, text, field))
    });
    root.update(cx, |root, cx| root.rename_worktrees(cx));
    let wire = sent().expect("worktree.name");
    draw(&root, cx);
    for (index, field) in &fields {
        field.waits(cx, "sent");
        assert!(!field.focused(cx), "it lets the focus go");
        assert!(!tab_comes(&root, cx, Stop::Field(*index)));
    }

    refuse(&root, cx, &wire);
    for ((index, field), (_, text)) in fields.iter().zip(written) {
        assert!(tab_comes(&root, cx, Stop::Field(*index)));
        field.typed_again(cx, text);
    }
}

// The name, the emoji and the working server of a Reaction: Gasho Canary's.
#[cfg(feature = "canary")]
#[gpui::test]
fn a_reaction_changes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let machines = json!([
        {"id": "m1", "name": "box1", "connected": true, "canReactions": true, "automations": []},
        {"id": "m2", "name": "box2", "connected": true, "canReactions": true, "automations": []}
    ]);
    let (root, cx, sent) = window(app, machines, vec!["automation.create"]);
    root.update_in(cx, |root, window, cx| root.open_reaction_dialog(None, window, cx));
    write(&root, cx, REACTION_NAME, "ci-fix");
    draw(&root, cx);
    let center = |cx: &mut VisualTestContext, name: &'static str| {
        let drawn = cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"));
        drawn.center()
    };
    // The one picked has a ground.
    let picked = center(cx, "reaction-emoji-none");
    let emoji_ground = ground(cx, picked);
    let other = center(cx, "reaction-emoji-3");
    let server = center(cx, "reaction-server-field");
    let emoji = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| match &root.overlay.read(cx).dialog {
            Some(Dialog::Reaction(d)) => d.emoji.clone(),
            _ => panic!("the dialog is open"),
        })
    };
    let field = field_of(&root, cx, REACTION_NAME);
    let name = Sent::new(cx, "the name", field);
    root.update(cx, |root, cx| root.send_reaction_dialog(cx));
    let wire = sent().expect("automation.create");
    draw(&root, cx);
    name.waits(cx, "sent");
    assert!(!name.focused(cx), "it lets the focus go");
    assert!(!tab_comes(&root, cx, Stop::Field(REACTION_NAME)));
    cx.simulate_click(other, Modifiers::none());
    draw(&root, cx);
    assert_eq!(emoji(cx), None, "no emoji is picked");
    assert_eq!(cursor_at(cx, other), CursorStyle::Arrow);
    let faded = (emoji_ground as f32 * 0.6).round() as u32;
    assert!(ground(cx, picked).abs_diff(faded) <= 1, "the emoji are faded");
    cx.simulate_click(server, Modifiers::none());
    draw(&root, cx);
    assert!(cx.debug_bounds("reaction-server-list").is_none(), "no other server");

    refuse(&root, cx, &wire);
    assert!(tab_comes(&root, cx, Stop::Field(REACTION_NAME)));
    name.typed_again(cx, "ci-fix");
    assert_eq!(ground(cx, picked), emoji_ground);
    cx.simulate_click(other, Modifiers::none());
    draw(&root, cx);
    assert!(emoji(cx).is_some(), "picked again");
}

#[gpui::test]
fn an_api_connection_s_form_takes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let machines = json!([{
        "id": "m1", "name": "box", "connected": true, "canManageAccounts": true, "canAddApiAccount": true,
        "accounts": {}, "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
    }]);
    let (root, cx, sent) = window(app, machines, vec!["account.api.add"]);
    root.update_in(cx, |root, window, cx| {
        root.open_account_add("m1", Provider::Api, window, cx)
    });
    let written = [
        (AddField::Name, "name", "社内"),
        (AddField::Url, "url", "https://api.example.com"),
        (AddField::Model, "model", "qwen3"),
        (AddField::Tokens, "tokens", "200000"),
        (AddField::Key, "key", "sk-test"),
    ];
    let fields = written.map(|(at, name, text)| {
        let field = root.read_with(cx, |root, cx| root.accounts.read(cx).add[at].clone());
        field.update(cx, |field, cx| field.set_text(text, cx));
        draw(&root, cx);
        Sent::new(cx, name, field)
    });
    root.update(cx, |root, cx| root.send_api_account(cx));
    let wire = sent().expect("account.api.add");
    draw(&root, cx);
    for (field, (at, ..)) in fields.iter().zip(written) {
        field.waits(cx, "sent");
        assert!(!field.focused(cx), "it lets the focus go");
        assert!(!tab_comes(&root, cx, Stop::AccountAdd(at)));
    }

    refuse(&root, cx, &wire);
    for (field, (at, _, text)) in fields.iter().zip(written) {
        assert!(tab_comes(&root, cx, Stop::AccountAdd(at)));
        field.typed_again(cx, text);
    }
}

/// What a launch form sends, by the tool open in it, with the fields it shows then.
fn launch_form(app: &mut TestAppContext, placement: LaunchPlacement, tool: Option<Tool>) {
    let machines = json!([{
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "0.11.0", "folders": ["/a"],
        "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
    }]);
    let (root, cx, sent) = window(app, machines, vec!["session.launch", "folder.create", "repo.clone"]);
    root.update(cx, |root, cx| {
        if placement == LaunchPlacement::Home {
            root.go(Route::Home, cx);
        }
        root.new_session(placement, cx);
        root.change_launcher(cx, |launcher| {
            launcher.folder = ("m1".into(), None);
            launcher.tool = tool;
        });
    });
    let mut written = vec![(LAUNCH_NAME, "調べもの"), (FOLDER, "/work")];
    match tool {
        Some(Tool::Folder) => written.push((FOLDER_NAME, "blog")),
        Some(Tool::Clone) => written.extend([(CLONE_REPO, "owner/repo"), (CLONE_AS, "blog")]),
        None => {}
    }
    for &(index, text) in &written {
        write(&root, cx, index, text);
    }
    draw(&root, cx);
    let fields: Vec<_> = (written.iter())
        .map(|&(index, text)| {
            let field = field_of(&root, cx, index);
            (index, text, Sent::new(cx, text, field))
        })
        .collect();
    root.update(cx, |root, cx| match tool {
        Some(Tool::Folder) => root.make_folder(cx),
        Some(Tool::Clone) => root.clone_in_launcher(cx),
        None => root.launch(cx),
    });
    let wire = sent().expect("sent");
    draw(&root, cx);
    for (index, _, field) in &fields {
        field.waits(cx, "sent");
        assert!(!field.focused(cx), "it lets the focus go");
        assert!(!tab_comes(&root, cx, Stop::Field(*index)));
    }

    refuse(&root, cx, &wire);
    for (index, text, field) in &fields {
        assert!(tab_comes(&root, cx, Stop::Field(*index)));
        field.typed_again(cx, text);
    }
}

#[gpui::test]
fn the_launch_form_takes_nothing_while_it_launches(app: &mut TestAppContext) {
    launch_form(app, LaunchPlacement::Modal, None);
}

#[gpui::test]
fn the_launch_form_takes_nothing_while_it_makes_a_folder(app: &mut TestAppContext) {
    launch_form(app, LaunchPlacement::Modal, Some(Tool::Folder));
}

#[gpui::test]
fn the_launch_form_takes_nothing_while_it_clones(app: &mut TestAppContext) {
    launch_form(app, LaunchPlacement::Modal, Some(Tool::Clone));
}

#[gpui::test]
fn the_home_s_launch_form_takes_nothing_while_it_launches(app: &mut TestAppContext) {
    launch_form(app, LaunchPlacement::Home, None);
}

/// The field of the card of `request`, p1, written in: it takes nothing while its answer is sent, once it was taken,
/// and while the working server is offline. It keeps the focus: the next field is the message box, where Enter would
/// send what is typed on.
fn card(app: &mut TestAppContext, request: Value, answer: fn(&mut Root, &mut Context<Root>)) {
    let machines = json!([{
        "id": "m1", "name": "box", "connected": true,
        "sessions": [{
            "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting", "permissionRequests": [request]
        }]
    }]);
    let (root, cx, sent) = window(app, machines, vec!["permission.answer"]);
    root.update_in(cx, |root, window, cx| root.open_revise("p1", window, cx));
    draw(&root, cx);
    let field = root.read_with(cx, |root, _| root.form("p1").expect("a form").fields[0].clone());
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    cx.simulate_input("ほかに");
    draw(&root, cx);
    let field = Sent::new(cx, "the card's field", field);
    let message = field_of(&root, cx, INPUT);
    let tab_stop = |cx: &mut VisualTestContext| field.field.read_with(cx, |field, cx| field.focus_handle(cx).tab_stop);
    let waits = |cx: &mut VisualTestContext, why: &str| {
        field.waits(cx, why);
        assert!(!tab_stop(cx), "{why}: Tab passes it over");
        assert_eq!(message.read_with(cx, |field, _| field.text().to_owned()), "", "{why}");
    };

    root.update(cx, answer);
    let wire = sent().expect("permission.answer");
    draw(&root, cx);
    waits(cx, "sent");
    assert!(field.focused(cx), "it keeps the focus");
    refuse(&root, cx, &wire);
    assert!(tab_stop(cx));
    field.typed_again(cx, "ほかに");

    root.update(cx, answer);
    let wire = sent().expect("permission.answer");
    reply(&root, cx, &wire, json!({"ok": true}));
    waits(cx, "taken");
    // Its request is still there: it can be answered again.
    cx.executor().advance_clock(ANSWERED_FOR + Duration::from_millis(1));
    draw(&root, cx);
    field.typed_again(cx, "ほかに");

    let connect = |cx: &mut VisualTestContext, connected: bool| {
        root.update(cx, |root, _| {
            let live = root.live_mut().expect("the tests' window is connected");
            let mut machines = live.machines.list.to_vec();
            machines[0].connected = connected;
            live.machines.list = machines.into();
        });
        draw(&root, cx);
    };
    connect(cx, false);
    waits(cx, "offline");
    connect(cx, true);
    field.typed_again(cx, "ほかに");
    // A click where nothing takes the focus leaves it; from elsewhere, one gives it none.
    connect(cx, false);
    cx.update(|window, cx| window.blur(cx));
    draw(&root, cx);
    field.click(cx);
    assert!(!field.focused(cx), "a click gives it no focus");
}

#[gpui::test]
fn a_question_s_own_answer_takes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let questions = json!([{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]);
    let request = json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions});
    card(app, request, |root, cx| root.answer_questions("p1", cx));
}

#[gpui::test]
fn what_to_change_in_a_plan_takes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let request = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"});
    card(app, request, |root, cx| root.send_back_plan("p1", cx));
}

// Gasho Canary's.
#[cfg(feature = "canary")]
#[gpui::test]
fn why_a_screen_is_refused_takes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let request = json!({
        "id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}", "summary": "DELL-PC",
        "screen": {"device": "d1", "deviceName": "DELL-PC", "level": "view"}
    });
    card(app, request, |root, cx| root.send_back_plan("p1", cx));
}

// Gasho Canary's.
#[cfg(feature = "canary")]
#[gpui::test]
fn why_a_site_is_refused_takes_nothing_while_it_is_sent(app: &mut TestAppContext) {
    let request = json!({
        "id": "p1", "toolName": "mcp__gasho__browser_open", "input": "{}", "summary": "https://docs.example.com",
        "browser": {"site": "https://docs.example.com"}
    });
    card(app, request, |root, cx| root.send_back_plan("p1", cx));
}
