// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The screens before the connection, as gasho-web's `views/pair.tsx`: checking the saved token, trying again, and
//! registering this device with a code. The server's URL, which a browser has from its address, is a line under the
//! form here, opened to change it.

use crate::ui::theme::{NEUTRAL_300, SURFACE, alpha, input_focus_border, overlay};
use egpui::OTPInput;
use std::rc::Rc;

use gasho_gpui::hub::code_chars;
use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, Hsla, MouseButton, SharedString, Window, div, prelude::*, px,
};

use super::anim::HoverColorsExt;
use super::icons::icon;
use super::input::TextInput;
use super::reading;
use super::tab_stops::focusable;
use super::theme::{
    BACKGROUND, DESTRUCTIVE, FOREGROUND, MONO, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_2XL, RADIUS_LG, RADIUS_MD, TwText,
    border, border_hover, button, quiet_button,
};
use super::touch::{ScrollsDown as _, menu};
use super::{CODE_GROUPS, NAME, Root, Screen, URL, touch, trial};

/// gasho-hub's own port on this machine: what a person running everything on one machine pairs with.
const DEFAULT_SERVER: &str = "http://localhost:7742";
/// What a server's URL looks like, as Gasho.Mobile's registration shows it: an address in a Tailscale network.
const SAMPLE_SERVER: &str = "http://100.64.0.1:7742";

/// The field of the server's URL, holding the one `saved`. With none, it holds this machine's; on a device used by touch,
/// which runs no gasho-hub, nothing, under a sample.
pub(super) fn server_field(saved: Option<&str>, cx: &mut Context<TextInput>) -> TextInput {
    let (first, sample) = if touch::on() {
        ("", SAMPLE_SERVER)
    } else {
        (DEFAULT_SERVER, DEFAULT_SERVER)
    };
    TextInput::new(false, saved.unwrap_or(first), sample, cx).tab_stop()
}

/// Whether the registration's form shows that field from the start: where it holds nothing, for want of a server `saved`
/// or as the one saved is empty (as the sample app of Gasho.iOS left it).
pub(super) fn asks_server(saved: Option<&str>) -> bool {
    touch::on() && saved.is_none_or(|server| server.trim().is_empty())
}

/// Said on a device used by touch where the server allows no connection from its network (`hub::shuts_out`), by its id.
pub(super) const SHUT_OUT: &str = "app-hub-shuts-out";

/// The boxes of a registration code, a character each (gasho-web's `components/ui/otp-input.tsx`, EasyUI's OTP Input
/// changed for Gasho's codes): the characters of the Gasho server's `codeAlphabet` alone, in capitals, a "-" between
/// the groups; a paste fills the boxes from the first. The last box filled sends the keys to the name
/// (`onComplete`), and Enter registers the device.
pub(super) fn code_input(window: &mut Window, cx: &mut Context<Root>) -> Entity<OTPInput> {
    let root = cx.entity().downgrade();
    let (typed, filled) = (root.clone(), root.clone());
    cx.new(|cx| {
        OTPInput::new(window, cx)
            .groups(CODE_GROUPS)
            .separator("-")
            .accept(code_chars)
            .contiguous(true)
            .focus_outline(false)
            .metrics(|m| {
                // `h-12 flex-1 rounded-lg`, in a row of `gap-1.5`; `font-mono text-lg`.
                m.fill = true;
                m.gap = 6.;
                m.box_height = 48.;
                m.radius = Some(RADIUS_LG);
                m.font_family = Some(MONO.into());
                m.font_size = 18.;
                m.line_height = 28.;
                // The caret is 1.5px wide and one line tall, as in the web screen.
                m.caret_width = Some(1.5);
                m.caret_height = Some(28.);
                m.snap_text = true;
            })
            .colors(|c| {
                c.background = BACKGROUND().into();
                c.text = FOREGROUND().into();
                c.border = border().into();
                // `focus:border-border-hover`.
                c.border_focused = input_focus_border(border_hover()).into();
                c.separator = MUTED_FG().into();
                c.selection = Some(Hsla::from(overlay(0x33)));
                c.caret = Some(FOREGROUND().into());
            })
            .selectors(|s| {
                s.root = Some("register-code".into());
                s.boxes = Some("code-box".into());
            })
            .on_change(move |_, _, cx| {
                typed.update(cx, |_, cx| cx.notify()).ok();
            })
            .on_complete(move |_, window, cx| {
                filled.update(cx, |this, cx| this.code_filled(window, cx)).ok();
            })
            .on_submit(move |_, _, cx| {
                // Not at once: `pair` reads the code, which cannot be read while the boxes handle the key.
                let root = root.clone();
                cx.defer(move |cx| {
                    root.update(cx, |this, cx| this.pair(cx)).ok();
                });
            })
    })
}

impl Root {
    /// The registration code is whole: the name is typed next.
    fn code_filled(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Typed on into it: the keyboard of a device used by touch stays.
        self.inputs[NAME].update(cx, |name, _| name.set_touched(true));
        window.focus(&self.focus(NAME, cx), cx);
    }

    /// Fills the boxes of the registration code from the first with that in `text`, as a paste by the keys does.
    fn paste_code(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let length = CODE_GROUPS.iter().sum();
        let pasted: String = code_chars(text).chars().take(length).collect();
        let Some(code) = self.code.clone().filter(|_| !pasted.is_empty()) else {
            return;
        };
        code.update(cx, |code, cx| code.set_value(&pasted, cx));
        if pasted.chars().count() == length {
            self.code_filled(window, cx);
        }
        cx.notify();
    }
}

pub fn render(root: &Root, screen: &Screen, idle: bool, cx: &Context<Root>) -> AnyElement {
    let card = div()
        .debug_selector(|| "auth-card".into())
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
                .child(i18n::text("app-connecting")),
        ),
        Screen::Retry => card
            .child(heading(
                "refresh-cw",
                i18n::text("app-connect-failed"),
                i18n::text("app-connect-failed-note"),
            ))
            .children(error)
            .child(field(i18n::text("app-server-url"), root.inputs[URL].clone()))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(focusable(
                        button("retry", i18n::text("app-reconnect"), idle)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.retry(cx))),
                        &root.auth_stops.get("retry", cx),
                    ))
                    .child(focusable(
                        quiet_button("to-pair", i18n::text("app-register-again"), idle)
                            .flex_1()
                            .on_click(cx.listener(|this, _, _, cx| this.back_to_pair(cx))),
                        &root.auth_stops.get("to-pair", cx),
                    )),
            ),
        Screen::Pair => {
            let ready = idle && root.pair_ready(cx);
            card.child(heading(
                "key-round",
                i18n::text("app-register-title"),
                i18n::text("app-register-note"),
            ))
            .children(root.code.clone().map(|code| {
                let boxes = field(
                    i18n::text("app-registration-code"),
                    reading::left_to_right(code.clone()),
                );
                if !touch::on() {
                    return boxes.into_any_element();
                }
                // A finger lands between the boxes as well, which take a press each for itself.
                let typed = code.clone();
                let boxes = div()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            if !this.code_focused(window, cx) {
                                code.update(cx, |code, cx| code.focus(window, cx));
                            }
                            // Else the screen around it takes the focus.
                            window.prevent_default();
                        }),
                    )
                    .child(boxes);
                let (focused, root) = (typed.clone(), cx.entity());
                let boxes = menu::field(
                    "register-code-menu",
                    boxes,
                    move |window, cx| {
                        if !focused.read(cx).is_focused(window, cx) {
                            focused.update(cx, |code, cx| code.focus(window, cx));
                        }
                    },
                    // The code is written nowhere else to be copied from here.
                    Rc::new(move |_: &App| {
                        let root = root.clone();
                        let paste = menu::paste_with(move |text, window, cx| {
                            root.update(cx, |root, cx| root.paste_code(&text, window, cx));
                        });
                        vec![(menu::Item::Paste, Some(paste))]
                    }),
                );
                touch::typed(
                    boxes,
                    move |window, cx| typed.read(cx).is_focused(window, cx),
                    |bounds, _| bounds,
                )
            }))
            .child(field(i18n::text("app-device-name"), root.inputs[NAME].clone()))
            .when(root.show_server, |b| {
                b.child(field(i18n::text("app-server-url"), root.inputs[URL].clone()))
            })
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
                    .child(i18n::text(if idle { "common-register" } else { "common-registering" }));
                // A button that cannot be pressed is not Tab's to come to, as gasho-web's `disabled`.
                if ready {
                    focusable(pair, &root.auth_stops.get("pair", cx))
                } else {
                    pair.into_any_element()
                }
            })
            .children(trial::under_register(root, idle, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .tw_text_xs()
                    .leading_relaxed()
                    .text_color(MUTED_FG())
                    .child(i18n::text("app-code-how"))
                    .child(bullet({
                        let (before, after) = i18n::around("app-code-by-command", "command", []);
                        div()
                            .flex()
                            .flex_wrap()
                            .child(before)
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_color(alpha(FOREGROUND(), 0xcc))
                                    .child("gasho-hub pair"),
                            )
                            .child(after)
                    }))
                    .child(bullet(div().child(i18n::text("app-code-by-device")))),
            )
            .when(!root.show_server, |b| {
                b.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(div().flex_1().min_w_0().truncate().child(i18n::text_with(
                            "app-connects-to",
                            [("url", root.inputs[URL].read(cx).text().into())],
                        )))
                        .child(focusable(
                            div()
                                .id("show-server")
                                .flex_none()
                                .text_color(FOREGROUND())
                                .cursor_pointer()
                                .hover_now(|b| b.underline())
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if !trial::server_setup_change(this, cx) {
                                        this.show_server(window, cx);
                                    }
                                }))
                                .child(i18n::text("app-change-server")),
                            &root.auth_stops.get("show-server", cx),
                        )),
                )
            })
        }
    };
    let screen = div()
        .flex()
        .flex_col()
        .justify_center()
        .items_center()
        .gap(px(16.))
        .p_4()
        .child(card)
        .children(trial::server_setup_back(root, cx));
    if !touch::on() {
        return screen.size_full().bg(BACKGROUND()).into_any_element();
    }
    // Where the keyboard leaves less than its height, it starts at the top and scrolls.
    div()
        .id("auth")
        .size_full()
        .bg(BACKGROUND())
        .scroll_down()
        .child(screen.w_full().min_h_full())
        .into_any_element()
}

fn heading(name: &'static str, title: impl Into<SharedString>, text: impl Into<SharedString>) -> gpui::Div {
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
                .child(title.into()),
        )
        .child(div().tw_text_sm().text_color(MUTED_FG()).child(text.into()))
}

fn field(label: impl Into<SharedString>, input: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().tw_text_xs().text_color(MUTED_FG()).child(label.into()))
        .child(input)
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
    use std::path::PathBuf;
    use std::sync::mpsc;

    use gasho_gpui::connection_controller::{HubEndpoint, Step};
    use gasho_gpui::hub::Error;
    use gpui::{
        ClipboardItem, Context, Entity, FocusHandle, InputEvent as _, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
        MouseButton, Pixels, Point, TestAppContext, VisualTestContext, Window, point, prelude::*, px, size,
    };

    use super::super::connection_tests::{hub, to_register};
    use super::super::input::TextInput;
    use super::super::parts::{run_until, window_for_test};
    use super::super::reconnect::tests::{answers, end, started, tried};
    use super::super::test_hub::{Reply, Server, closed_url, temp_dir};
    use super::super::tests::root_for_test;
    use super::super::{NAME, Root, Screen, URL};
    use super::{code_input, dashed, server_field};

    /// A window on the registration form, as `Root::new` makes its fields, the keys in the code.
    fn pairing(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.signed_out_for_test();
            root.inputs[URL] = cx.new(|cx| TextInput::new(false, "http://hub:7742", "", cx).tab_stop());
            root.inputs[NAME] = cx.new(|cx| TextInput::new(false, "", "", cx).max_len(60).tab_stop());
            root
        });
        cx.update(|window, cx| {
            window.activate_window();
            root.update(cx, |root, cx| {
                root.code = Some(code_input(window, cx));
                hear_fields(root, window, cx);
                if let Some(code) = &root.code {
                    code.update(cx, |code, cx| code.focus(window, cx));
                }
            });
        });
        cx.simulate_resize(size(px(800.), px(700.)));
        redraw(&root, cx);
        (root, cx)
    }

    /// The tests' root is not told of what is typed, as `Root::new`'s is.
    fn hear_fields(root: &Root, window: &mut Window, cx: &mut Context<Root>) {
        for index in [URL, NAME] {
            let input = root.inputs[index].clone();
            cx.subscribe_in(&input, window, move |root, _, event, window, cx| {
                root.input_event(index, event, window, cx)
            })
            .detach();
        }
    }

    /// A window on the screen to connect again from, its URL that of no server, the keys in it.
    fn unreached(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, PathBuf) {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        cx.update(|window, cx| {
            window.activate_window();
            root.update(cx, |root, cx| {
                root.inputs[URL] = cx.new(|cx| server_field(Some(&url), cx));
                root.code = Some(code_input(window, cx));
                hear_fields(root, window, cx);
            });
        });
        cx.simulate_resize(size(px(800.), px(700.)));
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| matches!(root.screen, Screen::Retry)));
        assert!(has_focus(&root, URL, cx));
        (root, cx, dir)
    }

    /// The middles of that screen's buttons, side by side at the end of its card: 「再接続」 and 「登録し直す」.
    fn retry_and_to_pair(cx: &mut VisualTestContext) -> [Point<Pixels>; 2] {
        let card = cx.debug_bounds("auth-card").expect("the card is drawn");
        [-80., 80.].map(|aside| point(card.center().x + px(aside), card.bottom() - px(41.)))
    }

    fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// Whether the button `id` has the focus.
    fn on(root: &Entity<Root>, id: &'static str, cx: &mut VisualTestContext) -> bool {
        let focus = root.read_with(cx, |root, cx| root.auth_stops.get(id, cx));
        cx.update(|window, _| focus.is_focused(window))
    }

    fn focus_of(root: &Entity<Root>, index: usize, cx: &mut VisualTestContext) -> FocusHandle {
        root.read_with(cx, |root, cx| root.focus(index, cx))
    }

    fn has_focus(root: &Entity<Root>, index: usize, cx: &mut VisualTestContext) -> bool {
        let focus = focus_of(root, index, cx);
        cx.update(|window, _| focus.is_focused(window))
    }

    fn code_has_focus(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        cx.update(|window, cx| root.read(cx).code_focused(window, cx))
    }

    fn code(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        root.read_with(cx, |root, cx| root.code_value(cx))
    }

    fn keys(root: &Entity<Root>, keys: &str, cx: &mut VisualTestContext) {
        cx.simulate_keystrokes(keys);
        redraw(root, cx);
    }

    // gasho-web's OtpInput: the characters of the code alone, in capitals, a box each; the last box filled sends the
    // keys to the name.
    #[gpui::test]
    fn the_code_takes_its_characters_in_capitals_a_box_each_and_goes_on_to_the_name(app: &mut TestAppContext) {
        let (root, cx) = pairing(app);
        assert!(code_has_focus(&root, cx));
        cx.simulate_input("ab-cdi0");
        redraw(&root, cx);
        assert_eq!(code(&root, cx), "ABCD", "what the code has none of is left out");
        assert!(code_has_focus(&root, cx), "the 5th box waits");
        assert!(!root.read_with(cx, |root, cx| root.pair_ready(cx)));

        cx.simulate_input("ef23");
        redraw(&root, cx);
        assert_eq!(code(&root, cx), "ABCDEF23");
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
            code(&root, cx),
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
    #[gpui::test]
    fn tab_goes_through_the_boxes_the_name_and_the_buttons(app: &mut TestAppContext) {
        let (root, cx) = pairing(app);
        cx.simulate_input("abcd");
        keys(&root, "tab", cx);
        assert!(has_focus(&root, NAME, cx), "from the first empty box, out of the code");
        cx.simulate_input("desk");
        redraw(&root, cx);
        keys(&root, "tab", cx);
        assert!(
            on(&root, "show-server", cx),
            "「登録する」 cannot be pressed with half a code: not Tab's"
        );

        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                if let Some(code) = &root.code {
                    code.update(cx, |code, cx| code.focus(window, cx));
                }
            });
        });
        cx.simulate_input("ef23");
        redraw(&root, cx);
        assert!(has_focus(&root, NAME, cx));
        keys(&root, "tab", cx);
        assert!(on(&root, "pair", cx));
        keys(&root, "tab", cx);
        assert!(on(&root, "show-server", cx), "the render leaves the focus on it");
        cx.simulate_keystrokes("enter");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
        });
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.show_server));
        assert!(has_focus(&root, URL, cx));
        keys(&root, "tab", cx);
        assert!(
            on(&root, "pair", cx),
            "the URL is drawn before 「登録する」 as it shows"
        );
    }

    // 4rtofl/Gasho.GPUI#1200, 完了の条件 1.
    #[gpui::test]
    fn the_keys_go_to_the_code_however_soon_the_server_says_the_device_is_not_registered(app: &mut TestAppContext) {
        for drawn_before_the_answer in [true, false] {
            let server = Server::start(|request| match request.path.as_str() {
                "/api/me" => Reply::json(401, r#"{"error":"this browser is not registered"}"#),
                _ => answers(request),
            });
            let (root, cx, dir) = unreached(app);
            root.update(cx, |root, cx| root.set_value(URL, &server.url, cx));
            let [retry, _] = retry_and_to_pair(cx);
            cx.simulate_mouse_down(retry, MouseButton::Left, Modifiers::none());
            assert!(on(&root, "retry", cx), "the press gives it the keys");
            if drawn_before_the_answer {
                cx.simulate_mouse_up(retry, MouseButton::Left, Modifiers::none());
                tried(&root, cx);
            } else {
                // A test's window is drawn after each update: what `Root::retry` does, and its answer, are one.
                root.update(cx, |root, cx| {
                    let url = root.value(URL, cx);
                    let Some(Step::Check(attempt)) = root.connection.controller.retry(HubEndpoint::Url(url)) else {
                        unreachable!("the server could not be reached")
                    };
                    root.screen = Screen::Connecting;
                    root.checked(attempt, Err(Error::Unauthorized), cx);
                    cx.notify();
                });
            }
            assert!(to_register(&root, cx));
            assert!(
                code_has_focus(&root, cx),
                "drawn before the answer: {drawn_before_the_answer}"
            );
            cx.simulate_input("ab");
            redraw(&root, cx);
            assert_eq!(code(&root, cx), "AB");
            end(&root, cx, dir);
        }
    }

    // 4rtofl/Gasho.GPUI#1200: 「登録し直す」 goes there at once, with nothing drawn between.
    #[gpui::test]
    fn the_keys_go_to_the_code_as_registering_again_is_chosen(app: &mut TestAppContext) {
        let (root, cx, dir) = unreached(app);
        let [_, to_pair] = retry_and_to_pair(cx);
        cx.simulate_mouse_down(to_pair, MouseButton::Left, Modifiers::none());
        assert!(on(&root, "to-pair", cx), "the press gives it the keys");
        cx.simulate_mouse_up(to_pair, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert!(to_register(&root, cx));
        assert!(code_has_focus(&root, cx));
        end(&root, cx, dir);
    }

    // 4rtofl/Gasho.GPUI#1200, 完了の条件 2. The registration's is in `tab_goes_through_the_boxes_the_name_and_the_buttons`.
    #[gpui::test]
    fn tab_goes_round_the_url_and_the_buttons_to_connect_again(app: &mut TestAppContext) {
        let (root, cx, dir) = unreached(app);
        for _ in 0..2 {
            keys(&root, "tab", cx);
            assert!(on(&root, "retry", cx), "the render leaves the focus on it");
            keys(&root, "tab", cx);
            assert!(on(&root, "to-pair", cx), "the render leaves the focus on it");
            keys(&root, "tab", cx);
            assert!(has_focus(&root, URL, cx));
        }
        keys(&root, "shift-tab", cx);
        assert!(on(&root, "to-pair", cx));
        end(&root, cx, dir);
    }

    /// The form for the server at `url`, the keys in the code, and the folder the registration is kept in.
    fn pairing_with<'a>(app: &'a mut TestAppContext, url: &str) -> (Entity<Root>, &'a mut VisualTestContext, PathBuf) {
        app.executor().allow_parking();
        let dir = temp_dir("register-code");
        let path = dir.join("gpui.json");
        let (root, cx) = pairing(app);
        root.update(cx, |root, cx| {
            root.path = Ok(path);
            root.set_value(URL, url, cx);
        });
        (root, cx, dir)
    }

    fn focus_code(root: &Entity<Root>, cx: &mut VisualTestContext) {
        let code = root.read_with(cx, |root, _| root.code.clone().expect("the form has a code"));
        cx.update(|window, cx| code.update(cx, |code, cx| code.focus(window, cx)));
        redraw(root, cx);
        assert!(code_has_focus(root, cx));
    }

    /// Enter as the platforms send it. `simulate_keystrokes` also writes a line break, in place of the character
    /// selected in the box.
    fn enter() -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke::parse("enter").unwrap(),
            is_held: false,
            prefer_character_input: false,
        }
    }

    fn press_enter(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.simulate_event(enter());
        cx.simulate_event(KeyUpEvent {
            keystroke: enter().keystroke,
        });
        redraw(root, cx);
    }

    fn registrations(server: &Server) -> usize {
        server
            .routes()
            .iter()
            .filter(|route| *route == "POST /api/pair")
            .count()
    }

    // 完了の条件 1.
    #[gpui::test]
    fn enter_in_the_code_registers_nothing_until_the_code_and_the_name_are_whole(app: &mut TestAppContext) {
        let (server, _sockets) = Server::start_hub(hub);
        let (root, cx, dir) = pairing_with(app, &server.url);
        let nothing_asked = |cx: &mut VisualTestContext| {
            assert!(root.read_with(cx, |root, _| root.task.is_none()));
            assert!(to_register(&root, cx));
            assert_eq!(registrations(&server), 0);
        };
        cx.simulate_input("abc");
        press_enter(&root, cx);
        assert_eq!(code(&root, cx), "ABC");
        assert!(code_has_focus(&root, cx));
        nothing_asked(cx);

        cx.simulate_input("def23");
        redraw(&root, cx);
        assert!(has_focus(&root, NAME, cx));
        focus_code(&root, cx);
        press_enter(&root, cx);
        assert_eq!(code(&root, cx), "ABCDEF23", "whole, with no name yet");
        nothing_asked(cx);
        end(&root, cx, dir);
    }

    // 完了の条件 2.
    #[gpui::test]
    fn enter_in_a_whole_code_registers_once_however_often_it_is_pressed(app: &mut TestAppContext) {
        let (asks, asked) = mpsc::channel();
        let (answer, answers) = mpsc::channel::<()>();
        let (server, _sockets) = Server::start_hub(move |request| {
            if request.path == "/api/pair" {
                asks.send(()).ok();
                answers.recv().ok();
            }
            hub(request)
        });
        let (root, cx, dir) = pairing_with(app, &server.url);
        cx.simulate_input("abcdef23");
        redraw(&root, cx);
        cx.simulate_input("desk");
        focus_code(&root, cx);
        // Both before what the first one asks for is done, then one while the server is asked.
        cx.update(|window, cx| {
            for _ in 0..2 {
                window.dispatch_event(enter().to_platform_input(), cx);
            }
        });
        run_until(cx, |_| asked.try_recv().is_ok());
        press_enter(&root, cx);
        drop(answer);
        tried(&root, cx);
        assert!(!to_register(&root, cx), "registered");
        assert_eq!(registrations(&server), 1);
        end(&root, cx, dir);
    }

    // 完了の条件 3.
    #[gpui::test]
    fn enter_in_the_name_and_the_button_register_as_before(app: &mut TestAppContext) {
        for by_button in [false, true] {
            let (server, _sockets) = Server::start_hub(hub);
            let (root, cx, dir) = pairing_with(app, &server.url);
            cx.simulate_input("abcdef23");
            redraw(&root, cx);
            press_enter(&root, cx);
            assert!(to_register(&root, cx), "no name yet");
            assert_eq!(registrations(&server), 0);
            cx.simulate_input("desk");
            redraw(&root, cx);
            if by_button {
                keys(&root, "tab", cx);
                assert!(on(&root, "pair", cx));
            }
            press_enter(&root, cx);
            tried(&root, cx);
            assert!(!to_register(&root, cx), "registered");
            assert_eq!(registrations(&server), 1);
            end(&root, cx, dir);
        }
    }
}
