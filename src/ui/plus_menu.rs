// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The "＋" button at the left of the message box's toolbar and its menu (4rtofl/Gasho.Epic#849, gasho-web's
//! `PlusMenu` in `components/ui/prompt-input.tsx`): "ファイルを添付" first, then the items other features add
//! ([`Root::plus_items`]). While none adds one, the button stays the attach button, as before.
//!
//! The keys are the model list's: ↑↓ go round, Home and End go to the ends, Enter and Space choose, Esc closes it
//! back to the button, and Tab closes it and goes on. An item that cannot be chosen says why under its name.

use egpui::PromptToolButton;
use gasho_gpui::attachment;
use gasho_gpui::i18n;
use gasho_gpui::motion::Tween;
use gasho_gpui::transcript_group::is_shell_input;
use gpui::{
    App, ClickEvent, Context, Hsla, SharedString, Transformation, Window, div, percentage, prelude::*, px, relative,
};

use super::anchored_list::{AnchoredList, Side};
use super::anim::{Listeners, TransitionExt as _};
use super::composer::tool_colors;
use super::icons::icon;
use super::pickers::{Keys, menu_description, menu_item, menu_name};
use super::theme::*;
use super::toolbar_keys::Stop;
use super::{Popover, Root, Route, Screen, reactions};

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    /// The part of a turn "＋" was last drawn turned by.
    static TURNED: std::cell::Cell<f32> = const { std::cell::Cell::new(0.) };
}

/// Why no file is attached to a shell command.
pub(super) const NO_FILES_IN_SHELL: &str = "composer-attach-not-to-shell";

/// What choosing an item does.
pub(super) type Run = fn(&mut Root, &mut Window, &mut Context<Root>);

/// An item of the menu.
#[derive(Clone)]
pub(super) struct PlusItem {
    /// Its row's debug selector is `plus-<id>`.
    pub(super) id: &'static str,
    pub(super) label: SharedString,
    /// The name of its icon ([`icon`]).
    pub(super) icon: &'static str,
    /// Why it cannot be chosen now, shown under its name. None while it can.
    pub(super) disabled: Option<SharedString>,
    pub(super) run: Run,
}

/// The menu's rows: "ファイルを添付" first where the session takes files (with why it cannot be chosen: a shell
/// command, or as many files as can be sent), then `added`.
pub(super) fn rows(allow_attachments: bool, shell: bool, attachments: usize, added: &[PlusItem]) -> Vec<PlusItem> {
    let attach = allow_attachments.then(|| PlusItem {
        id: "attach",
        label: i18n::text("composer-attach").into(),
        icon: "paperclip",
        disabled: if shell {
            Some(i18n::text(NO_FILES_IN_SHELL).into())
        } else if attachments >= attachment::MAX_FILES {
            Some(attachment::too_many_files().into())
        } else {
            None
        },
        run: |root, _, cx| root.pick_attachments(cx),
    });
    attach.into_iter().chain(added.iter().cloned()).collect()
}

/// The "＋" button, 36px square as the attach button whose place it takes, and its menu by it while `open`.
pub(super) fn render(
    rows: Vec<PlusItem>,
    enabled: bool,
    open: bool,
    keys: Keys<'_>,
    on: &Listeners<Root>,
) -> impl IntoElement + use<> {
    div()
        .relative()
        .flex_none()
        .child(
            div()
                .id("plus-menu-tip")
                .flex_none()
                .tooltip(super::tooltip::text(i18n::text("composer-plus-tip")))
                .child(
                    PromptToolButton::new("plus-menu-button")
                        .disabled(!enabled)
                        .lit(open)
                        .focus_handle(&keys.focus.attach)
                        .on_click(
                            on.listener(|this: &mut Root, event: &ClickEvent, window: &mut Window, cx| {
                                // Enter and Space are the window's keys ([`Root::toolbar_key`]).
                                if !event.is_keyboard() {
                                    this.toggle_list(Popover::Plus, false, window, cx)
                                }
                            }),
                        )
                        .colors(tool_colors)
                        .metrics(|m| {
                            m.height = px(36.);
                            m.width = Some(px(36.));
                            m.radius = Some(px(12.));
                            m.press_scale = Some(0.94);
                        })
                        .selectors(|s| s.button = Some("plus-menu-button".into()))
                        .content(move |state| vec![plus(open, 18. * state.scale, state.ink).into_any_element()]),
                ),
        )
        .when(open, |b| b.child(menu(rows, keys, on)))
}

/// The button's "＋", an eighth of a turn round while the menu is open (`rotate-45`, `duration-200`).
fn plus(open: bool, size: f32, ink: Hsla) -> impl IntoElement {
    icon("plus", size, ink).with_transition(
        "plus-turn",
        if open { 0.125 } else { 0. },
        Tween::TRANSITION.lasting(200),
        |icon, turned| {
            #[cfg(all(test, target_os = "linux"))]
            TURNED.set(turned);
            icon.with_transformation(Transformation::rotate(percentage(turned)))
        },
    )
}

/// The menu, 280px wide inside its border.
fn menu(rows: Vec<PlusItem>, keys: Keys<'_>, on: &Listeners<Root>) -> impl IntoElement + use<> {
    let rows = rows
        .into_iter()
        .enumerate()
        .map(|(i, item)| row(item, i, keys.active == Some(i), on).into_any_element())
        .collect();
    AnchoredList::new("plus-menu", Side::Roomier, 280. + 2., keys.scroll, rows)
        .on_mouse_down_out(on.listener(|this: &mut Root, _, _, cx| this.dismiss_popover(cx)))
}

/// The `at`th row (`min-h-[44px] gap-3 px-3`): its icon, 18px, and name, dimmed with why under them while it cannot be
/// chosen.
fn row(item: PlusItem, at: usize, lit: bool, on: &Listeners<Root>) -> gpui::Stateful<gpui::Div> {
    let id = item.id;
    let can = item.disabled.is_none();
    menu_item((id, at), lit, on)
        .debug_selector(move || format!("plus-{id}"))
        .min_h(px(44.))
        .gap_3()
        .px_3()
        .text_size(px(13.5))
        .line_height(relative(1.5))
        .when(can, |b| b.cursor_pointer())
        .child(
            div()
                .debug_selector(move || format!("plus-{id}-icon"))
                .flex_none()
                .size(px(18.))
                .when(!can, |b| b.opacity(0.4))
                .child(icon(item.icon, 18., SUBTLE_FG())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .when(!can, |b| b.opacity(0.4))
                        .child(menu_name(item.label.to_string())),
                )
                .children(item.disabled.map(menu_description)),
        )
        .when(can, |b| {
            b.on_click(
                on.listener(move |this: &mut Root, _: &ClickEvent, window: &mut Window, cx| {
                    this.choose_plus(at, window, cx)
                }),
            )
        })
}

impl Root {
    /// The items other features add to the open session's "＋" menu after "ファイルを添付" (Gasho Canary's trial
    /// features, [`super::trial::plus_items`]): on the session screen and in a Reaction's conversation (gasho-web's
    /// `Composer`), not in Just Chat's box. With none, the menu's place is the attach button.
    pub(super) fn plus_items(&self) -> Vec<PlusItem> {
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        let offered = match &live.route {
            Route::Session { .. } => true,
            Route::Automations => reactions::shown(live),
            _ => false,
        };
        if !offered {
            return Vec::new();
        }
        #[cfg(test)]
        if !self.plus_for_test.is_empty() {
            return self.plus_for_test.clone();
        }
        super::trial::plus_items(live)
    }

    /// The rows of the open session's "＋" menu, as drawn: none while it shows the attach button.
    pub(super) fn plus_rows(&self, cx: &App) -> Vec<PlusItem> {
        let added = self.plus_items();
        if added.is_empty() {
            return added;
        }
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        let (Some((machine, session)), Some(detail)) = (live.open_session(), live.detail.as_ref()) else {
            return Vec::new();
        };
        let shell = session.allows_shell(machine) && is_shell_input(self.message_box(cx).read(cx).text());
        rows(
            attachment::allows_attachments(machine, session),
            shell,
            detail.attachments.len(),
            &added,
        )
    }

    /// Chooses the `at`th row of the "＋" menu, which closes, the focus going back to its button.
    pub(super) fn choose_plus(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.plus_rows(cx).into_iter().nth(at) else {
            return;
        };
        if item.disabled.is_some() {
            return;
        }
        self.close_popover(cx);
        window.focus(&self.stop_focus(Stop::Attach, cx), cx);
        (item.run)(self, window, cx);
    }

    /// The keys of the open "＋" menu: whether `key` was one.
    pub(super) fn plus_menu_key(
        &mut self,
        key: &str,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let n = self.plus_rows(cx).len();
        if n == 0 {
            return false;
        }
        let at = self.lit_list_row(cx).unwrap_or(0).min(n - 1);
        let to = match key {
            "down" => (at + 1) % n,
            "up" => (at + n - 1) % n,
            "home" => 0,
            "end" => n - 1,
            "enter" | "space" => {
                self.choose_plus(at, window, cx);
                return true;
            }
            "escape" => {
                self.close_popover(cx);
                window.focus(&self.stop_focus(Stop::Attach, cx), cx);
                return true;
            }
            "tab" => {
                self.close_popover(cx);
                self.tab_from_stop(Stop::Attach, shift, window, cx);
                return true;
            }
            _ => return false,
        };
        self.light_list_row(Some(to), cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &'static str) -> PlusItem {
        PlusItem {
            id,
            label: id.into(),
            icon: "plus",
            disabled: None,
            run: |_, _, _| {},
        }
    }

    fn ids(rows: &[PlusItem]) -> Vec<&'static str> {
        rows.iter().map(|r| r.id).collect()
    }

    #[test]
    fn the_attach_item_comes_first_then_the_items_added_in_their_order() {
        let rows = rows(true, false, 0, &[item("schedule"), item("account")]);
        assert_eq!(ids(&rows), ["attach", "schedule", "account"]);
        assert_eq!(rows[0].label.as_ref(), "ファイルを添付");
        assert!(rows[0].disabled.is_none());
    }

    #[test]
    fn the_attach_item_says_why_it_cannot_be_chosen() {
        let shell = rows(true, true, 0, &[item("schedule")]);
        assert_eq!(shell[0].disabled.as_deref(), Some("シェルのコマンドには添付できません"));
        let full = rows(true, false, attachment::MAX_FILES, &[item("schedule")]);
        assert_eq!(
            full[0].disabled.as_deref(),
            Some(format!("添付できるファイルは {} 個までです", attachment::MAX_FILES).as_str())
        );
    }

    #[test]
    fn a_box_that_takes_no_files_lists_only_the_items_added() {
        assert_eq!(ids(&rows(false, false, 0, &[item("schedule")])), ["schedule"]);
    }
}

/// gasho-web's `PlusMenu` in the session screen's box: in the attach button's place once an item is added.
#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use std::cell::Cell;
    use std::time::Duration;

    use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, size};
    use serde_json::json;

    use super::super::INPUT;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    thread_local! {
        /// How many times an item of the tests was chosen.
        static CHOSEN: Cell<usize> = const { Cell::new(0) };
    }

    fn chosen() -> usize {
        CHOSEN.with(Cell::get)
    }

    fn item(id: &'static str, label: &'static str, disabled: Option<&'static str>) -> PlusItem {
        PlusItem {
            id,
            label: label.into(),
            icon: "send",
            disabled: disabled.map(Into::into),
            run: |_, _, _| CHOSEN.with(|c| c.set(c.get() + 1)),
        }
    }

    /// A window 1200px wide on a session that takes files, with `items` added to the menu.
    fn window(app: &mut TestAppContext, items: Vec<PlusItem>) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                    "features": ["model", "effort", "files"],
                    "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
                }))
                .expect("a machine"),
            ]
            .into();
            live.follow_open_session();
            root.plus_for_test = items;
            root
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        cx.run_until_parked();
        (root, cx)
    }

    /// Where `selector` is drawn, once what moves has come to rest.
    fn bounds(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        cx.debug_bounds(selector)
    }

    fn click(at: Bounds<Pixels>, cx: &mut VisualTestContext) {
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    fn active(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
        root.read_with(cx, |root, cx| root.lit_list_row(cx))
    }

    fn button_focused(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| root.read(cx).composer.read(cx).toolbar_focus.attach.is_focused(window))
    }

    #[test]
    fn without_items_the_attach_button_stays_and_there_is_no_plus() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, Vec::new());
        assert!(bounds(&root, "attach-files", cx).is_some());
        assert!(cx.debug_bounds("plus-menu-button").is_none());
    }

    // ＋ takes the attach button's place, 36px square; its menu opens 8px over it, 280px wide inside its border, with
    // ファイルを添付 first and the items after it; choosing one runs it and closes the menu.
    #[test]
    fn with_items_plus_opens_the_attach_item_and_then_theirs() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![item("schedule", "メッセージを予約", None)]);
        let plus = bounds(&root, "plus-menu-button", cx).expect("＋ is drawn");
        assert!(cx.debug_bounds("attach-files").is_none());
        assert_eq!((plus.size.width, plus.size.height), (px(36.), px(36.)));

        click(plus, cx);
        let menu = bounds(&root, "plus-menu", cx).expect("the menu is open");
        assert_eq!(menu.size.width, px(282.));
        assert_eq!((menu.left(), menu.bottom()), (plus.left(), plus.top() - px(8.)));
        let attach = cx.debug_bounds("plus-attach").expect("ファイルを添付 is in the menu");
        let schedule = cx.debug_bounds("plus-schedule").expect("the item added is in the menu");
        assert!(schedule.top() >= attach.bottom());

        let before = chosen();
        click(schedule, cx);
        assert_eq!(chosen(), before + 1);
        assert!(bounds(&root, "plus-menu", cx).is_none());
    }

    // `PlusMenu`: its rows are `min-h-[44px]`, their icons `size-[18px]`.
    #[test]
    fn its_rows_are_44_px_high_with_icons_of_18_px() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![item("schedule", "メッセージを予約", None)]);
        let plus = bounds(&root, "plus-menu-button", cx).expect("＋ is drawn");
        click(plus, cx);
        for (row, icon) in [
            ("plus-attach", "plus-attach-icon"),
            ("plus-schedule", "plus-schedule-icon"),
        ] {
            let row = bounds(&root, row, cx).expect("the item is in the menu");
            assert_eq!(row.size.height, px(44.));
            let icon = cx.debug_bounds(icon).expect("its icon is drawn");
            assert_eq!(icon.size, size(px(18.), px(18.)));
            assert_eq!(icon.left(), row.left() + px(12.));
        }
    }

    // `transition-transform duration-200` and `rotate-45` of ＋ while its menu is open.
    #[test]
    fn plus_turns_an_eighth_as_its_menu_opens_and_back_as_it_closes() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![item("schedule", "メッセージを予約", None)]);
        let turned_after = |ms: u64, cx: &mut VisualTestContext| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            TURNED.get()
        };
        assert_eq!(turned_after(0, cx), 0.);
        let plus = cx.debug_bounds("plus-menu-button").expect("＋ is drawn");
        click(plus, cx);
        let on_its_way = turned_after(100, cx);
        assert!(on_its_way > 0. && on_its_way < 0.125, "{on_its_way}");
        assert_eq!(turned_after(100, cx), 0.125);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        let on_its_way = turned_after(100, cx);
        assert!(on_its_way > 0. && on_its_way < 0.125, "{on_its_way}");
        assert_eq!(turned_after(100, cx), 0.);
    }

    // The smallest window is 480px high: the menu is no higher than its room, and the keys bring its rows into it.
    #[test]
    fn a_menu_longer_than_its_room_is_scrolled_by_the_keys() {
        let ids = ["i0", "i1", "i2", "i3", "i4", "i5", "i6", "i7", "i8"];
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, ids.map(|id| item(id, "項目", None)).into());
        cx.simulate_resize(size(px(1200.), px(480.)));
        let plus = bounds(&root, "plus-menu-button", cx).expect("＋ is drawn");
        click(plus, cx);
        let menu = bounds(&root, "plus-menu", cx).expect("the menu is open");
        assert!(menu.top() >= px(8.) && menu.size.height <= px(360.), "{menu:?}");
        let last = cx.debug_bounds("plus-i8").expect("the last row is laid out");
        assert!(last.bottom() > menu.bottom(), "{last:?} in {menu:?}");
        cx.simulate_keystrokes("end");
        let last = bounds(&root, "plus-i8", cx).expect("the last row is drawn");
        assert!(last.bottom() <= menu.bottom(), "{last:?} in {menu:?}");
    }

    // On a chat's box and on the automations' page (no Reaction's conversation), no item is added.
    #[test]
    fn the_items_are_the_session_screen_s_and_not_a_chat_s() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![item("schedule", "メッセージを予約", None)]);
        let mut items_on = |route: Route| {
            root.update(cx, |root, _| {
                if let Screen::Connected(live) = &mut root.screen {
                    live.route = route;
                }
                root.plus_items().len()
            })
        };
        assert_eq!(items_on(Route::JustChat), 0);
        assert_eq!(items_on(Route::Automations), 0);
    }

    #[test]
    fn an_item_that_cannot_be_chosen_does_nothing_and_the_menu_stays() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(
            &mut app,
            vec![item(
                "schedule",
                "メッセージを予約",
                Some("この gasho-daemon は予約できません"),
            )],
        );
        let plus = bounds(&root, "plus-menu-button", cx).expect("＋ is drawn");
        click(plus, cx);
        let schedule = bounds(&root, "plus-schedule", cx).expect("the item is in the menu");
        let before = chosen();
        click(schedule, cx);
        assert_eq!(chosen(), before);
        assert!(bounds(&root, "plus-menu", cx).is_some());
    }

    // As it was before 4rtofl/Gasho.Epic#1847, which leaves this menu alone.
    #[test]
    fn an_item_chosen_with_the_pointer_leaves_no_ring_on_plus_with_or_without_typing() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![item("schedule", "メッセージを予約", None)]);
        for typed in [false, true] {
            if typed {
                cx.update(|window, cx| window.focus(&root.read(cx).focus(INPUT, cx), cx));
                cx.run_until_parked();
                cx.simulate_keystrokes("x");
            }
            let plus = bounds(&root, "plus-menu-button", cx).expect("＋ is drawn");
            click(plus, cx);
            let schedule = bounds(&root, "plus-schedule", cx).expect("the item is in the menu");
            click(schedule, cx);
            assert!(button_focused(&root, cx));
            let ringed = cx.update(|window, cx| {
                egpui::focus::is_focus_visible(&root.read(cx).composer.read(cx).toolbar_focus.attach, window, cx)
            });
            assert!(!ringed, "typed: {typed}");
        }
    }

    // Tab from the box comes to ＋; Enter opens the menu on its first item, ↓ goes to the next (round to the first
    // after the last), Enter chooses it, and Esc closes the menu back to ＋.
    #[test]
    fn the_keys_open_the_menu_and_move_through_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, vec![item("schedule", "メッセージを予約", None)]);
        bounds(&root, "plus-menu-button", cx).expect("＋ is drawn");
        cx.update(|window, cx| {
            let attach = root.read(cx).composer.read(cx).toolbar_focus.attach.clone();
            window.focus(&attach, cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        assert!(bounds(&root, "plus-menu", cx).is_some());
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("down down");
        assert_eq!(active(&root, cx), Some(0));
        cx.simulate_keystrokes("down");
        assert_eq!(active(&root, cx), Some(1));
        let before = chosen();
        cx.simulate_keystrokes("enter");
        assert_eq!(chosen(), before + 1);
        assert!(bounds(&root, "plus-menu", cx).is_none());
        assert!(button_focused(&root, cx));

        cx.simulate_keystrokes("down");
        assert!(bounds(&root, "plus-menu", cx).is_some());
        cx.simulate_keystrokes("escape");
        assert!(bounds(&root, "plus-menu", cx).is_none());
        assert!(button_focused(&root, cx));
        assert_eq!(chosen(), before + 1);
    }
}
