// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What opens in the view of a plugin's settings where that is: in the plugin's detail, over the screen
//! (4rtofl/Gasho.GPUI#851 (5) and (6)).

use super::super::super::dialogs::Dialog;
use super::super::opening_tests::{dialog, go_around, goes_down, in_dialog, keys, popover, popovers, shortcut};
use super::super::part_tests::{event, text};
use super::super::typing_tests::{button, of, row, wait};
use super::asks::next_of;
use super::pages::{go, kanban, page, render, view_of, with};
use super::*;

/// The detail of the plugin kanban opens, with the view of its settings in it, which shows `shown`.
fn in_detail(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    root.update(cx, |root, cx| {
        root.open_dialog(Dialog::PluginDetail("kanban".into()), cx);
    });
    redraw(root, cx);
    let wire = render(sent);
    assert_eq!(wire["view"]["slot"], "settings");
    draws(root, &wire, shown, cx);
    redraw(root, cx);
    redraw(root, cx);
    view_of(root, &wire, cx)
}

fn detail_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| {
        matches!(root.live_mut().unwrap().dialog(cx), Some(Dialog::PluginDetail(_)))
    })
}

/// A press beside a popover closes that alone, and so does Esc; the next Esc closes the detail.
#[gpui::test]
fn a_popover_closes_before_the_detail_it_is_in(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, Route::Plugins, cx);
    let tree = || {
        of(&[
            button("do", json!({})),
            popover("more", &[0], json!({})),
            button("other", json!({})),
            row(&[2, 1]),
        ])
    };
    let view = in_detail(&root, &sent, tree(), cx);
    let more = control(&view, "popover", "more", cx);
    click(&root, more, cx);
    assert_eq!(popovers(&view, cx), 1);
    let other = control(&view, "button", "other", cx);
    click(&root, other, cx);
    assert!(popovers(&view, cx) == 0 && detail_open(&root, cx), "a press beside it");
    assert_eq!(event(&root, &sent, cx).0, "other");
    draws(&root, &render(&sent), tree(), cx);
    redraw(&root, cx);

    let more = control(&view, "popover", "more", cx);
    click(&root, more, cx);
    assert_eq!(popovers(&view, cx), 1);
    keys(&root, "escape", cx);
    assert!(popovers(&view, cx) == 0 && detail_open(&root, cx), "Esc in it");
    keys(&root, "escape", cx);
    assert!(!detail_open(&root, cx));
}

/// A dialog is over the detail, and stays under what one of its buttons asks and after the answer; the detail stays as the
/// dialog closes.
#[test]
fn a_dialog_stays_over_the_detail_as_its_button_asks() {
    let (seen, mut app) = written();
    let (root, cx, sent) = with(&mut app, json!([kanban()]));
    go(&root, Route::Plugins, cx);
    let tree = of(&[
        text("t", "中身"),
        button("do", json!({"confirm": {"text": "本当にしますか？"}})),
        dialog("聞く", &[0], &[1], json!({"onClose": "close"})),
        row(&[2]),
    ]);
    let view = in_detail(&root, &sent, tree.clone(), cx);
    let shows =
        |cx: &mut VisualTestContext| root.update(cx, |root, _| root.live_mut().unwrap().plugin_views.dialog_open());
    assert!(seen.drew("聞く") && in_dialog(&view, cx));
    wait(&root, 500, cx);
    for (answer, does) in [("escape", false), ("tab enter", true)] {
        seen.clear();
        let act = control(&view, "button", "do", cx);
        click(&root, act, cx);
        redraw(&root, cx);
        assert!(seen.drew("本当にしますか？"));
        assert!(shows(cx), "the dialog stays under the question");
        assert_eq!(sent(), None);
        wait(&root, 500, cx);
        cx.simulate_keystrokes(answer);
        redraw(&root, cx);
        assert!(shows(cx) && detail_open(&root, cx), "{answer}");
        assert!(in_dialog(&view, cx), "the keys are in it again: {answer}");
        if does {
            assert_eq!(event(&root, &sent, cx).0, "do");
            draws(&root, &render(&sent), tree.clone(), cx);
            redraw(&root, cx);
        }
        assert_eq!(sent(), None);
    }

    keys(&root, "escape", cx);
    assert_eq!(event(&root, &sent, cx).0, "close");
    draws(&root, &render(&sent), of(&[text("t", "済み"), row(&[0])]), cx);
    redraw(&root, cx);
    assert!(!shows(cx) && detail_open(&root, cx));
    keys(&root, "escape", cx);
    assert!(!detail_open(&root, cx));
}

/// While the detail is open, the keys press the buttons of the settings alone, not those of the plugin's page behind it,
/// which they press again once it is closed.
#[gpui::test]
fn the_keys_press_the_settings_and_not_the_page_behind(app: &mut TestAppContext) {
    let (root, cx, sent) = with(app, json!([kanban()]));
    go(&root, page("kanban", "board", &[]), cx);
    let wire = render(&sent);
    let keyed = [
        button("a-behind", shortcut("a", 0)),
        button("b-behind", shortcut("b", 0)),
        row(&[0, 1]),
    ];
    draws(&root, &wire, of(&keyed), cx);
    redraw(&root, cx);
    let behind = view_of(&root, &wire, cx);
    let tree = || {
        of(&[
            button("a", shortcut("a", 0)),
            button("h", shortcut("h", 300)),
            row(&[0, 1]),
        ])
    };
    let view = in_detail(&root, &sent, tree(), cx);
    go_around(&root, &view, cx);
    keys(&root, "b", cx);
    assert_eq!(sent(), None);
    keys(&root, "a", cx);
    assert_eq!(event(&root, &sent, cx).0, "a");
    draws(&root, &render(&sent), tree(), cx);
    redraw(&root, cx);
    goes_down(&root, "h", false, cx);
    assert_eq!(sent(), None);
    wait(&root, 300, cx);
    assert_eq!(event(&root, &sent, cx).0, "h");
    draws(&root, &render(&sent), tree(), cx);
    redraw(&root, cx);

    keys(&root, "escape", cx);
    assert!(!detail_open(&root, cx));
    go_around(&root, &behind, cx);
    keys(&root, "a", cx);
    assert_eq!(next_of(&sent, "plugin.view.event")["event"]["action"], "a-behind");
}
