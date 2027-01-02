// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Registering a browser or a working server (gasho-web's `RegisterDialog`, opened by a section's 「＋」): a code is
//! issued as it opens, once; it is copied by a click, counted down, and issued again once it has expired. Its tabs say
//! what to do with it on a browser and on a working server, the first the one of the 「＋」 pressed.

use gasho_gpui::{devices_cards, hub::PairingCode, i18n, usage::now_ms};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, FontWeight, KeyDownEvent, SharedString, Window, div, prelude::*, px,
};

use super::super::{
    Link, Live, Root, Screen,
    anim::{HoverColors, HoverColorsExt},
    clock::Clock,
    dialogs::{Control, Dialog, DialogFocus, pressable_button, secondary},
    icons::icon,
    reading,
    theme::{
        FOREGROUND, HIGHLIGHT, MONO, MUTED_FG, MUTED_ON_GRAY, RADIUS_LG, RADIUS_XL, RED_400, SURFACE_HOVER,
        SURFACE_RAISED, TwText, alpha, border, command_line, rgb, selected_bg, selected_fg,
    },
    tooltip, trial,
};
use super::DeviceRequest;

/// How long the copy button shows its check after a copy (gasho-web's `COPIED_MS`).
pub(in crate::ui) const COPIED_MS: f64 = 2000.;

/// What the registration is for: the tab it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum RegisterTab {
    Browser,
    Machine,
    /// Neither: 「端末を追加」 of the settings in Gasho Canary (4rtofl/Gasho.Epic#2165), which has no tabs.
    #[cfg(feature = "canary")]
    Device,
}

impl RegisterTab {
    fn has_tabs(self) -> bool {
        matches!(self, Self::Browser | Self::Machine)
    }
}

/// The registration open over the screen.
pub(in crate::ui) struct RegisterDialog {
    pub(in crate::ui) tab: RegisterTab,
    /// The code issued: none while it is being issued.
    pub(in crate::ui) code: Option<PairingCode>,
    /// Why no code could be issued: 「コードを発行」 tries again.
    pub(in crate::ui) error: Option<SharedString>,
    /// When the code was last copied: its button shows a check until [`COPIED_MS`] after.
    pub(in crate::ui) copied_at: Option<f64>,
}

impl RegisterDialog {
    /// Notes on `clock` when it reads otherwise: the code's next second, and the copy button's check gone.
    pub(in crate::ui) fn redraw_with(&self, clock: &Clock) {
        if let Some(code) = &self.code {
            clock.seconds_until(code.expires_at);
        }
        if let Some(at) = self.copied_at.filter(|at| clock.now < at + COPIED_MS) {
            clock.changes_at(at + COPIED_MS);
        }
    }

    /// What Tab goes through, in the order they show: ✕, then 「コードを発行」 where none could be issued, or the code, its
    /// copy button, 「新しいコードを発行」 once it has expired, the tab picked, and the command on a working server's.
    pub(in crate::ui) fn stops(&self, now: f64) -> Vec<Control> {
        let mut stops = vec![Control::Close];
        if self.error.is_some() {
            stops.push(Control::Issue);
        } else if let Some(code) = &self.code {
            stops.extend([Control::Code, Control::CopyCode]);
            if code.expires_at <= now {
                stops.push(Control::Issue);
            }
            if self.tab.has_tabs() {
                stops.push(Control::RegisterTab);
            }
            if self.tab == RegisterTab::Machine {
                stops.push(Control::Command);
            }
        }
        stops
    }
}

/// The registration open over `live`'s screen.
pub(in crate::ui) fn open<'a>(live: &Live, cx: &'a App) -> Option<&'a RegisterDialog> {
    match live.dialog(cx) {
        Some(Dialog::DeviceRegister(d)) => Some(d),
        _ => None,
    }
}

impl Root {
    /// Whether the registration is open over the screen.
    pub(super) fn registering(&self, cx: &App) -> bool {
        matches!(&self.screen, Screen::Connected(live) if open(live, cx).is_some())
    }

    fn change_register_dialog<T>(&self, cx: &mut App, change: impl FnOnce(&mut RegisterDialog) -> T) -> Option<T> {
        match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::DeviceRegister(d)) => Some(change(d)),
            _ => None,
        }
    }

    /// A section's 「＋」: the registration opens on `tab`, and a code is issued.
    pub(in crate::ui) fn open_device_register(&mut self, tab: RegisterTab, window: &Window, cx: &mut Context<Self>) {
        if !matches!(&self.screen, Screen::Connected(live) if !live.modal_busy(cx) && matches!(live.link, Link::Online))
        {
            return;
        }
        // Closed, it gives the focus back to the 「＋」 it was opened from (`lib/focus-back.ts`).
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(
            Dialog::DeviceRegister(RegisterDialog {
                tab,
                code: None,
                error: None,
                copied_at: None,
            }),
            cx,
        );
        self.dialog_opener = opener;
        self.issue_code(cx);
    }

    /// Issues a code, in place of the one shown (「コードを発行」, 「新しいコードを発行」).
    pub(in crate::ui) fn issue_code(&mut self, cx: &mut Context<Self>) {
        let sent = self.device_request(DeviceRequest::Pairing, cx);
        self.change_register_dialog(cx, |d| {
            d.error = (!sent).then(|| i18n::text("devices-code-failed").into());
        });
        cx.notify();
    }

    /// What gasho-hub answered to the code asked: shown in the registration, if it is still open.
    pub(super) fn code_issued(&mut self, result: Result<PairingCode, String>, cx: &mut App) {
        self.change_register_dialog(cx, |d| match result {
            Ok(code) => {
                d.code = Some(code);
                d.copied_at = None;
            }
            Err(error) => d.error = Some(error.into()),
        });
    }

    /// Copies the code, and shows a check on its button a while.
    fn copy_register_code(&mut self, cx: &mut Context<Self>) {
        let copied = self.change_register_dialog(cx, |d| {
            d.copied_at = d.code.as_ref().map(|_| now_ms()).or(d.copied_at);
            d.code.as_ref().map(|code| code.code.clone())
        });
        if let Some(code) = copied.flatten() {
            cx.write_to_clipboard(ClipboardItem::new_string(code));
        }
    }

    fn pick_register_tab(&mut self, tab: RegisterTab, cx: &mut Context<Self>) {
        self.change_register_dialog(cx, |d| d.tab = tab);
    }
}

/// The registration (gasho-web's `RegisterDialog`): 「端末を登録」 and ✕, then the code or what is going on with it.
pub(in crate::ui) fn render(
    server: &str,
    d: &RegisterDialog,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement {
    let now = now_ms();
    let body: AnyElement = if let Some(error) = d.error.clone() {
        div()
            .mt_4()
            .flex()
            .flex_col()
            .items_start()
            .gap_3()
            .child(div().tw_text_sm().text_color(rgb(RED_400)).child(error))
            .child(pressable_button(
                secondary("register-issue", i18n::text("devices-code-new"), true),
                focus.get(&Control::Issue),
                true,
                cx,
                |this, _, cx| this.issue_code(cx),
            ))
            .into_any_element()
    } else if let Some(code) = &d.code {
        let command = devices_cards::pair_command(server, &code.code);
        div()
            .mt_4()
            .flex()
            .flex_col()
            .gap_4()
            .children((!d.tab.has_tabs()).then(|| trial::register_device_note(server)))
            .child(code_line(code, d.copied_at, now, !d.tab.has_tabs(), focus, cx))
            .children(d.tab.has_tabs().then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(tabs(d.tab, focus, cx))
                    .child(match d.tab {
                        RegisterTab::Browser => div()
                            .text_size(px(13.))
                            .text_color(MUTED_FG())
                            .child(i18n::text("devices-register-browser")),
                        RegisterTab::Machine => div()
                            .child(
                                div()
                                    .debug_selector(|| "register-command-hint".into())
                                    .text_size(px(13.))
                                    .text_color(MUTED_FG())
                                    .child(i18n::text("devices-register-machine")),
                            )
                            .child(pressable_button(
                                command_line("register-command", command.clone())
                                    .debug_selector(|| "register-command".into()),
                                focus.get(&Control::Command),
                                true,
                                cx,
                                // The line copies it by its own click; Enter and Space copy it as they go down, and the
                                // click GPUI sends as they are let go is not sent then.
                                move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(command.clone())),
                            )),
                        #[cfg(feature = "canary")]
                        RegisterTab::Device => div(),
                    })
            }))
            .into_any_element()
    } else {
        div()
            .mt_4()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text("devices-code-issuing"))
            .into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .tw_text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::text(if d.tab.has_tabs() {
                            "devices-register-title"
                        } else {
                            "machines-device-add-title"
                        })),
                )
                .child(pressable_button(
                    icon_button("register-close").child(icon("x", 18., MUTED_FG())),
                    focus.get(&Control::Close),
                    true,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                )),
        )
        .child(body)
}

/// gasho-web's `ICON_BUTTON`: 36 square, muted, raised under the pointer.
fn icon_button(id: &'static str) -> super::super::anim::Hovered<gpui::Stateful<Div>> {
    div()
        .id(id)
        .size_9()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
}

/// The code and the time it has left (gasho-web's `CodeLine`): the code copies with a click, as its button does, which
/// shows a check a while after; once it has expired, 「新しいコードを発行」. `boxed`, the code and its button are in a box
/// over the time.
fn code_line(
    code: &PairingCode,
    copied_at: Option<f64>,
    now: f64,
    boxed: bool,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement {
    let left = ((code.expires_at - now) / 1000.).round().max(0.) as u64;
    let copied = copied_at.is_some_and(|at| now < at + COPIED_MS);
    // `font-mono text-3xl tracking-[0.2em]`: its letters 0.2 of the font apart.
    let spaced = div()
        .flex()
        .whitespace_nowrap()
        .children(code.code.chars().map(|c| div().mr(px(30. * 0.2)).child(c.to_string())));
    let spaced = reading::left_to_right(spaced);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_3()
        .gap_y_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .when(boxed, |b| {
                    b.w_full()
                        .justify_between()
                        .py(px(12.))
                        .pr(px(12.))
                        .pl(px(18.))
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE_RAISED())
                })
                .child(pressable_button(
                    div()
                        .id("register-code")
                        .debug_selector(|| "register-code".into())
                        .tooltip(tooltip::text(i18n::text("common-copy")))
                        .font_family(MONO)
                        .tw_text_3xl()
                        .cursor_pointer()
                        .child(spaced),
                    focus.get(&Control::Code),
                    true,
                    cx,
                    |this, _, cx| this.copy_register_code(cx),
                ))
                .child(pressable_button(
                    icon_button("register-copy")
                        .debug_selector(move || format!("register-copy-{}", if copied { "check" } else { "copy" }))
                        .tooltip(tooltip::text(i18n::text("devices-register-copy")))
                        .child(icon(if copied { "check" } else { "copy" }, 16., MUTED_FG())),
                    focus.get(&Control::CopyCode),
                    true,
                    cx,
                    |this, _, cx| this.copy_register_code(cx),
                )),
        )
        .child(if left > 0 {
            div()
                .debug_selector(|| "register-left".into())
                .tw_text_xs()
                .whitespace_nowrap()
                .text_color(MUTED_FG())
                .child(i18n::text_with(
                    "devices-code-left",
                    [("time", format!("{}:{:02}", left / 60, left % 60).into())],
                ))
        } else {
            div()
                .flex()
                .items_center()
                .gap_2()
                .tw_text_xs()
                .whitespace_nowrap()
                .child(div().text_color(rgb(RED_400)).child(i18n::text("devices-code-expired")))
                .child(pressable_button(
                    div()
                        .id("register-again")
                        .cursor_pointer()
                        .text_color(FOREGROUND())
                        .hover_now(|s| s.underline())
                        .child(i18n::text("devices-code-again")),
                    focus.get(&Control::Issue),
                    true,
                    cx,
                    |this, _, cx| this.issue_code(cx),
                ))
        })
}

/// 「ブラウザ」 and 「working server」 (gasho-web's `Tabs.List`): only the tab picked takes the focus, and ← → Home End
/// pick the other (Radix's `Tabs`).
fn tabs(at: RegisterTab, focus: &DialogFocus, cx: &Context<Root>) -> Div {
    let tab = |tab: RegisterTab, key: &'static str, label: &'static str| {
        let on = tab == at;
        let el = div()
            .id(key)
            .debug_selector(move || format!("register-tab-{key}"))
            .flex_1()
            .h_8()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .text_size(px(13.))
            .text_color(if on { selected_fg(FOREGROUND()) } else { MUTED_ON_GRAY() })
            .when(on, |b| b.bg(selected_bg(SURFACE_HOVER())))
            .cursor_pointer()
            .child(i18n::text(label))
            .on_click(cx.listener(move |this, _, _, cx| this.pick_register_tab(tab, cx)))
            // The keys reach only the tab picked, which has the focus.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let picked = match reading::along(&event.keystroke.key) {
                    "left" | "home" => RegisterTab::Browser,
                    "right" | "end" => RegisterTab::Machine,
                    _ => return,
                };
                this.pick_register_tab(picked, cx);
                cx.stop_propagation();
            }));
        if on {
            pressable_button(el, focus.get(&Control::RegisterTab), true, cx, |_, _, _| {}).into_any_element()
        } else {
            el.into_any_element()
        }
    };
    div()
        .flex()
        .gap(px(2.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(alpha(HIGHLIGHT(), 0x80))
        .p_1()
        .child(tab(RegisterTab::Browser, "browser", "devices-tab-browser"))
        .child(tab(RegisterTab::Machine, "machine", "devices-tab-machine"))
}
