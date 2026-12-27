// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「画面を許す」 of a session's card on the home (gasho-web's `GrantDialog`, `components/screen-grants.tsx`, the trial
//! feature senju): picks a Senju and a level, and lets the session use it for the rest of the session
//! (`screen.grant`). Operating a Senju that another session operates moves the grant from it.

use std::borrow::Cow;

use crate::ui::theme::rgb;
use gasho_gpui::i18n;
use gasho_gpui::senju::{self, LEVELS};
use gasho_gpui::state::{ClientToHub, CommandResult, ScreenLevel, SenjuInfo, SenjuPolicy};
use gpui::{Context, FocusHandle, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::focus_ring::FocusRingExt;
use super::super::radios::Radios;
use super::super::screens::{radio, shown_senju};
use super::super::theme::*;
use super::{Control, Dialog, DialogFocus, Root, Screen, error_text, lost, pressable_button, primary, secondary};
use crate::ui::Live;

pub struct ScreenGrant {
    pub machine: String,
    pub session_id: String,
    /// The Senju picked, by its id.
    pub device: Option<String>,
    pub level: ScreenLevel,
    /// The `requestId` of the `screen.grant` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl ScreenGrant {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if result.ok {
            return Some(true);
        }
        let error = (result.error.clone()).map_or_else(|| i18n::text("senju-not-granted"), Into::into);
        self.error = Some(error.into());
        Some(false)
    }

    fn picked<'a>(&self, devices: &'a [SenjuInfo]) -> Option<&'a SenjuInfo> {
        let device = self.device.as_deref()?;
        devices
            .iter()
            .find(|d| d.id == device && senju::policy_of(d) != SenjuPolicy::Off)
    }

    /// What Tab goes through: the Senjus, the levels, then the buttons.
    pub(super) fn stops(&self, live: &Live) -> Vec<(Control, bool)> {
        let free = self.busy.is_none();
        let devices = shown_senju(live).unwrap_or_default();
        let mut stops = vec![];
        if !devices.is_empty() {
            stops.push((DEVICES, free && senju::first_grantable(devices).is_some()));
        }
        stops.push((LEVEL, free));
        stops.push((Control::Cancel, free));
        stops.push((Control::Confirm, free && self.picked(devices).is_some()));
        stops
    }
}

/// The dialog's radio buttons: its Senjus, and its levels.
const DEVICES: Control = Control::Choices(0);
const LEVEL: Control = Control::Choices(1);

/// A choice of the dialog (`OPTION`): its circle, ringed while the keys brought `focus` to it, what it is and a line
/// under it; quiet while it cannot be picked.
fn option(
    id: String,
    on: bool,
    enabled: bool,
    focus: Option<&FocusHandle>,
    title: impl Into<SharedString>,
    note: impl Into<SharedString>,
) -> gpui::Stateful<gpui::Div> {
    let selector = id.clone();
    div()
        .id(SharedString::from(id))
        .debug_selector(move || selector.clone())
        .flex()
        .items_start()
        .gap(px(10.))
        .px_3()
        .py_2()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(if on { alpha(PRIMARY(), 0xb3) } else { border() })
        .when(on, |b| b.bg(alpha(PRIMARY(), 0x0f)))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
        .child(radio(on).focus_ring(focus).browser_outline())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .truncate()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .child(title.into()),
                )
                .child(div().tw_text_xs().text_color(MUTED_ON_GRAY()).child(note.into())),
        )
}

/// A level, as the dialog's choices are named.
fn level_id(level: ScreenLevel) -> &'static str {
    match level {
        ScreenLevel::View => "view",
        ScreenLevel::Operate => "operate",
        ScreenLevel::Unknown => "unknown",
    }
}

pub(super) fn render(
    live: &Live,
    d: &ScreenGrant,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let free = d.busy.is_none();
    let devices = shown_senju(live).unwrap_or_default();
    let picked = d.picked(devices);
    let from = picked.and_then(|p| senju::moves_from(p, d.level, &d.machine, &d.session_id));
    let from_name = from.map(|from| senju::screen_session_name(from, &live.machines.list));
    let legend = |text: Cow<'static, str>| div().mb(px(6.)).tw_text_xs().text_color(MUTED_FG()).child(text);
    let usable = |s: &SenjuInfo| free && senju::policy_of(s) != SenjuPolicy::Off;
    let ids: Vec<String> = devices.iter().map(|s| s.id.clone()).collect();
    let senjus = Radios::new(
        devices.iter().map(usable).collect(),
        devices.iter().position(|s| d.device.as_deref() == Some(s.id.as_str())),
        focus.get(&DEVICES),
        &focus.panel,
        cx,
        move |this, i, cx| this.pick_screen_grant(Some(&ids[i]), None, cx),
    );
    let kinds = Radios::new(
        vec![free; LEVELS.len()],
        LEVELS.iter().position(|level| *level == d.level),
        focus.get(&LEVEL),
        &focus.panel,
        cx,
        |this, i, cx| this.pick_screen_grant(None, Some(LEVELS[i]), cx),
    );
    let device_list = if devices.is_empty() {
        div()
            .mt_4()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(i18n::text("senju-grant-no-device"))
    } else {
        div()
            .mt_4()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(legend(i18n::text("senju-grant-device")))
            .children(devices.iter().enumerate().map(|(i, s)| {
                let note = if senju::policy_of(s) == SenjuPolicy::Off {
                    let policy = i18n::text(senju::POLICIES[0].label);
                    i18n::text_with("senju-grant-device-off", [("policy", policy.into())]).into()
                } else {
                    senju::state_text(senju::senju_state(s))
                };
                senjus.option(
                    i,
                    option(
                        format!("screen-grant-device-{}", s.id),
                        d.device.as_deref() == Some(s.id.as_str()),
                        usable(s),
                        senjus.focus(i),
                        s.name.clone(),
                        note,
                    ),
                )
            }))
    };
    let levels = div()
        .mt_4()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(legend(i18n::text("senju-grant-level")))
        .children(LEVELS.iter().enumerate().map(|(i, &level)| {
            kinds.option(
                i,
                option(
                    format!("screen-grant-level-{}", level_id(level)),
                    d.level == level,
                    free,
                    kinds.focus(i),
                    senju::level_text(level),
                    senju::level_note(level),
                ),
            )
        }));
    let ready = free && picked.is_some();
    let confirm = match (&d.busy, &from_name) {
        (Some(_), _) => i18n::text("common-sending"),
        (None, Some(name)) => i18n::text_with("senju-grant-move", [("session", name.as_str().into())]).into(),
        (None, None) => i18n::text("senju-grant-confirm"),
    };
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("senju-grant-heading")),
        )
        .child(
            div()
                .mt_2()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("senju-grant-note")),
        )
        .child(device_list)
        .child(levels)
        .when_some(from_name, |b, name| {
            b.child(
                div()
                    .debug_selector(|| "screen-grant-move".into())
                    .mt_3()
                    .text_size(px(13.))
                    .text_color(rgb(AMBER_400))
                    .child(i18n::text_with("senju-grant-moves", [("session", name.into())])),
            )
        })
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("screen-grant-cancel", i18n::text("common-cancel"), free),
                    focus.get(&Control::Cancel),
                    free,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(
                    div()
                        .debug_selector(|| "screen-grant-confirm".into())
                        .child(pressable_button(
                            primary("screen-grant-confirm", confirm, ready),
                            focus.get(&Control::Confirm),
                            ready,
                            cx,
                            |this, _, cx| this.send_screen_grant(cx),
                        )),
                ),
        )
}

impl Root {
    /// 「画面を許す」 of a session's card: the dialog, with the first Senju that can be used picked, to view.
    pub(in crate::ui) fn open_screen_grant(
        &mut self,
        machine: &str,
        session_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.modal_busy(cx) {
            return;
        }
        let device = shown_senju(live).and_then(senju::first_grantable).map(|d| d.id.clone());
        let dialog = ScreenGrant {
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
            device,
            level: ScreenLevel::View,
            busy: None,
            error: None,
        };
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::ScreenGrant(dialog), cx);
        self.dialog_opener = opener;
    }

    /// A Senju or a level picked in the dialog.
    pub(in crate::ui) fn pick_screen_grant(
        &mut self,
        device: Option<&str>,
        level: Option<ScreenLevel>,
        cx: &mut Context<Self>,
    ) {
        let Some(Dialog::ScreenGrant(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        if let Some(device) = device {
            d.device = Some(device.to_owned());
        }
        if let Some(level) = level {
            d.level = level;
        }
        d.error = None;
        cx.notify();
    }

    /// The dialog's 「許す」: `screen.grant`, answered by the session's gasho-daemon.
    pub(in crate::ui) fn send_screen_grant(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let devices = shown_senju(live).unwrap_or_default();
        let Some(Dialog::ScreenGrant(d)) = &live.dialog else {
            return;
        };
        let Some(device) = d.picked(devices).map(|p| p.id.clone()).filter(|_| d.busy.is_none()) else {
            return;
        };
        let (machine, session_id, level) = (d.machine.clone(), d.session_id.clone(), d.level);
        let sent = self.send_command(|request_id| ClientToHub::ScreenGrant {
            request_id,
            machine,
            session_id,
            device,
            level,
        });
        if let Some(Dialog::ScreenGrant(d)) = self.live_mut().and_then(|l| l.dialog.as_mut()) {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }
}
