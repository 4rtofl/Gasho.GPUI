// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The screens of Senjus (gasho-senju, the trial feature senju, 4rtofl/Gasho.Epic#782) outside the questions of a
//! session's screen tools (`composer`): a session's grants at the foot of its card on the home (gasho-web's
//! `components/screen-grants.tsx`), each with 「やめさせる」 (`screen.revoke`), and 「画面を許す」, which opens the dialog
//! that picks a Senju and a level (`dialogs::screen_grant`); and each Senju on the 端末 screen (gasho-web's
//! `SenjuCard`): how it stands, the session that operates it, and its policy, picked from four (`senju.policy.set`).

use std::collections::HashMap;

use crate::ui::theme::{AMBER_400, RED_400, alpha, overlay, rgb};
use gasho_gpui::i18n;
use gasho_gpui::senju::{self, POLICIES, SenjuState};
use gasho_gpui::state::{
    ClientToHub, CommandResult, MachineInfo, ScreenGrant, SenjuInfo, SenjuPolicy, SessionInfo, result_lost,
};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, div, prelude::*, px};

use super::anim::{HoverColorsExt, Slots};
use super::clock::Clock;
use super::devices::{self, cards};
use super::focus_ring::FocusRingExt;
use super::icons::icon;
use super::radios::Radios;
use super::theme::*;
use super::{Live, Root, Screen, ScrollFocus};

/// What was sent of the Senjus and is not answered yet, and what went wrong.
#[derive(Default)]
pub(super) struct SenjuOps {
    /// `screen.revoke` sent, by its `requestId`: the working server, the session and the Senju.
    revoking: HashMap<String, (String, String, String)>,
    /// Why the last 「やめさせる」 failed on a session's card, by working server and session.
    errors: HashMap<(String, String), SharedString>,
    /// `senju.policy.set` sent, by its `requestId`: the Senju and the policy chosen, which shows meanwhile.
    policies: HashMap<String, (String, SenjuPolicy)>,
    /// Why a Senju's policy was not changed, by its id.
    policy_errors: HashMap<String, SharedString>,
}

impl SenjuOps {
    fn revoking(&self, machine: &str, session_id: &str) -> Option<&str> {
        self.revoking
            .values()
            .find(|(m, s, _)| m == machine && s == session_id)
            .map(|(_, _, device)| device.as_str())
    }

    /// The policy sent for `device`, while it is not answered.
    pub(super) fn policy_sending(&self, device: &str) -> Option<SenjuPolicy> {
        self.policies
            .values()
            .find(|(d, _)| d == device)
            .map(|(_, policy)| *policy)
    }

    /// Why the policy of `device` was not changed.
    #[cfg(feature = "canary")]
    pub(super) fn policy_error(&self, device: &str) -> Option<SharedString> {
        self.policy_errors.get(device).cloned()
    }

    /// Takes the answer to `request_id`, when it is to one of these: whether it was.
    pub(super) fn result(&mut self, request_id: &str, result: &CommandResult) -> bool {
        if let Some((machine, session_id, _)) = self.revoking.remove(request_id) {
            if result.ok {
                self.errors.remove(&(machine, session_id));
            } else {
                let error = (result.error.clone()).map_or_else(|| i18n::text("senju-not-revoked"), Into::into);
                self.errors.insert((machine, session_id), error.into());
            }
            return true;
        }
        if let Some((device, _)) = self.policies.remove(request_id) {
            if result.ok {
                self.policy_errors.remove(&device);
            } else {
                let error = (result.error.clone()).map_or_else(|| i18n::text("common-not-changed"), Into::into);
                self.policy_errors.insert(device, error.into());
            }
            return true;
        }
        false
    }

    /// The connection is lost: what was sent is not answered.
    pub(super) fn connection_lost(&mut self) {
        for (_, (machine, session_id, _)) in self.revoking.drain() {
            self.errors.insert((machine, session_id), result_lost().into());
        }
        for (_, (device, _)) in self.policies.drain() {
            self.policy_errors.insert(device, result_lost().into());
        }
    }
}

impl Root {
    /// 「やめさせる」 of a grant on a session's card: its next call is asked for again.
    pub(super) fn revoke_screen(&mut self, machine: &str, session_id: &str, device: &str, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.senju.revoking(machine, session_id).is_some()
            || !live.machines.list.iter().any(|m| m.id == machine && m.connected)
        {
            return;
        }
        let key = (machine.to_owned(), session_id.to_owned());
        let sent = live.send(&ClientToHub::ScreenRevoke {
            request_id: request_id.clone(),
            machine: machine.to_owned(),
            session_id: session_id.to_owned(),
            device: device.to_owned(),
        });
        match sent {
            Ok(()) => {
                live.senju.errors.remove(&key);
                live.senju
                    .revoking
                    .insert(request_id, (key.0, key.1, device.to_owned()));
            }
            Err(e) => _ = live.senju.errors.insert(key, e.to_string().into()),
        }
        cx.notify();
    }

    /// A policy picked on a Senju's card: gasho-hub keeps it and tells every client and gasho-daemon again.
    pub(super) fn set_senju_policy(&mut self, device: &str, policy: SenjuPolicy, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let now = live
            .machines
            .senju
            .iter()
            .flatten()
            .find(|s| s.id == device)
            .map(senju::policy_of);
        if now.is_none_or(|now| now == policy) || live.senju.policy_sending(device).is_some() {
            return;
        }
        let sent = live.send(&ClientToHub::SenjuPolicySet {
            request_id: request_id.clone(),
            device: device.to_owned(),
            policy,
        });
        match sent {
            Ok(()) => {
                live.senju.policy_errors.remove(device);
                live.senju.policies.insert(request_id, (device.to_owned(), policy));
            }
            Err(e) => _ = live.senju.policy_errors.insert(device.to_owned(), e.to_string().into()),
        }
        cx.notify();
    }

    pub(super) fn senju_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && live.senju.result(request_id, result)
        {
            cx.notify();
        }
    }
}

/// The Senjus the 端末 screen and the grant dialog show: none while the trial feature senju is not enabled.
pub(super) fn shown_senju(live: &Live) -> Option<&[SenjuInfo]> {
    gasho_gpui::trial::SENJU.then(|| live.machines.senju.as_deref().unwrap_or_default())
}

/// A small button of the strip (`rounded-md px-1.5 py-0.5 text-[11px] font-medium`).
fn strip_button(id: impl Into<gpui::ElementId>, label: impl Into<SharedString>, enabled: bool) -> gpui::Stateful<Div> {
    let id = id.into();
    let selector = id.clone();
    div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .flex_none()
        .whitespace_nowrap()
        .px(px(6.))
        .py(px(2.))
        .rounded(px(RADIUS_MD))
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
}

/// A session's grants at the foot of its card on the home: each Senju with its level and 「やめさせる」, and
/// 「画面を許す」. Shown only while the session has a grant (the first one comes from the question's
/// 「このセッションのあいだ」), and while the trial feature senju is enabled.
pub(super) fn grants_strip(
    ops: &SenjuOps,
    machine: &MachineInfo,
    s: &SessionInfo,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    if s.screen_grants.is_empty() {
        return None;
    }
    let revoking = ops.revoking(&machine.id, &s.session_id);
    let error = ops.errors.get(&(machine.id.clone(), s.session_id.clone())).cloned();
    let free = machine.connected && revoking.is_none();
    let row = |at: usize, grant: &ScreenGrant| {
        let (machine_id, session_id, device) = (machine.id.clone(), s.session_id.clone(), grant.device.clone());
        let label = i18n::text(if revoking == Some(grant.device.as_str()) {
            "common-sending"
        } else {
            "senju-revoke"
        });
        div()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(6.))
            .child(icon("monitor-smartphone", 14., MUTED_FG()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(alpha(FOREGROUND(), 0xe6))
                    .child(senju::grant_text(grant)),
            )
            .child(
                strip_button(("screen-revoke", at), label, free)
                    .text_color(rgb(RED_400))
                    .hover_now(move |b| if free { b.bg(alpha(RED_500, 0x1a)) } else { b })
                    .when(free, |b| {
                        b.on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.revoke_screen(&machine_id, &session_id, &device, cx);
                        }))
                    }),
            )
    };
    let (machine_id, session_id) = (machine.id.clone(), s.session_id.clone());
    let connected = machine.connected;
    Some(
        div()
            .debug_selector(|| "screen-grants".into())
            .flex()
            .flex_col()
            .gap(px(6.))
            .border_t_1()
            .border_color(overlay(0x0f))
            .px_3()
            .pt_2()
            .pb(px(10.))
            .text_size(px(11.))
            .text_color(MUTED_ON_GRAY())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(s.screen_grants.iter().enumerate().map(|(at, g)| row(at, g))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        strip_button("screen-grant", i18n::text("senju-grant"), connected)
                            .bg(overlay(0x0f))
                            .text_color(FOREGROUND())
                            .hover_now(move |b| if connected { b.bg(overlay(0x1a)) } else { b })
                            .when(connected, |b| {
                                b.on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.open_screen_grant(&machine_id, &session_id, window, cx);
                                }))
                            }),
                    )
                    .when_some(error, |b, error| {
                        b.child(div().min_w_0().text_color(rgb(RED_400)).child(error))
                    }),
            )
            .into_any_element(),
    )
}

/// The dot of how a Senju stands (`SENJU_DOT`).
fn state_dot(state: SenjuState) -> gpui::Hsla {
    match state {
        SenjuState::Ready => rgb(EMERALD_400).into(),
        SenjuState::Offline => NEUTRAL_600().into(),
        SenjuState::Stopped => rgb(RED_400).into(),
        SenjuState::NeedsHuman => rgb(AMBER_400).into(),
    }
}

/// A Senju's card on the 端末 screen: whether it is connected, stopped or waits for the person (its words), the session
/// that operates it, and its policy, which gasho-hub keeps and tells every client and gasho-daemon again once changed.
/// It is headed as a working server's, with the 「…」 that renames it and revokes its registration. From gasho-web's
/// `sm:` (`wide`), its notes are in under its name and its policies two in a row.
#[allow(clippy::too_many_arguments)]
pub(super) fn senju_card(
    live: &Live,
    devices: &devices::Devices,
    together: &super::trial::Together,
    s: &SenjuInfo,
    wide: bool,
    clock: &Clock,
    over: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let state = senju::senju_state(s);
    let sending = live.senju.policy_sending(&s.id);
    let shown = sending.unwrap_or_else(|| senju::policy_of(s));
    let mut parts = vec![match state {
        SenjuState::Offline => i18n::dotted([
            senju::state_text(state).into_owned(),
            cards::last_seen(s.last_seen, |at| clock.relative(at)),
        ]),
        _ => senju::state_text(state).into(),
    }];
    parts.extend(s.platform.as_deref().and_then(senju::platform_text).map(String::from));
    let version = s.version.as_ref().map(|v| format!("gasho-senju {v}"));
    let mut words = i18n::dotted(parts);
    if version.is_some() {
        words.push_str(&i18n::text("common-dot"));
    }
    let id = s.id.clone();
    let stop = devices.stops.stop(format!("senju-policy-{id}"), cx);
    let focus = ScrollFocus {
        handle: stop.focus.clone(),
        layout: stop.scroll().clone(),
    };
    let device = id.clone();
    let radios = Radios::new(
        // While one is sent, another is not taken ([`Root::set_senju_policy`]), but the keys stay on it.
        vec![true; POLICIES.len()],
        POLICIES.iter().position(|policy| policy.id == shown),
        Some(&focus),
        &devices.scroll,
        cx,
        move |this, at, cx| this.set_senju_policy(&device, POLICIES[at].id, cx),
    );
    let option = |at: usize, policy: &senju::Policy| {
        let on = shown == policy.id;
        let enabled = sending.is_none();
        let card = div()
            .id(SharedString::from(format!("senju-policy-{}-{at}", s.id)))
            .debug_selector({
                let id = id.clone();
                move || format!("senju-policy-{id}-{at}")
            })
            .flex()
            .items_start()
            .gap(px(10.))
            .px_3()
            .py_2()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(if on { alpha(PRIMARY(), 0xb3) } else { border() })
            .when(on, |b| b.bg(alpha(PRIMARY(), 0x0f)))
            .when(!enabled, |b| b.opacity(0.6))
            .when(enabled, |b| b.cursor_pointer())
            .child(radio(on).focus_ring(radios.focus(at)).browser_outline())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(6.))
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(i18n::text(policy.label))
                            .when(policy.id == SenjuPolicy::Ask, |b| {
                                b.child(
                                    div()
                                        .tw_text_xs()
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(MUTED_ON_GRAY())
                                        .child(i18n::text("common-default")),
                                )
                            }),
                    )
                    .child(div().tw_text_xs().text_color(MUTED_FG()).child(i18n::text(policy.note))),
            );
        radios.option(at, card)
    };
    let error = live.senju.policy_errors.get(&s.id).cloned();
    let status = div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(6.))
        .child(div().flex_none().size(px(6.)).rounded_full().bg(state_dot(state)))
        .child(
            // As a working server's: 「gasho-senju X」 goes on under the rest where there is no room beside it.
            div()
                .min_w_0()
                .flex()
                .flex_wrap()
                .child(
                    div()
                        .debug_selector(|| format!("senju-state-{}", s.id))
                        .min_w_0()
                        .child(words),
                )
                .children(version.map(|version| {
                    div()
                        .debug_selector(|| format!("senju-version-{}", s.id))
                        .min_w_0()
                        .font_family(MONO)
                        .child(version)
                })),
        );
    cards::card()
        .debug_selector(|| "senju-card".into())
        .child(cards::card_header(
            &s.id,
            "monitor-smartphone",
            s.name.clone(),
            status.into_any_element(),
            super::trial::senju_update_mark(live, s),
            cards::card_menu(live, devices, Some(s.id.as_str()), cx),
            over,
        ))
        .children(cards::notes(
            &format!("senju-{}", s.id),
            (senju::notes(s).into_iter())
                .chain(super::trial::senju_update_notes(live, together, s))
                .collect(),
            wide,
        ))
        .when_some(s.operator.as_ref(), |b, operator| {
            let (before, after) = i18n::around("senju-operator", "session", []);
            b.child(
                div()
                    .debug_selector(|| "senju-operator".into())
                    .flex()
                    .flex_wrap()
                    .border_t_1()
                    .border_color(border())
                    .px_4()
                    .py_2()
                    .text_size(px(13.))
                    .text_color(MUTED_FG())
                    .child(before)
                    .child(
                        div()
                            .text_color(alpha(FOREGROUND(), 0xe6))
                            .child(senju::screen_session_name(operator, &live.machines.list)),
                    )
                    .child(after),
            )
        })
        .child(
            div()
                .border_t_1()
                .border_color(border())
                .px_4()
                .pt(px(10.))
                .pb(px(14.))
                .child(
                    div()
                        .mb_2()
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(i18n::text("senju-policy-heading")),
                )
                .child(
                    div()
                        .grid()
                        .grid_cols(if wide { 2 } else { 1 })
                        .gap(px(6.))
                        .children(POLICIES.iter().enumerate().map(|(at, p)| option(at, p))),
                )
                .when_some(error, |b, error| {
                    b.child(div().mt_2().tw_text_xs().text_color(rgb(RED_400)).child(error))
                }),
        )
        .into_any_element()
}

/// A radio button's circle (`accent-primary`): filled while it is chosen.
pub(super) fn radio(on: bool) -> Div {
    div()
        .flex_none()
        .mt(px(3.))
        .size(px(14.))
        .rounded_full()
        .border_1()
        .border_color(if on { PRIMARY() } else { NEUTRAL_500() })
        .flex()
        .items_center()
        .justify_center()
        .when(on, |b| b.child(div().size(px(6.)).rounded_full().bg(PRIMARY())))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    #[cfg(feature = "canary")]
    use super::super::Link;
    #[cfg(feature = "canary")]
    use super::super::dialogs::Dialog;
    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    #[cfg(feature = "canary")]
    use super::super::tests::hub_event;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::super::{Route, Screen};
    use super::*;

    /// What the app is sent of the Senjus.
    const KINDS: &[&str] = &["permission.answer", "screen.grant", "screen.revoke", "senju.policy.set"];

    // gasho-web's `endWaits`.
    #[test]
    fn what_was_sent_on_a_connection_lost_says_that_its_result_is_not_known() {
        let mut senju = SenjuOps::default();
        let grant = ("m1".to_owned(), "s2".to_owned());
        senju
            .revoking
            .insert("r1".into(), (grant.0.clone(), grant.1.clone(), "d1".into()));
        senju.policies.insert("r2".into(), ("d2".into(), SenjuPolicy::Off));
        senju.connection_lost();
        assert!(senju.revoking.is_empty() && senju.policies.is_empty());
        assert_eq!(senju.errors[&grant], &*result_lost());
        assert_eq!(senju.policy_errors["d2"], &*result_lost());
    }

    /// DELL-PC, which the session s2 operates, and mac, which no session may use.
    fn devices() -> Value {
        json!([
            {
                "id": "d1", "name": "DELL-PC", "connected": true, "platform": "windows", "version": "0.1.0",
                "screens": [{"id": "0", "width": 1920, "height": 1080, "primary": true}], "policy": "ask",
                "operator": {"machine": "m1", "sessionId": "s2", "name": "build"}
            },
            {"id": "d2", "name": "mac", "connected": true, "screens": [], "policy": "off"}
        ])
    }

    /// A window on `route`, with the session s1 (`session`) of the machine m1 and the Senjus of [`devices`], connected to
    /// a hub: what it is sent of [`KINDS`], one by one.
    fn window(
        app: &mut TestAppContext,
        route: Route,
        session: Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value) {
        let (url, next) = ws_hub(KINDS);
        let mut fields = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "name": "画面を試す"});
        fields
            .as_object_mut()
            .unwrap()
            .extend(session.as_object().unwrap().clone());
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![
                serde_json::from_value(json!({
                    "id": "m1", "name": "box", "connected": true, "sessions": [fields]
                }))
                .expect("a machine"),
            ]
            .into();
            live.machines.senju = Some(serde_json::from_value(devices()).expect("the Senjus"));
            if matches!(route, Route::Session { .. }) {
                live.follow_open_session();
            } else {
                live.detail = None;
            }
            live.route = route;
            root
        });
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            root.sync_forms(cx);
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        draw(&root, cx);
        (root, cx, next)
    }

    fn session_route() -> Route {
        Route::Session {
            machine: "m1".into(),
            session_id: "s1".into(),
        }
    }

    fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    /// The fields of `wire`, besides its `requestId`.
    #[cfg(feature = "canary")]
    fn fields(wire: &Value) -> Value {
        let mut wire = wire.clone();
        let request_id = wire.as_object_mut().unwrap().remove("requestId");
        assert!(request_id.is_some_and(|id| id.is_string()), "a requestId");
        wire
    }

    /// A question of a screen tool, which `screen` asks.
    fn asking(screen: Value) -> Value {
        json!({
            "status": "waiting",
            "permissionRequests": [{
                "id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}", "summary": "DELL-PC",
                "always": "このセッションのあいだ、画面を見る", "screen": screen
            }]
        })
    }

    fn view() -> Value {
        json!({"device": "d1", "deviceName": "DELL-PC", "level": "view"})
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_question_of_a_screen_tool_is_allowed_this_once(app: &mut TestAppContext) {
        let (_root, cx, next) = window(app, session_route(), asking(view()));
        assert!(drawn(cx, "screen-card"));
        assert!(!drawn(cx, "permission-card"));
        assert!(!drawn(cx, "screen-note"), "viewing says nothing more");
        click(cx, "screen-allow-0");
        let wire = next();
        assert_eq!(wire["type"], "permission.answer");
        assert_eq!(wire["permissionId"], "p1");
        assert_eq!(wire["decision"], "allow");
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_question_of_a_screen_tool_is_allowed_for_the_session(app: &mut TestAppContext) {
        let (_root, cx, next) = window(app, session_route(), asking(view()));
        click(cx, "screen-always-0");
        let wire = next();
        assert_eq!(wire["decision"], "always");
        assert_eq!(wire.get("message"), None);
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_question_of_a_screen_tool_is_refused_with_what_is_told_to_the_agent(app: &mut TestAppContext) {
        let (_root, cx, next) = window(app, session_route(), asking(view()));
        click(cx, "screen-deny-0");
        assert!(!drawn(cx, "screen-allow-0"), "the field takes the buttons' place");
        cx.simulate_input("今は画面を触らないで");
        click(cx, "screen-refuse-0");
        let wire = next();
        assert_eq!(wire["decision"], "deny");
        assert_eq!(wire["message"], "今は画面を触らないで");
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_question_of_a_screen_tool_is_refused_without_words(app: &mut TestAppContext) {
        let (_root, cx, next) = window(app, session_route(), asking(view()));
        click(cx, "screen-deny-0");
        click(cx, "screen-refuse-0");
        let wire = next();
        assert_eq!(wire["decision"], "deny");
        assert_eq!(wire.get("message"), None);
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn operating_a_senju_another_session_operates_only_moves_it(app: &mut TestAppContext) {
        let screen = json!({
            "device": "d1", "deviceName": "DELL-PC", "level": "operate",
            "holder": {"machine": "m1", "sessionId": "s2", "name": "build"}
        });
        let (_root, cx, next) = window(app, session_route(), asking(screen));
        assert!(!drawn(cx, "screen-allow-0"), "this once is not offered");
        assert!(drawn(cx, "screen-note"), "the session that operates it is named");
        click(cx, "screen-always-0");
        let wire = next();
        assert_eq!(wire["decision"], "always");
    }

    // Gasho has no senju.
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn off_a_question_of_a_screen_tool_is_any_other_permission(app: &mut TestAppContext) {
        let (_root, cx, next) = window(app, session_route(), asking(view()));
        assert!(!drawn(cx, "screen-card"));
        assert!(drawn(cx, "permission-card"));
        click(cx, "allow-0");
        assert_eq!(next()["decision"], "allow");
    }

    fn granted() -> Value {
        json!({"screenGrants": [{"device": "d1", "deviceName": "DELL-PC", "level": "view"}]})
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_grant_on_a_sessions_card_is_taken_back(app: &mut TestAppContext) {
        let (root, cx, next) = window(app, Route::Home, granted());
        assert!(drawn(cx, "screen-grants"));
        click(cx, "screen-revoke-0");
        let wire = next();
        assert_eq!(
            fields(&wire),
            json!({"type": "screen.revoke", "machine": "m1", "sessionId": "s1", "device": "d1"})
        );
        // Refused: the card says why.
        let event = hub_event(json!({
            "type": "command.result", "requestId": wire["requestId"], "machine": "m1",
            "result": {"ok": false, "error": "もう許していません"}
        }));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        draw(&root, cx);
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("connected")
            };
            assert_eq!(
                live.senju
                    .errors
                    .get(&("m1".to_owned(), "s1".to_owned()))
                    .map(|e| e.as_ref()),
                Some("もう許していません")
            );
        });
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_session_is_granted_a_senju_from_its_card_moving_it_from_the_one_that_operates_it(app: &mut TestAppContext) {
        let (root, cx, next) = window(app, Route::Home, granted());
        click(cx, "screen-grant");
        let dialog = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!("connected")
                };
                match live.dialog(cx) {
                    Some(Dialog::ScreenGrant(d)) => Some((d.device.clone(), d.level)),
                    _ => None,
                }
            })
        };
        assert_eq!(
            dialog(&root, cx),
            Some((Some("d1".to_owned()), gasho_gpui::state::ScreenLevel::View)),
            "the first Senju that can be used, to view"
        );
        click(cx, "screen-grant-device-d2");
        assert_eq!(
            dialog(&root, cx).and_then(|d| d.0),
            Some("d1".to_owned()),
            "one that is not to be used is not picked"
        );
        assert!(!drawn(cx, "screen-grant-move"));
        click(cx, "screen-grant-level-operate");
        assert!(drawn(cx, "screen-grant-move"), "s2 operates it");
        click(cx, "screen-grant-confirm");
        let wire = next();
        assert_eq!(
            fields(&wire),
            json!({"type": "screen.grant", "machine": "m1", "sessionId": "s1", "device": "d1", "level": "operate"})
        );
        let event = hub_event(json!({
            "type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": {"ok": true}
        }));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        draw(&root, cx);
        assert_eq!(dialog(&root, cx), None, "granted, the dialog closes");
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_session_without_grants_has_no_strip(app: &mut TestAppContext) {
        let (_root, cx, _next) = window(app, Route::Home, json!({}));
        assert!(!drawn(cx, "screen-grants"));
    }

    // Gasho has no senju.
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn off_a_sessions_grants_are_not_shown(app: &mut TestAppContext) {
        let (_root, cx, _next) = window(app, Route::Home, granted());
        assert!(!drawn(cx, "screen-grants"));
    }

    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_senjus_policy_is_picked_on_the_devices_screen(app: &mut TestAppContext) {
        let (root, cx, next) = window(app, Route::Devices, json!({}));
        // Tall enough for the Senjus' cards, under the pairing and the updates.
        cx.simulate_resize(size(px(1200.), px(2400.)));
        draw(&root, cx);
        assert!(drawn(cx, "senju-section"));
        assert!(drawn(cx, "senju-operator"), "DELL-PC is operated by s2");
        click(cx, "senju-policy-d1-1");
        // The policy it has: nothing is sent.
        click(cx, "senju-policy-d1-2");
        let wire = next();
        assert_eq!(
            fields(&wire),
            json!({"type": "senju.policy.set", "device": "d1", "policy": "view"})
        );
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("connected")
            };
            assert_eq!(
                live.senju.policy_sending("d1"),
                Some(SenjuPolicy::View),
                "shown meanwhile"
            );
        });
        let event = hub_event(json!({"type": "server.result", "requestId": wire["requestId"], "result": {"ok": true}}));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        draw(&root, cx);
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("connected")
            };
            assert_eq!(live.senju.policy_sending("d1"), None);
        });
        click(cx, "senju-policy-d2-0");
        // mac's is off already; operating:
        click(cx, "senju-policy-d2-3");
        assert_eq!(next()["policy"], "operate");
    }

    // gasho-web's policies are the radio buttons of one name for each Senju: Tab comes to them once, at the one it has,
    // and an arrow picks the next, round the ends.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn tab_comes_once_to_a_senjus_policies_and_the_arrows_pick_among_them(app: &mut TestAppContext) {
        use super::super::tab_stops::session_tests::{at, press_and_let_go, tab, tab_to};

        let (root, cx, next) = window(app, Route::Devices, json!({}));
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(size(px(1200.), px(2400.)));
        draw(&root, cx);
        let sending = |root: &Entity<Root>, cx: &mut VisualTestContext, device: &str| {
            root.read_with(cx, |root, _| match &root.screen {
                Screen::Connected(live) => live.senju.policy_sending(device),
                _ => unreachable!("connected"),
            })
        };
        // With the focus on none of them, the keys pick none.
        for key in ["enter", "space", "down"] {
            press_and_let_go(&root, cx, key);
            assert_eq!(sending(&root, cx, "d1"), None, "{key}");
            assert_eq!(sending(&root, cx, "d2"), None, "{key}");
        }

        tab(&root, cx, false);
        let first = at(&root, cx);
        let mut gone = vec![first.clone()];
        loop {
            tab(&root, cx, false);
            let now = at(&root, cx);
            if now == first {
                break;
            }
            gone.push(now);
            assert!(gone.len() < 100, "Tab does not come round: {gone:?}");
        }
        let groups: Vec<&String> = gone
            .iter()
            .filter(|at| at.starts_with("devices:senju-policy-"))
            .collect();
        assert_eq!(
            groups,
            ["devices:senju-policy-d1", "devices:senju-policy-d2"],
            "{gone:?}"
        );

        tab_to(&root, cx, "devices:senju-policy-d1");
        press_and_let_go(&root, cx, "down");
        assert_eq!(
            fields(&next()),
            json!({"type": "senju.policy.set", "device": "d1", "policy": "view"})
        );
        assert_eq!(sending(&root, cx, "d1"), Some(SenjuPolicy::View));
        assert_eq!(at(&root, cx), "devices:senju-policy-d1", "on the one picked");
        tab_to(&root, cx, "devices:senju-policy-d2");
        press_and_let_go(&root, cx, "up");
        assert_eq!(
            fields(&next()),
            json!({"type": "senju.policy.set", "device": "d2", "policy": "operate"}),
            "round from the first to the last"
        );
    }

    #[cfg(feature = "canary")]
    /// The 端末 screen of [`window`], tall enough for the Senjus' cards under the pairing and the updates.
    fn devices_screen(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx, _next) = window(app, Route::Devices, json!({}));
        cx.simulate_resize(size(px(1200.), px(2400.)));
        draw(&root, cx);
        (root, cx)
    }

    #[cfg(feature = "canary")]
    fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    #[cfg(feature = "canary")]
    /// The window `width` wide, tall enough for the Senjus' cards, drawn in the room it leaves.
    fn resize(root: &Entity<Root>, cx: &mut VisualTestContext, width: f32) {
        cx.simulate_resize(size(px(width), px(2400.)));
        draw(root, cx);
        draw(root, cx);
    }

    // gasho-web's `Notes`, as the other cards have them: what a Senju waits for the person to do is in amber words, not
    // in a box, in under its name from 640px (`sm:pl-12`) and at the card's padding (`px-4`) below it.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_senjus_notes_are_its_cards_words_in_under_its_name_as_the_others(app: &mut TestAppContext) {
        let (root, cx) = devices_screen(app);
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen
                && let Some(senju) = live.machines.senju.as_mut()
            {
                senju[0].needs_human = Some("UAC の確認に答えてください".into());
            }
        });
        for (width, indent) in [(1200., 32.), (639., 0.)] {
            resize(&root, cx, width);
            let (note, option) = (bounds(cx, "senju-d1-note-0"), bounds(cx, "senju-policy-d1-0"));
            assert_eq!(
                note.left() - option.left(),
                px(indent),
                "{width}px wide: the note from {note:?}, the first policy from {option:?}"
            );
        }
    }

    // gasho-web's `SenjuCard`: 「gasho-senju X」 goes on under its state where the card is too narrow for both, as a
    // working server's version does, and is not cut.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_senjus_version_goes_under_its_state_where_the_card_is_too_narrow_for_both(app: &mut TestAppContext) {
        let (root, cx) = devices_screen(app);
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen
                && let Some(senju) = live.machines.senju.as_mut()
            {
                senju[0].version = Some("0.1.0-canary.20261222.1".into());
            }
        });
        for (width, wraps) in [(1200., false), (360., true)] {
            resize(&root, cx, width);
            let (state, version) = (bounds(cx, "senju-state-d1"), bounds(cx, "senju-version-d1"));
            assert_eq!(
                version.top() >= state.bottom(),
                wraps,
                "{width}px wide: {version:?} after {state:?}"
            );
            let card = bounds(cx, "senju-card");
            assert!(
                version.right() < card.right(),
                "{width}px wide: {version:?} in {card:?}"
            );
        }
    }

    // gasho-web's `grid gap-1.5 sm:grid-cols-2`: the policies two in a row from 640px, one under another below it.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_senjus_policies_lie_two_in_a_row_from_640px_and_one_under_another_below_it(app: &mut TestAppContext) {
        let (root, cx) = devices_screen(app);
        for width in [640., 1200.] {
            resize(&root, cx, width);
            let (first, second) = (bounds(cx, "senju-policy-d1-0"), bounds(cx, "senju-policy-d1-1"));
            assert_eq!(first.top(), second.top(), "{width}px wide");
            assert_eq!(second.left() - first.right(), px(6.), "{width}px wide");
        }
        resize(&root, cx, 639.);
        let policies: Vec<_> = [
            "senju-policy-d1-0",
            "senju-policy-d1-1",
            "senju-policy-d1-2",
            "senju-policy-d1-3",
        ]
        .into_iter()
        .map(|selector| bounds(cx, selector))
        .collect();
        for pair in policies.windows(2) {
            assert_eq!(pair[0].left(), pair[1].left(), "one column: {pair:?}");
            assert_eq!(pair[1].top() - pair[0].bottom(), px(6.), "one under another: {pair:?}");
        }
    }

    // gasho-web's 「Senju」 section: headed as the others (`SectionHeading`), and while the Gasho server cannot be
    // reached, saying it shows them once it can (`NOTE_BOX`) in their cards' place.
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn the_senju_section_is_headed_as_the_others_and_offline_says_it_shows_them_once_connected(
        app: &mut TestAppContext,
    ) {
        let (root, cx) = devices_screen(app);
        let (senju, browsers) = (
            cx.debug_bounds("devices-heading-senju")
                .expect("the Senjus' heading is drawn"),
            cx.debug_bounds("devices-heading-browsers")
                .expect("the browsers' heading is drawn"),
        );
        assert_eq!((senju.left(), senju.size), (browsers.left(), browsers.size));
        assert!(drawn(cx, "senju-card"));
        assert!(!drawn(cx, "senju-offline"));
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen {
                live.link = Link::Reconnecting;
            }
        });
        draw(&root, cx);
        assert!(drawn(cx, "senju-section"));
        assert!(drawn(cx, "senju-offline"));
        assert!(!drawn(cx, "senju-card"));
    }

    #[cfg(feature = "canary")]
    /// The device of the dialog open, and what it is to do; with its kind, where that dialog says it.
    fn device_dialog(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
    ) -> Option<(&'static str, String, Option<String>, String)> {
        root.read_with(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("connected")
            };
            match live.dialog(cx) {
                Some(Dialog::DeviceRename(d, _)) => Some(("rename", d.id.clone(), None, d.name.clone())),
                Some(Dialog::DeviceRevoke(d)) => Some(("revoke", d.id.clone(), Some(d.kind.clone()), d.name.clone())),
                _ => None,
            }
        })
    }

    // gasho-web's `SenjuCard`, headed by `CardHeader` with its 「…」: renaming the Senju and revoking its registration, as
    // any device's. One not listed among the devices is taken as a Senju by its name (`{ id, kind: "senju", name }`).
    #[cfg(feature = "canary")]
    #[gpui::test]
    fn a_senjus_card_menu_renames_it_and_revokes_its_registration(app: &mut TestAppContext) {
        let (root, cx) = devices_screen(app);
        let senju =
            |action, kind: Option<&str>| Some((action, "d1".to_owned(), kind.map(str::to_owned), "DELL-PC".to_owned()));
        click(cx, "devices-card-menu-d1");
        cx.simulate_keystrokes("down enter");
        draw(&root, cx);
        assert_eq!(device_dialog(&root, cx), senju("rename", None));
        root.update(cx, |root, cx| root.close_modal(cx));
        draw(&root, cx);
        click(cx, "devices-card-menu-d1");
        cx.simulate_keystrokes("down down enter");
        draw(&root, cx);
        assert_eq!(device_dialog(&root, cx), senju("revoke", Some("senju")));
    }

    // Gasho has no senju.
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn off_the_devices_screen_shows_no_senju(app: &mut TestAppContext) {
        let (_root, cx, _next) = window(app, Route::Devices, json!({}));
        assert!(!drawn(cx, "senju-section"));
    }
}
