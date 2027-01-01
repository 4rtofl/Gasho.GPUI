// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Adding an account of a kind to a working server, from its 「＋」 or a row's 「ログイン」 (unified-accounts), as
//! gasho-web's `AddDialog` (`components/unified-accounts.tsx`) does: the steps of an agent's login, started as it
//! opens (or the one under way taken up) and cancelled if it closes before it is done; or an API connection's form,
//! whose key is sent once, to the working server, and not kept here once it is added.

use crate::ui::theme::{HIGHLIGHT, RED_400, alpha, rgb};
use std::collections::HashSet;
use std::ops::Index;
use std::time::Duration;

use gasho_gpui::api_account::{self, ApiForm};
use gasho_gpui::i18n;
use gasho_gpui::state::{AccountLogin, AgentAccount, ApiKey, ClientToHub, CommandResult, MachineInfo};
use gpui::{App, ClipboardItem, Context, Entity, Focusable, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::accounts::unified::{Provider, provider_mark};
use super::super::accounts::{account_name, primary_button, small_button, spaced};
use super::super::anim::{self, HoverColors, HoverColorsExt, Slots};
use super::super::icons::icon;
use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::stepper::{self, Step, StepState};
use super::super::theme::*;
use super::{Control, Dialog, DialogFocus, Root, Screen, Stop, lost, pressable_button, primary, secondary, sent_field};

/// How long the answers are waited for (gasho-web's `LOGIN_START_WAIT_MS`, `LOGIN_CODE_WAIT_MS`, `ACCOUNT_WAIT_MS`).
const START_WAIT: Duration = Duration::from_secs(25);
const CODE_WAIT: Duration = Duration::from_secs(45);
const API_WAIT: Duration = Duration::from_secs(30);
/// How long the account logged in is waited for once the login has ended, to name it.
const NAMED_WAIT: Duration = Duration::from_secs(3);

/// A field of the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddField {
    /// The code a login shows, pasted here.
    Code,
    /// An API connection's name, URL, model, context and key.
    Name,
    Url,
    Model,
    Tokens,
    Key,
}

impl AddField {
    pub(in crate::ui) const ALL: [Self; 6] = [Self::Code, Self::Name, Self::Url, Self::Model, Self::Tokens, Self::Key];
    /// An API connection's form, in the order Tab goes through it.
    pub(super) const API: [Self; 5] = [Self::Name, Self::Url, Self::Model, Self::Tokens, Self::Key];
}

/// The fields of the dialog, by [`AddField`]: the accounts' ([`super::super::accounts::AccountsView`]), which the dialog
/// open has.
#[derive(Clone)]
pub struct AddFields {
    code: Entity<TextInput>,
    name: Entity<TextInput>,
    url: Entity<TextInput>,
    model: Entity<TextInput>,
    tokens: Entity<TextInput>,
    key: Entity<TextInput>,
}

impl Index<AddField> for AddFields {
    type Output = Entity<TextInput>;

    fn index(&self, field: AddField) -> &Entity<TextInput> {
        match field {
            AddField::Code => &self.code,
            AddField::Name => &self.name,
            AddField::Url => &self.url,
            AddField::Model => &self.model,
            AddField::Tokens => &self.tokens,
            AddField::Key => &self.key,
        }
    }
}

impl AddFields {
    pub(in crate::ui) fn new(cx: &mut App) -> Self {
        Self {
            code: cx.new(|cx| TextInput::new(false, "", Placeholder::Text("app-login-code"), cx).small_code()),
            name: cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("app-api-name"), cx)
                    .form()
                    .max_len(api_account::MAX_NAME)
            }),
            url: cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("accounts-api-url"), cx)
                    .form()
                    .mono()
            }),
            model: cx.new(|cx| {
                TextInput::new(false, "", "qwen3-coder-480b", cx)
                    .form()
                    .mono()
                    .max_len(api_account::MAX_MODEL)
            }),
            tokens: cx.new(|cx| TextInput::new(false, "", "200000", cx).form().mono()),
            key: cx.new(|cx| TextInput::new(false, "", "", cx).form().mono().right_room(36.)),
        }
    }

    pub(in crate::ui) fn iter(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        AddField::ALL.into_iter().map(|field| &self[field])
    }

    fn text(&self, field: AddField, cx: &App) -> String {
        self[field].read(cx).text().trim().to_owned()
    }

    fn set_text(&self, field: AddField, text: &str, cx: &mut App) {
        self[field].update(cx, |input, cx| input.set_text(text, cx));
    }

    /// Whether 「登録する」 can be pressed: the name, the URL, the model and the key are written.
    fn api_ready(&self, cx: &App) -> bool {
        [&self.name, &self.url, &self.model, &self.key]
            .into_iter()
            .map(|field| field.read(cx))
            .all(|field| !field.text().trim().is_empty() && !field.is_composing())
    }
}

/// What was added, as the dialog says it at its end.
#[derive(Clone, Debug, PartialEq)]
pub struct Added {
    pub name: String,
    /// Its kind, and its plan or model.
    pub detail: String,
}

impl Added {
    fn of(provider: Provider, account: Option<&AgentAccount>) -> Self {
        let plan = account.and_then(|a| match provider {
            Provider::Api => a.api.as_ref().map(|api| api.model.clone()),
            _ => super::super::accounts::plan_label(a.plan.as_deref()),
        });
        Self {
            name: account.map_or_else(|| provider.name().into_owned(), |a| account_name(a).into_owned()),
            detail: i18n::in_a_row([Some(provider.name().into_owned()), plan].into_iter().flatten()),
        }
    }
}

pub struct AccountAdd {
    pub machine: String,
    pub machine_name: String,
    pub provider: Provider,
    /// The accounts there were as it opened: one more is the one logged in.
    before: HashSet<String>,
    /// The login gasho-daemon tells, as the working server was last told, and the one this dialog started.
    told: Option<AccountLogin>,
    started: Option<AccountLogin>,
    /// gasho-daemon told the login: once it no longer does, it has ended.
    was_told: bool,
    /// The account that was not there as it opened.
    fresh: Option<Added>,
    /// `account.login.start` not answered yet, and why it failed.
    start_request: Option<String>,
    start_error: Option<String>,
    /// The page was opened, or its URL copied, or a code typed: the next step is the one now.
    opened: bool,
    code_request: Option<String>,
    code_ok: bool,
    code_error: Option<String>,
    /// The account logged in was waited for a little, and did not come: the kind is named in its place.
    waited: bool,
    waiting: bool,
    /// `account.api.add` not answered yet, with what was typed, and why it failed.
    api_request: Option<(String, ApiForm)>,
    api_error: Option<String>,
    pub(super) key_shown: bool,
    /// What was added: shown in place of the steps or the form.
    pub added: Option<Added>,
    /// What was added was said under the working server's rows.
    reported: bool,
}

impl AccountAdd {
    pub fn new(machine: &MachineInfo, provider: Provider) -> Self {
        let known = machine.agent_accounts(provider.agent());
        let told = known.and_then(|a| a.login.clone());
        Self {
            machine: machine.id.clone(),
            machine_name: machine.name.clone(),
            provider,
            before: known
                .into_iter()
                .flat_map(|a| &a.accounts)
                .map(|a| a.id.clone())
                .collect(),
            was_told: told.is_some(),
            told,
            started: None,
            fresh: None,
            start_request: None,
            start_error: None,
            opened: false,
            code_request: None,
            code_ok: false,
            code_error: None,
            waited: false,
            waiting: false,
            api_request: None,
            api_error: None,
            key_shown: false,
            added: None,
            reported: false,
        }
    }

    fn api(&self) -> bool {
        self.provider == Provider::Api
    }

    /// The login under way: told by gasho-daemon, or the one started here.
    fn login(&self) -> Option<&AccountLogin> {
        self.told.as_ref().or(self.started.as_ref())
    }

    /// Whether the login has ended: its code worked, or gasho-daemon no longer tells it once it did or listed one more.
    fn finished(&self) -> bool {
        self.code_ok || (self.told.is_none() && (self.fresh.is_some() || self.was_told))
    }

    /// The working server was told again.
    pub(in crate::ui) fn sync(&mut self, machines: &[MachineInfo]) {
        if self.api() {
            return;
        }
        let Some(m) = machines.iter().find(|m| m.id == self.machine) else {
            return;
        };
        let known = m.agent_accounts(self.provider.agent());
        self.told = known.and_then(|a| a.login.clone());
        self.was_told |= self.told.is_some();
        self.fresh = known
            .into_iter()
            .flat_map(|a| &a.accounts)
            .find(|a| !self.before.contains(&a.id) && a.api.is_none())
            .map(|a| Added::of(self.provider, Some(a)));
        self.settle();
    }

    /// Once the login has ended, what was added: the account logged in, or after a little the kind.
    fn settle(&mut self) {
        if self.added.is_some() || !self.finished() {
            return;
        }
        if let Some(fresh) = &self.fresh {
            self.added = Some(fresh.clone());
        } else if self.waited {
            self.added = Some(Added::of(self.provider, None));
        }
    }

    /// Whether something waits for its answer: the form being sent stays open.
    pub fn busy(&self) -> bool {
        self.api_request.is_some()
    }

    /// The form was sent, and nothing answers it.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn wait_for_test(&mut self) {
        let form = api_account::checked("社内", "https://api.example.com", "qwen3", "").expect("a form");
        self.api_request = Some(("r1".into(), form));
    }

    pub(super) fn connection_lost(&mut self) {
        if self.start_request.take().is_some() {
            self.start_error = Some(lost().into());
        }
        if self.code_request.take().is_some() {
            self.code_error = Some(lost().into());
        }
        if self.api_request.take().is_some() {
            self.api_error = Some(lost().into());
        }
    }

    /// The fields it shows, in the order Tab goes through them.
    fn fields(&self) -> &'static [AddField] {
        match (&self.added, self.api()) {
            (Some(_), _) => &[],
            (None, true) => &AddField::API,
            (None, false) if self.login().is_some_and(|l| l.needs_code) => &[AddField::Code],
            (None, false) => &[],
        }
    }

    /// Whether something is written in the API connection's form, which opens empty and is not added yet.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(in crate::ui) fn form_written(&self, inputs: &AddFields, cx: &App) -> bool {
        self.api() && (self.fields().iter()).any(|&field| !inputs.text(field, cx).is_empty())
    }

    /// Whether 「送る」 sends the code written in `field`.
    fn can_send(&self, online: bool, field: &TextInput) -> bool {
        self.login().is_some()
            && online
            && self.code_request.is_none()
            && !field.text().trim().is_empty()
            && !field.is_composing()
    }

    /// Whether 「登録する」 sends the form.
    fn can_add(&self, online: bool, inputs: &AddFields, cx: &App) -> bool {
        inputs.api_ready(cx) && !self.busy() && online
    }

    /// What Tab goes through, in the order it shows, each with whether it can be used now.
    pub(super) fn stops(&self, online: bool, inputs: &AddFields, cx: &App) -> Vec<(Stop, bool)> {
        let control = |c: Control, usable: bool| (Stop::Control(c), usable);
        let free = !self.busy();
        let mut stops = vec![control(Control::Close, free)];
        if self.added.is_some() {
            stops.push(control(Control::Confirm, true));
            return stops;
        }
        let fields = self.fields().iter().map(|&field| (Stop::AccountAdd(field), free));
        if self.api() {
            stops.extend(fields);
            stops.push(control(Control::AccountKeyShown, true));
            stops.push(control(Control::Cancel, free));
            stops.push(control(Control::Confirm, self.can_add(online, inputs, cx)));
            return stops;
        }
        let login = self.login();
        if self.start_error.is_some() {
            stops.push(control(Control::AccountRestart, online));
        } else if let Some(login) = login {
            if opens(login) {
                stops.push(control(Control::AccountPage, true));
            }
            stops.push(control(Control::AccountCopy, true));
        }
        match login {
            Some(login) if !login.needs_code => {
                if login.user_code.is_some() {
                    stops.push(control(Control::AccountDeviceCode, true));
                }
            }
            _ => {
                stops.extend(fields);
                let can_send = self.can_send(online, inputs.code.read(cx));
                stops.push(control(Control::AccountSend, can_send));
            }
        }
        stops.push(control(Control::Cancel, true));
        stops
    }

    /// The answer to `request_id`, if it is one of its own.
    fn answered(&mut self, machines: &[MachineInfo], request_id: &str, result: &CommandResult) -> bool {
        if self.start_request.take_if(|r| r == request_id).is_some() {
            match &result.login {
                Some(login) if result.ok => self.started = Some(login.clone()),
                _ => {
                    self.start_error = Some(
                        result
                            .error
                            .clone()
                            .unwrap_or_else(|| i18n::text("accounts-login-not-started").into()),
                    )
                }
            }
        } else if self.code_request.take_if(|r| r == request_id).is_some() {
            if result.ok {
                self.code_ok = true;
                self.code_error = None;
            } else {
                self.code_error = Some(
                    result
                        .error
                        .clone()
                        .unwrap_or_else(|| i18n::text("accounts-code-refused").into()),
                );
            }
        } else if let Some((_, form)) = self.api_request.take_if(|(r, _)| r == request_id) {
            if !result.ok {
                self.api_error =
                    Some((result.error.clone()).unwrap_or_else(|| i18n::text("common-not-registered").into()));
                return true;
            }
            // Its name and model come with the next capabilities: what was typed until then.
            let listed = machines
                .iter()
                .find(|m| m.id == self.machine)
                .and_then(|m| m.agent_accounts(self.provider.agent()))
                .and_then(|a| a.accounts.iter().find(|a| Some(&a.id) == result.account.as_ref()))
                .filter(|a| a.api.is_some());
            self.added = Some(match listed {
                Some(a) => Added::of(Provider::Api, Some(a)),
                None => Added {
                    name: form.name,
                    detail: i18n::in_a_row([Provider::Api.name().as_ref(), &form.model]),
                },
            });
        } else {
            return false;
        }
        self.settle();
        true
    }
}

/// Whether the page of `login` is one to open: https, on a host.
pub(in crate::ui) fn opens(login: &AccountLogin) -> bool {
    url::Url::parse(&login.url).is_ok_and(|u| u.scheme() == "https" && u.has_host())
}

/// The dialog: its kind's mark and title, where it is saved, then what was added, the API form or the login's steps.
pub(super) fn render(
    d: &AccountAdd,
    inputs: &AddFields,
    online: bool,
    focus: &DialogFocus,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let title = if d.api() {
        i18n::text("accounts-add-api-title").into()
    } else {
        i18n::text_with("accounts-add-title", [("provider", d.provider.name().into())])
    };
    let busy = d.busy();
    let header = div()
        .flex()
        .items_start()
        .gap(px(10.))
        .child(provider_mark(d.provider, 20.).mt(px(2.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().tw_text_base().font_weight(FontWeight::SEMIBOLD).child(title))
                .child(
                    div()
                        .mt(px(2.))
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(i18n::text_with(
                            "accounts-add-saved-on",
                            [("machine", d.machine_name.as_str().into())],
                        )),
                ),
        )
        .child(pressable_button(
            div()
                .id("account-add-close")
                .mt(px(-4.))
                .mr(px(-4.))
                .size_7()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_MD))
                .when(busy, |b| b.opacity(0.4))
                .hover_colors(HoverColors::default().bg(
                    alpha(HIGHLIGHT(), 0),
                    if busy { alpha(HIGHLIGHT(), 0) } else { HIGHLIGHT() },
                ))
                .when(!busy, |b| b.cursor_pointer())
                .child(icon("x", 16., MUTED_FG())),
            focus.get(&Control::Close),
            !busy,
            cx,
            |this, _, cx| this.close_modal(cx),
        ));
    let body = if let Some(added) = &d.added {
        render_added(added, focus, cx).into_any_element()
    } else if d.api() {
        render_api(d, inputs, online, focus, cx).into_any_element()
    } else {
        render_login(d, &inputs.code, online, focus, layer, cx).into_any_element()
    };
    div().flex().flex_col().child(header).child(div().mt_5().child(body))
}

fn render_added(added: &Added, focus: &DialogFocus, cx: &Context<Root>) -> gpui::Div {
    div()
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .p_3()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .child(
                    div()
                        .size_7()
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(FOREGROUND())
                        .child(icon("check", 14., BACKGROUND())),
                )
                .child(
                    div()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child(added.name.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(i18n::text_with(
                                    "accounts-add-done",
                                    [("detail", added.detail.as_str().into())],
                                )),
                        ),
                ),
        )
        .child(div().mt_5().flex().justify_end().child(pressable_button(
            primary("account-add-done", i18n::text("common-close"), true),
            focus.get(&Control::Confirm),
            true,
            cx,
            |this, _, cx| this.close_modal(cx),
        )))
}

/// The login's steps (gasho-web's `LoginFlow`): the page, then the code pasted here (Claude Code, Antigravity), or
/// Codex's device code and the wait for it to end.
fn render_login(
    d: &AccountAdd,
    code: &Entity<TextInput>,
    online: bool,
    focus: &DialogFocus,
    layer: &Slots,
    cx: &Context<Root>,
) -> gpui::Div {
    let antigravity = d.provider == Provider::Antigravity;
    let login = d.login();
    let actions = if let Some(error) = d.start_error.clone() {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(div().w_full().tw_text_xs().text_color(rgb(RED_400)).child(error))
            .child(pressable_button(
                small_button("account-add-restart", i18n::text("accounts-login-again"), None, online),
                focus.get(&Control::AccountRestart),
                online,
                cx,
                |this, _, cx| this.start_account_login(cx),
            ))
    } else if let Some(l) = login {
        let link = opens(l);
        let url = l.url.clone();
        let copy = l.url.clone();
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .when(link, |b| {
                b.child(pressable_button(
                    primary_button(
                        "account-add-page",
                        i18n::text("accounts-open-login-page"),
                        Some(icon("external-link", 12., PRIMARY_FG()).into_any_element()),
                        true,
                    ),
                    focus.get(&Control::AccountPage),
                    true,
                    cx,
                    move |this, _, cx| {
                        cx.open_url(&url);
                        this.account_add_opened(cx);
                    },
                ))
            })
            .when(!link, |b| {
                b.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(MONO)
                        .tw_text_xs()
                        .child(l.url.clone()),
                )
            })
            .child(pressable_button(
                small_button(
                    "account-add-copy",
                    i18n::text("accounts-copy-url"),
                    Some(icon("copy", 12., FOREGROUND()).into_any_element()),
                    true,
                )
                .tooltip(super::super::tooltip::text(l.url.clone())),
                focus.get(&Control::AccountCopy),
                true,
                cx,
                move |this, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                    this.account_add_opened(cx);
                },
            ))
    } else {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(
                anim::spinner("account-add-starting", "loader-circle", 12., MUTED_FG())
                    .over(layer)
                    .into_any_element(),
            )
            .child(i18n::text("accounts-login-starting"))
    };
    let page = Step {
        title: i18n::text(if antigravity {
            "accounts-step-google"
        } else {
            "accounts-step-page"
        })
        .into(),
        state: if d.opened {
            StepState::Complete
        } else {
            StepState::Current
        },
        description: Some(div().mt_2().child(actions).into_any_element()),
        opens: None,
    };
    let next = if d.opened {
        StepState::Current
    } else {
        StepState::Upcoming
    };
    let steps = match login {
        Some(l) if !l.needs_code => vec![
            page,
            Step {
                title: i18n::text("accounts-step-enter-code").into(),
                state: next,
                description: l.user_code.clone().map(|user_code| {
                    let copied = user_code.clone();
                    pressable_button(
                        div()
                            .id("account-add-device-code")
                            .mt_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .self_start()
                            .px_2()
                            .py_1()
                            .rounded(px(RADIUS_MD))
                            .border_1()
                            .border_color(border())
                            .bg(BACKGROUND())
                            .font_family(MONO)
                            .tw_text_base()
                            .cursor_pointer()
                            .hover_colors(HoverColors::default().border(border(), border_hover()))
                            .tooltip(super::super::tooltip::text(i18n::text("common-copy")))
                            .child(spaced(&user_code))
                            .child(icon("copy", 14., MUTED_FG())),
                        focus.get(&Control::AccountDeviceCode),
                        true,
                        cx,
                        move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(copied.clone())),
                    )
                    .button_outline()
                    .into_any_element()
                }),
                opens: None,
            },
            Step {
                title: i18n::text("accounts-step-wait").into(),
                state: StepState::Upcoming,
                description: Some(
                    div()
                        .mt_1()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(stepper::progress_ring("account-add-wait", Some(layer)))
                        .child(i18n::text("accounts-login-waiting"))
                        .into_any_element(),
                ),
                opens: None,
            },
        ],
        _ => {
            let sending = d.code_request.is_some();
            let can_send = d.can_send(online, code.read(cx));
            vec![
                page,
                Step {
                    title: i18n::text(if antigravity {
                        "accounts-step-paste-code-google"
                    } else {
                        "accounts-step-paste-code"
                    })
                    .into(),
                    state: next,
                    description: Some(
                        div()
                            .mt_2()
                            .flex()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .when(login.is_none(), |b| b.opacity(0.5))
                                    .child(code.clone()),
                            )
                            .child(pressable_button(
                                primary_button(
                                    "account-add-send-code",
                                    i18n::text("accounts-send-code"),
                                    sending.then(|| {
                                        anim::spinner("account-add-code-spin", "loader-circle", 12., PRIMARY_FG())
                                            .over(layer)
                                            .into_any_element()
                                    }),
                                    can_send,
                                ),
                                focus.get(&Control::AccountSend),
                                can_send,
                                cx,
                                |this, _, cx| this.send_account_code(cx),
                            ))
                            .into_any_element(),
                    ),
                    opens: None,
                },
            ]
        }
    };
    let problem = login.and_then(|l| l.error.clone()).or_else(|| d.code_error.clone());
    let stepper = stepper::stepper("account-add-steps", steps, anim::motion_reduced(cx), 1.);
    div()
        .child(stepper)
        .when_some(problem, |b, problem| {
            b.child(div().mt_3().tw_text_xs().text_color(rgb(RED_400)).child(problem))
        })
        .child(div().mt_6().flex().justify_end().child(pressable_button(
            secondary("account-add-cancel", i18n::text("accounts-cancel-login"), true),
            focus.get(&Control::Cancel),
            true,
            cx,
            |this, _, cx| this.close_modal(cx),
        )))
}

/// A field of the form: its label over it, and what it is for under it (gasho-web's `Field`).
fn field(label: impl Into<SharedString>, hint: Option<SharedString>, input: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().tw_text_xs().text_color(MUTED_FG()).child(label.into()))
        .child(input)
        .when_some(hint, |b, hint| {
            b.child(
                div()
                    .debug_selector(|| "account-add-key-says".into())
                    .text_size(px(11.))
                    .line_height(px(16.))
                    .text_color(faint(MUTED_FG(), 0xcc))
                    .child(hint),
            )
        })
}

/// An API connection's form (gasho-web's `ApiForm`).
fn render_api(d: &AccountAdd, inputs: &AddFields, online: bool, focus: &DialogFocus, cx: &Context<Root>) -> gpui::Div {
    let busy = d.busy();
    let ready = d.can_add(online, inputs, cx);
    let shown = d.key_shown;
    let eye = div()
        .absolute()
        .top_0()
        .bottom_0()
        .right(px(6.))
        .flex()
        .items_center()
        .child(pressable_button(
            div()
                .id("account-add-key-shown")
                .size_6()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_SM))
                .cursor_pointer()
                .child(icon(if shown { "eye-off" } else { "eye" }, 14., MUTED_FG()))
                .tooltip(super::super::tooltip::text(i18n::text(if shown {
                    "accounts-api-key-hide"
                } else {
                    "accounts-api-key-show"
                }))),
            focus.get(&Control::AccountKeyShown),
            true,
            cx,
            |this, _, cx| this.toggle_api_key(cx),
        ));
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(field(i18n::text("common-name"), None, sent_field(&inputs.name, busy)))
        .child(field("URL", None, sent_field(&inputs.url, busy)))
        .child(
            div()
                .flex()
                .gap_2()
                .child(div().flex_1().min_w_0().child(field(
                    i18n::text("accounts-api-model"),
                    None,
                    sent_field(&inputs.model, busy),
                )))
                .child(div().w(px(128.)).flex_none().child(field(
                    i18n::text("accounts-api-context"),
                    None,
                    sent_field(&inputs.tokens, busy),
                ))),
        )
        .child(field(
            i18n::text("accounts-api-key"),
            Some(i18n::text("accounts-api-key-note").into()),
            div().relative().child(sent_field(&inputs.key, busy)).child(eye),
        ))
        .when_some(d.api_error.clone(), |b, error| {
            b.child(div().tw_text_xs().text_color(rgb(RED_400)).child(error))
        })
        .child(
            div()
                .pt_2()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("account-add-api-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "account-add-api-send",
                        i18n::text(if busy { "common-registering" } else { "common-register" }),
                        ready,
                    ),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.send_api_account(cx),
                )),
        )
}

impl Root {
    /// Opens the dialog that adds an account of `provider` to `machine`: a login starts at once, unless one is under
    /// way; the API form's name takes the focus, and otherwise the window's keys, so that none goes to what it was
    /// opened from.
    pub(in crate::ui) fn open_account_add(
        &mut self,
        machine: &str,
        provider: Provider,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy(cx)) else {
            return;
        };
        let Some(m) = live.machines.list.iter().find(|m| m.id == machine) else {
            return;
        };
        let dialog = AccountAdd::new(m, provider);
        let takes_up = dialog.told.is_some();
        let fields = self.accounts.read(cx).add.clone();
        for field in AddField::ALL {
            fields.set_text(field, "", cx);
        }
        fields.key.update(cx, |field, cx| field.set_masked(true, cx));
        let name = fields.name.focus_handle(cx);
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::AccountAdd(Box::new(dialog), fields), cx);
        self.dialog_opener = opener;
        if provider == Provider::Api {
            window.focus(&name, cx);
            return;
        }
        window.focus(&self.focus, cx);
        if !takes_up {
            self.start_account_login(cx);
        }
    }

    fn account_add<'a>(&self, cx: &'a App) -> Option<&'a AccountAdd> {
        match &self.overlay.read(cx).dialog {
            Some(Dialog::AccountAdd(d, _)) => Some(d),
            _ => None,
        }
    }

    fn change_account_add<T>(&self, cx: &mut App, change: impl FnOnce(&mut AccountAdd) -> T) -> Option<T> {
        match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::AccountAdd(d, _)) => Some(change(d)),
            _ => None,
        }
    }

    /// The fields the dialog shows, while nothing is open over it and the form is not being sent.
    pub(in crate::ui) fn account_add_fields<'a>(
        &self,
        cx: &'a App,
    ) -> impl Iterator<Item = &'a Entity<TextInput>> + use<'a> {
        let open = match &self.screen {
            Screen::Connected(live) if !self.palette_open(cx) => match live.dialog(cx) {
                Some(Dialog::AccountAdd(d, fields)) if !d.busy() => Some((d.fields(), fields)),
                _ => None,
            },
            _ => None,
        };
        open.into_iter()
            .flat_map(|(shown, fields)| shown.iter().map(|&field| &fields[field]))
    }

    /// What a field of the dialog says, as [`Root::input_event`] takes it from the window's own fields.
    pub(in crate::ui) fn account_add_event(
        &mut self,
        field: AddField,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = &self.accounts.read(cx).add[field];
        if !self.account_add_fields(cx).any(|shown| shown == input) {
            return;
        }
        match (event, field) {
            (InputEvent::Submit, AddField::Code) => self.send_account_code(cx),
            (InputEvent::Submit, _) => self.send_api_account(cx),
            // A code typed: the page was gone to (gasho-web's `setOpened(true)`).
            (InputEvent::Edited, AddField::Code) => self.account_add_opened(cx),
            // The context takes digits alone (`replace(/\D/g, "")`).
            (InputEvent::Edited, AddField::Tokens) => {
                let input = input.clone();
                let text = input.read(cx).text();
                if text.chars().any(|c| !c.is_ascii_digit()) {
                    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                    input.update(cx, |input, cx| input.set_text(&digits, cx));
                }
                cx.notify();
            }
            (InputEvent::Edited, _) => cx.notify(),
            (InputEvent::Tab { back }, _) => {
                self.tab_dialog(*back, window, cx);
            }
            _ => {}
        }
    }

    /// Sends `message` for the dialog, its answer waited for `wait`: `keep` puts its `requestId` where the dialog waits
    /// for it, or says why it was not sent.
    fn send_for_account_add(
        &mut self,
        message: impl FnOnce(String) -> ClientToHub,
        wait: Duration,
        keep: impl FnOnce(&mut AccountAdd, Result<String, String>),
        cx: &mut Context<Self>,
    ) {
        let sent = self.send_command(message);
        if self.account_add(cx).is_none() {
            return;
        }
        if let Ok(request_id) = &sent {
            let request_id = request_id.clone();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    this.dialog_result(
                        &request_id,
                        &CommandResult {
                            error: Some(i18n::text("common-no-reply").into()),
                            ..Default::default()
                        },
                        cx,
                    )
                })
                .ok();
            })
            .detach();
        }
        self.change_account_add(cx, |d| keep(d, sent.map_err(|e| e.to_string())));
        cx.notify();
    }

    pub(in crate::ui) fn start_account_login(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.account_add(cx).filter(|d| d.start_request.is_none() && !d.api()) else {
            return;
        };
        let (machine, agent) = (d.machine.clone(), d.provider.agent());
        self.change_account_add(cx, |d| d.start_error = None);
        self.send_for_account_add(
            |request_id| ClientToHub::AccountLoginStart {
                request_id,
                machine,
                agent,
            },
            START_WAIT,
            |d, sent| match sent {
                Ok(request_id) => d.start_request = Some(request_id),
                Err(error) => d.start_error = Some(error),
            },
            cx,
        );
    }

    /// The page was opened, or its URL copied, or a code typed.
    pub(in crate::ui) fn account_add_opened(&mut self, cx: &mut Context<Self>) {
        if self.account_add(cx).is_some_and(|d| !d.opened) {
            self.change_account_add(cx, |d| d.opened = true);
            cx.notify();
        }
    }

    pub(in crate::ui) fn send_account_code(&mut self, cx: &mut Context<Self>) {
        let fields = &self.accounts.read(cx).add;
        if fields.code.read(cx).is_composing() {
            return;
        }
        let code = fields.text(AddField::Code, cx);
        let Some(d) = self.account_add(cx) else {
            return;
        };
        let Some(login) = d.login().map(|l| l.login_id.clone()) else {
            return;
        };
        if code.is_empty() || d.code_request.is_some() || d.code_ok {
            return;
        }
        let machine = d.machine.clone();
        self.change_account_add(cx, |d| d.code_error = None);
        self.send_for_account_add(
            |request_id| ClientToHub::AccountLoginCode {
                request_id,
                machine,
                login_id: login,
                code,
            },
            CODE_WAIT,
            |d, sent| match sent {
                Ok(request_id) => d.code_request = Some(request_id),
                Err(error) => d.code_error = Some(error),
            },
            cx,
        );
    }

    pub(in crate::ui) fn toggle_api_key(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.change_account_add(cx, |d| {
            d.key_shown = !d.key_shown;
            d.key_shown
        }) else {
            return;
        };
        let key = self.accounts.read(cx).add.key.clone();
        key.update(cx, |field, cx| field.set_masked(!shown, cx));
        cx.notify();
    }

    /// 「登録する」: what was typed, checked as gasho-daemon checks it, is sent once; the key is not kept here.
    pub(in crate::ui) fn send_api_account(&mut self, cx: &mut Context<Self>) {
        let fields = &self.accounts.read(cx).add;
        if fields.tokens.read(cx).is_composing() || !fields.api_ready(cx) {
            return;
        }
        let [name, url, model, tokens, key] = AddField::API.map(|field| fields.text(field, cx));
        let Some(d) = self.account_add(cx) else {
            return;
        };
        if d.busy() || d.added.is_some() {
            return;
        }
        let checked = api_account::checked(&name, &url, &model, &tokens)
            .and_then(|form| api_account::key_problem(&key).map_or(Ok(form), Err));
        let form = match checked {
            Ok(form) => form,
            Err(problem) => {
                self.change_account_add(cx, |d| d.api_error = Some(problem));
                cx.notify();
                return;
            }
        };
        let machine = d.machine.clone();
        self.change_account_add(cx, |d| d.api_error = None);
        let sent = form.clone();
        self.send_for_account_add(
            |request_id| ClientToHub::AccountApiAdd {
                request_id,
                machine,
                name: sent.name,
                url: sent.url,
                model: sent.model,
                context_tokens: sent.context_tokens,
                key: ApiKey(key.trim().to_owned()),
            },
            API_WAIT,
            |d, sent| match sent {
                Ok(request_id) => d.api_request = Some((request_id, form)),
                Err(error) => d.api_error = Some(error),
            },
            cx,
        );
    }

    /// The answer to one of the dialog's commands: whether it was its.
    pub(super) fn account_add_result(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        cx: &mut Context<Self>,
    ) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let answered = self.change_account_add(cx, |d| {
            d.answered(&live.machines.list, request_id, result).then(|| d.api())
        });
        let Some(api) = answered.flatten() else {
            return false;
        };
        // An API connection added: its key goes from the field.
        if api && result.ok {
            let fields = self.accounts.read(cx).add.clone();
            fields.set_text(AddField::Key, "", cx);
        }
        self.account_add_changed(cx);
        true
    }

    /// After the dialog changed: what was added is said under the working server's rows once; an ended login whose
    /// account is not listed yet is waited for a little.
    pub(in crate::ui) fn account_add_changed(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.account_add(cx) else {
            return;
        };
        if let Some(added) = d.added.clone().filter(|_| !d.reported) {
            let (machine, agent) = (d.machine.clone(), d.provider.agent());
            self.change_account_add(cx, |d| d.reported = true);
            self.account_added(&machine, agent, &added.name, cx);
        } else if d.finished() && d.added.is_none() && !d.waiting {
            self.change_account_add(cx, |d| d.waiting = true);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(NAMED_WAIT).await;
                this.update(cx, |this, cx| {
                    this.change_account_add(cx, |d| {
                        d.waited = true;
                        d.settle();
                    });
                    this.account_add_changed(cx);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    /// The dialog closes: a login not done yet is cancelled, and the key goes from its field.
    pub(super) fn account_add_closing(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.account_add(cx) else {
            return;
        };
        let cancel = (!d.finished() && d.added.is_none())
            .then(|| d.login().map(|l| (d.machine.clone(), l.login_id.clone())))
            .flatten();
        if let Some((machine, login_id)) = cancel {
            self.send_command(|request_id| ClientToHub::AccountLoginCancel {
                request_id,
                machine,
                login_id,
            })
            .ok();
        }
        let fields = self.accounts.read(cx).add.clone();
        fields.set_text(AddField::Key, "", cx);
        fields.set_text(AddField::Code, "", cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn server(accounts: serde_json::Value) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true, "canManageAccounts": true, "accounts": accounts,
        }))
        .unwrap()
    }

    fn login(needs_code: bool) -> serde_json::Value {
        json!({"loginId": "l1", "url": "https://example.com/auth", "needsCode": needs_code, "expiresAt": 0})
    }

    #[test]
    fn a_login_has_ended_once_its_code_worked_and_names_the_account_that_came() {
        let m = server(json!({"claude": {"accounts": [{"id": "home", "status": "available", "default": true}]}}));
        let mut d = AccountAdd::new(&m, Provider::Claude);
        let start = CommandResult {
            ok: true,
            login: Some(serde_json::from_value(login(true)).unwrap()),
            ..Default::default()
        };
        d.start_request = Some("r1".into());
        assert!(d.answered(std::slice::from_ref(&m), "r1", &start));
        assert_eq!(d.fields(), [AddField::Code]);
        assert!(!d.finished());
        d.code_request = Some("r2".into());
        assert!(d.answered(
            std::slice::from_ref(&m),
            "r2",
            &CommandResult {
                ok: true,
                ..Default::default()
            }
        ));
        assert!(d.finished());
        assert_eq!(d.added, None, "the account is waited for");
        let after = server(json!({"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "c2", "status": "available", "email": "work@example.com", "plan": "max", "default": false},
        ]}}));
        d.sync(&[after]);
        assert_eq!(d.added.as_ref().map(|a| a.name.as_str()), Some("work@example.com"));
        assert!(d.added.as_ref().is_some_and(|a| a.detail.starts_with("Claude Code · ")));
    }

    #[test]
    fn codex_s_login_ends_once_gasho_daemon_no_longer_tells_it() {
        let told = server(json!({"codex": {"accounts": [], "login": login(false)}}));
        let mut d = AccountAdd::new(&told, Provider::Codex);
        assert!(d.login().is_some(), "the login under way is taken up");
        assert_eq!(d.fields(), [] as [AddField; 0]);
        d.sync(&[server(json!({"codex": {"accounts": []}}))]);
        assert!(d.finished());
        assert_eq!(d.added, None);
        d.waited = true;
        d.settle();
        assert_eq!(
            d.added,
            Some(Added {
                name: "Codex".into(),
                detail: "Codex".into()
            })
        );
    }

    #[test]
    fn an_api_connection_added_is_named_as_typed_until_it_is_listed() {
        let m = server(json!({}));
        let mut d = AccountAdd::new(&m, Provider::Api);
        assert_eq!(d.fields(), AddField::API);
        let form = api_account::checked("社内", "https://api.example.com", "qwen3", "").unwrap();
        d.api_request = Some(("r1".into(), form));
        assert!(d.busy());
        let failed = CommandResult {
            error: Some("この URL には送れません。".into()),
            ..Default::default()
        };
        assert!(d.answered(std::slice::from_ref(&m), "r1", &failed));
        assert_eq!(d.api_error.as_deref(), Some("この URL には送れません。"));
        let form = api_account::checked("社内", "https://api.example.com", "qwen3", "").unwrap();
        d.api_request = Some(("r2".into(), form));
        let ok = CommandResult {
            ok: true,
            account: Some("q1".into()),
            ..Default::default()
        };
        assert!(d.answered(std::slice::from_ref(&m), "r2", &ok));
        assert_eq!(
            d.added,
            Some(Added {
                name: "社内".into(),
                detail: "API 接続 · qwen3".into()
            })
        );
        assert!(!d.answered(std::slice::from_ref(&m), "r3", &ok), "not its own");
    }

    #[test]
    fn the_lost_connection_says_what_it_left_untold() {
        let m = server(json!({}));
        let mut d = AccountAdd::new(&m, Provider::Claude);
        d.start_request = Some("r1".into());
        d.connection_lost();
        assert_eq!(d.start_error, Some(lost().into()));
    }
}
