// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The screens before the connection, as gasho-web's `views/pair.tsx`: checking the saved token, trying again, and
//! registering this device with a code. The server's URL, which a browser has from its address, is a line under the
//! form here, opened to change it.

use crate::ui::theme::{NEUTRAL_300, SURFACE, alpha};
use gpui::{AnyElement, Context, Entity, FontWeight, div, prelude::*, px};

use super::anim::HoverColorsExt;
use super::icons::icon;
use super::input::TextInput;
use super::tab_stops::focusable;
use super::theme::{
    BACKGROUND, DESTRUCTIVE, FOREGROUND, MONO, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_2XL, RADIUS_MD, TwText, border,
    button, quiet_button,
};
use super::{CODE, CODE_GROUPS, NAME, Root, Screen, URL};

pub fn render(root: &Root, screen: &Screen, idle: bool, cx: &Context<Root>) -> AnyElement {
    let card = div()
        .w(px(384.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .p(px(24.))
        .rounded(px(RADIUS_2XL))
        .border_1()
        .border_color(border())
        .bg(alpha(SURFACE(), 0x99));
    let error = root
        .message
        .clone()
        .map(|message| div().tw_text_sm().text_color(DESTRUCTIVE()).child(message));
    let card = match screen {
        Screen::Connecting | Screen::Connected(_) => card.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_color(MUTED_FG())
                .child(icon("refresh-cw", 16., MUTED_FG()))
                .child("gasho-hub に接続しています…"),
        ),
        Screen::Retry => card
            .child(heading(
                "refresh-cw",
                "gasho-hub に接続できません",
                "サーバーの URL を確かめて、もう一度接続してください。",
            ))
            .children(error)
            .child(field("サーバー URL", &root.inputs[URL]))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(focusable(
                        button("retry", "再接続", idle)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.retry(cx))),
                        &root.auth_stops.get("retry", cx),
                    ))
                    .child(focusable(
                        quiet_button("to-pair", "登録し直す", idle)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.back_to_pair(cx))),
                        &root.auth_stops.get("to-pair", cx),
                    )),
            ),
        Screen::Pair => {
            let ready = idle && root.pair_ready(cx);
            card.child(heading(
                "key-round",
                "この端末を登録する",
                "Gasho を使うには、登録コードでこの端末を登録します。",
            ))
            .child(field("登録コード", &root.inputs[CODE]))
            .child(field("この端末の名前", &root.inputs[NAME]))
            .when(root.show_server, |b| b.child(field("サーバー URL", &root.inputs[URL])))
            .children(error)
            .child({
                let pair = div()
                    .id("pair")
                    .w_full()
                    .py(px(8.))
                    .flex()
                    .justify_center()
                    .rounded(px(RADIUS_MD))
                    .bg(PRIMARY())
                    .text_color(PRIMARY_FG())
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .when(!ready, |b| b.opacity(0.5))
                    .hover_now(move |b| if ready { b.bg(NEUTRAL_300()) } else { b })
                    .when(ready, |b| {
                        b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.pair(cx)))
                    })
                    .child(if idle {
                        "登録する"
                    } else {
                        "登録しています…"
                    });
                // A button that cannot be pressed is not Tab's to come to, as gasho-web's `disabled`.
                if ready {
                    focusable(pair, &root.auth_stops.get("pair", cx))
                } else {
                    pair.into_any_element()
                }
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .tw_text_xs()
                    .leading_relaxed()
                    .text_color(MUTED_FG())
                    .child("登録コードは、次のどちらかで発行します。コードは10分間有効で、1回だけ使えます。")
                    .child(bullet(
                        div()
                            .flex()
                            .flex_wrap()
                            .child("Gasho サーバーで ")
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_color(alpha(FOREGROUND(), 0xcc))
                                    .child("gasho-hub pair"),
                            )
                            .child(" を実行する"),
                    ))
                    .child(bullet(div().child("登録済みの端末で、Gasho の「端末」画面を開く"))),
            )
            .when(!root.show_server, |b| {
                b.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(format!("接続先サーバー: {}", root.inputs[URL].read(cx).text())),
                        )
                        .child(focusable(
                            div()
                                .id("show-server")
                                .flex_none()
                                .text_color(FOREGROUND())
                                .cursor_pointer()
                                .hover_now(|b| b.underline())
                                .on_click(cx.listener(|this, _, window, cx| this.show_server(window, cx)))
                                .child("変更"),
                            &root.auth_stops.get("show-server", cx),
                        )),
                )
            })
        }
    };
    div()
        .size_full()
        .flex()
        .justify_center()
        .items_center()
        .p_4()
        .bg(BACKGROUND())
        .child(card)
        .into_any_element()
}

fn heading(name: &'static str, title: &'static str, text: impl Into<gpui::SharedString>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_lg()
                .font_weight(FontWeight::SEMIBOLD)
                .child(icon(name, 20., FOREGROUND()))
                .child(title),
        )
        .child(div().tw_text_sm().text_color(MUTED_FG()).child(text.into()))
}

fn field(label: &'static str, input: &Entity<TextInput>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().tw_text_xs().text_color(MUTED_FG()).child(label))
        .child(input.clone())
}

fn bullet(text: gpui::Div) -> impl IntoElement {
    div()
        .flex()
        .gap_2()
        .pl_1()
        .child(div().flex_none().child("•"))
        .child(text.flex_1().min_w_0())
}

/// The code of every box as gasho-hub takes it: a "-" between its groups (`ABCD-EF23`).
pub(super) fn dashed(code: &str) -> String {
    let (first, second) = code.split_at(CODE_GROUPS[0]);
    format!("{first}-{second}")
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{
        ClipboardItem, Entity, FocusHandle, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, prelude::*, px,
        size,
    };

    use super::super::input::TextInput;
    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::super::{CODE, CODE_GROUPS, NAME, Root, Screen, URL};
    use super::dashed;

    /// A window on the registration form, as `Root::new` makes its fields, the keys in the code.
    fn pairing(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.screen = Screen::Pair;
            root.inputs[URL] = cx.new(|cx| TextInput::new(false, "http://hub:7742", "", cx).tab_stop());
            root.inputs[NAME] = cx.new(|cx| TextInput::new(false, "", "", cx).max_len(60).tab_stop());
            root.inputs[CODE] = cx.new(|cx| TextInput::new(false, "", "", cx).boxes(&CODE_GROUPS).tab_stop());
            root
        });
        cx.update(|window, cx| {
            window.activate_window();
            // The tests' root is not told of what is typed, as `Root::new`'s is.
            root.update(cx, |root, cx| {
                for index in [URL, NAME, CODE] {
                    let input = root.inputs[index].clone();
                    cx.subscribe_in(&input, window, move |root, _, event, window, cx| {
                        root.input_event(index, event, window, cx)
                    })
                    .detach();
                }
            });
        });
        cx.simulate_resize(size(px(800.), px(700.)));
        let code = focus_of(&root, CODE, cx);
        cx.update(|window, cx| window.focus(&code, cx));
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn focus_of(root: &Entity<Root>, index: usize, cx: &mut VisualTestContext) -> FocusHandle {
        root.read_with(cx, |root, cx| root.focus(index, cx))
    }

    fn has_focus(root: &Entity<Root>, index: usize, cx: &mut VisualTestContext) -> bool {
        let focus = focus_of(root, index, cx);
        cx.update(|window, _| focus.is_focused(window))
    }

    fn code(root: &Entity<Root>, cx: &mut VisualTestContext) -> (String, usize) {
        root.read_with(cx, |root, cx| {
            let input = root.inputs[CODE].read(cx);
            (input.text().to_owned(), input.box_at())
        })
    }

    fn keys(root: &Entity<Root>, keys: &str, cx: &mut VisualTestContext) {
        cx.simulate_keystrokes(keys);
        redraw(root, cx);
    }

    // gasho-web's OtpInput: the characters of the code alone, in capitals, a box each; Backspace and the arrows move
    // among the boxes, a character typed replaces the box's, and the last box filled sends the keys to the name.
    #[gpui::test]
    fn the_code_takes_its_characters_in_capitals_a_box_each_and_goes_on_to_the_name(app: &mut TestAppContext) {
        let (root, cx) = pairing(app);
        cx.simulate_input("ab-cdi0");
        redraw(&root, cx);
        assert_eq!(code(&root, cx), ("ABCD".into(), 4), "the 5th box waits");
        keys(&root, "left left", cx);
        assert_eq!(code(&root, cx).1, 2);
        cx.simulate_input("x");
        redraw(&root, cx);
        assert_eq!(code(&root, cx), ("ABXD".into(), 3), "C replaced, on to the box of D");
        keys(&root, "backspace", cx);
        assert_eq!(code(&root, cx), ("ABX".into(), 3), "D taken out of its box");
        keys(&root, "backspace", cx);
        assert_eq!(
            code(&root, cx),
            ("AB".into(), 2),
            "the empty box goes back to the one before"
        );
        assert!(!root.read_with(cx, |root, cx| root.pair_ready(cx)));

        cx.simulate_input("cdef23");
        redraw(&root, cx);
        assert_eq!(code(&root, cx).0, "ABCDEF23");
        assert!(has_focus(&root, NAME, cx), "every box filled: on to the name");
        assert_eq!(dashed("ABCDEF23"), "ABCD-EF23");
    }

    // A paste, or the platform's autofill, fills the boxes from the first with what of it the code takes.
    #[gpui::test]
    fn a_paste_fills_the_boxes_from_the_first(app: &mut TestAppContext) {
        let (root, cx) = pairing(app);
        cx.simulate_input("zz");
        cx.write_to_clipboard(ClipboardItem::new_string("xy-zw 2345 6789".into()));
        keys(&root, "ctrl-v", cx);
        assert_eq!(
            code(&root, cx).0,
            "XYZW2345",
            "the first 8 the code takes, in place of ZZ"
        );
        assert!(has_focus(&root, NAME, cx));
    }

    // The name field (and any other) types as it did: the boxes' ways are theirs alone.
    #[gpui::test]
    fn the_name_types_as_any_field(app: &mut TestAppContext) {
        let (root, cx) = pairing(app);
        let name = focus_of(&root, NAME, cx);
        cx.update(|window, cx| window.focus(&name, cx));
        cx.simulate_input("my-desk0");
        keys(&root, "left left", cx);
        cx.simulate_input("io");
        cx.write_to_clipboard(ClipboardItem::new_string("Ab".into()));
        keys(&root, "ctrl-v", cx);
        let text = root.read_with(cx, |root, cx| root.inputs[NAME].read(cx).text().to_owned());
        assert_eq!(text, "my-desioAbk0");
    }

    // gasho-web's form: the boxes, the name, then 「登録する」 once it can be pressed; here also 「変更」 of the server's URL.
    // Tab goes box by box over the characters typed, as each box of gasho-web is a field of its own.
    #[gpui::test]
    fn tab_goes_through_the_boxes_the_name_and_the_buttons(app: &mut TestAppContext) {
        let (root, cx) = pairing(app);
        cx.simulate_input("abcd");
        keys(&root, "shift-tab shift-tab", cx);
        assert_eq!(code(&root, cx).1, 2);
        keys(&root, "tab tab", cx);
        assert_eq!(code(&root, cx).1, 4, "the first empty box");
        keys(&root, "tab", cx);
        assert!(has_focus(&root, NAME, cx));
        cx.simulate_input("desk");
        redraw(&root, cx);
        keys(&root, "tab", cx);
        let on = |id: &'static str, cx: &mut VisualTestContext| {
            let focus = root.read_with(cx, |root, cx| root.auth_stops.get(id, cx));
            cx.update(|window, _| focus.is_focused(window))
        };
        assert!(
            on("show-server", cx),
            "「登録する」 cannot be pressed with half a code: not Tab's"
        );

        let code_focus = focus_of(&root, CODE, cx);
        cx.update(|window, cx| window.focus(&code_focus, cx));
        cx.simulate_input("ef23");
        redraw(&root, cx);
        assert!(has_focus(&root, NAME, cx));
        keys(&root, "tab", cx);
        assert!(on("pair", cx));
        keys(&root, "tab", cx);
        assert!(on("show-server", cx), "the render leaves the focus on it");
        cx.simulate_keystrokes("enter");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.show_server));
        assert!(has_focus(&root, URL, cx));
        keys(&root, "tab", cx);
        assert!(on("pair", cx), "the URL is drawn before 「登録する」 as it shows");
    }
}
