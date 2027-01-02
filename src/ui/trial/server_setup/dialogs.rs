// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the dialogs of the setup hold: a machine added, edited and connected to, the installation confirmed, the terms
//! agreed to, the logins, Git's name and address, and the relay the person has.

use gasho_gpui::server_setup::machines::{Machine, System};
use gasho_gpui::server_setup::software::Term;
use gpui::{ClipboardItem, Div, FontWeight, Hsla, Stateful, anchored, deferred, relative};

use super::screens::{Look, at_terminal, going, named, wrong};
use super::*;
use crate::ui::accounts::spaced;
use crate::ui::anim::{self, HoverColors, HoverColorsExt as _};
use crate::ui::dialogs::MENU_PRIORITY;
use crate::ui::dialogs::account_add::opens;
use crate::ui::icons::icon;
use crate::ui::stepper::{Step, StepState, stepper};
use crate::ui::theme::{
    BACKGROUND, FOREGROUND, HIGHLIGHT, MONO, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_MD, RADIUS_XL, SURFACE_HOVER,
    SURFACE_RAISED, TwShadow, alpha, border, border_hover, input_focus_border,
};
use crate::ui::tooltip;
use crate::ui::touch::ScrollsDown as _;

/// Written as `SHA256:…`, or as an address is.
const MONO_SIZE: f32 = 12.5;

impl Dialog {
    /// What the dialog is among the setup's, and how wide: one that goes on to the next stage stands where it stood.
    pub(super) fn frame(&self) -> (&'static str, Pixels) {
        match self {
            Self::Add { .. } => ("setup-add", px(480.)),
            Self::Edit(_) => ("setup-edit", px(480.)),
            Self::Connect => ("setup-connect", px(440.)),
            Self::Confirm { .. } => ("setup-confirm", px(520.)),
            Self::Terms(_) => ("setup-terms", px(440.)),
            Self::Login(_) | Self::AtTerminal { .. } => ("setup-login", px(440.)),
            Self::Git { .. } => ("setup-git", px(440.)),
            Self::Relay { .. } => ("setup-relay", px(440.)),
        }
    }
}

/// A heading of a dialog.
fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .text_size(px(18.))
        .line_height(px(27.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// What is said in a dialog.
fn said(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(14.))
        .line_height(relative(1.7))
        .text_color(MUTED_FG())
        .child(text.into())
}

/// gasho-hub for Windows, of GitHub's releases.
const RELAY_EXE: &str = "gasho-hub-windows-x64.exe";
const RELAY_EXE_URL: &str = "https://github.com/4rtofl/Gasho.Hub/releases/latest/download/gasho-hub-windows-x64.exe";

/// The buttons of a dialog, at its end.
fn buttons() -> Div {
    div()
        .mt(px(24.))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_end()
        .gap(px(8.))
}

fn part(title: &str, note: &str) -> Div {
    div()
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(21.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text(title)),
        )
        .child(said(i18n::text(note)).mt(px(4.)).text_size(px(13.)))
}

/// A machine as the lists of the confirmation show it.
fn machine_face(machine: &Machine) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(art::system_mark(&machine.place.os, 22.))
        .child(named(machine.place.shown(), &machine.place.address()))
}

fn best() -> Div {
    div()
        .flex_none()
        .text_size(px(13.))
        .text_color(MUTED_FG())
        .child(i18n::text("setup-relay-best"))
}

impl Setup {
    /// What has the keys as the dialog opens.
    pub(super) fn first_of_dialog(&self, cx: &App) -> Option<FocusHandle> {
        let field = |field: &Entity<TextInput>| Some(field.focus_handle(cx));
        let stage = self.joining.as_ref().map(|joining| &joining.stage);
        match self.dialog.as_ref()? {
            Dialog::Add { .. } | Dialog::Edit(_) => field(&self.fields.name),
            Dialog::Connect => match stage? {
                Stage::Trust { written: true, .. } => field(&self.fields.print),
                Stage::Password => field(&self.fields.password),
                _ => None,
            },
            Dialog::Confirm { picking } => picking.then(|| self.fields.find.focus_handle(cx)),
            Dialog::Git { .. } => field(&self.fields.git_name),
            Dialog::Relay { .. } => field(&self.fields.relay),
            Dialog::Terms(_) | Dialog::Login(_) | Dialog::AtTerminal { .. } => None,
        }
    }

    pub(super) fn dialog_body(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let body = match self.dialog.as_ref()? {
            Dialog::Add { more, of, .. } => self.add_dialog(*more, of.is_some(), window, cx),
            Dialog::Edit(id) => self.edit_dialog(*id, window, cx),
            Dialog::Connect => self.connect_dialog(window, cx)?,
            Dialog::Confirm { picking } => self.confirm_dialog(*picking, window, cx),
            Dialog::Terms(terms) => self.terms_dialog(terms, cx),
            Dialog::Login(login) => self.login_dialog(login, window, cx),
            Dialog::AtTerminal { product, machine } => self.terminal_dialog(*product, *machine, cx),
            Dialog::Git { machines, waits } => self.git_dialog(machines, *waits > 0, window, cx),
            Dialog::Relay { asking } => self.relay_dialog(asking.is_some(), window, cx),
        };
        Some(body.into_any_element())
    }

    fn cancel(&self, cx: &Context<Self>) -> AnyElement {
        self.button(
            "setup-cancel",
            Look::Ghost,
            i18n::text("common-cancel"),
            true,
            cx,
            Self::close_dialog,
        )
    }

    /// The heading of a dialog with a button that closes it.
    fn closed_by_button(&self, title: &str, cx: &Context<Self>) -> Div {
        let close = div()
            .debug_selector(|| "setup-close".into())
            .id("setup-close")
            .size(px(44.))
            .mr(px(-14.))
            .my(px(-10.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_LG))
            .cursor_pointer()
            .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
            .tooltip(tooltip::text(i18n::text("common-close")))
            .child(icon("x", 16., MUTED_FG()));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(heading(i18n::text(title)))
            .child(self.pressed("setup-close", close, true, cx, Self::close_dialog))
    }

    /// The box of a field, `height` high.
    fn boxed(&self, id: &'static str, field: &Entity<TextInput>, height: f32, window: &Window, cx: &App) -> Div {
        self.controls.keep(Control::Field(field.clone()));
        let focused = field.focus_handle(cx).is_focused(window);
        div()
            .debug_selector(move || id.into())
            .w_full()
            .h(px(height))
            .px(px(14.))
            .flex()
            .items_center()
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(if focused {
                input_focus_border(border_hover())
            } else {
                border()
            })
            .bg(SURFACE_RAISED())
            .child(div().flex_1().min_w_0().child(field.clone()))
    }

    /// A field under what it is called.
    fn labelled(&self, id: &'static str, label: &str, field: &Entity<TextInput>, window: &Window, cx: &App) -> Div {
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .text_size(px(13.))
                    .line_height(px(20.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(i18n::text(label)),
            )
            .child(self.boxed(id, field, 40., window, cx))
    }

    fn what_is_wrong(&self) -> Option<Div> {
        self.wrong
            .clone()
            .map(|text| wrong(text).debug_selector(|| "setup-wrong".into()))
    }

    fn add_dialog(&self, more: bool, known: bool, window: &Window, cx: &Context<Self>) -> Div {
        let fields = &self.fields;
        let opens_more = div()
            .debug_selector(|| "setup-add-more".into())
            .id("setup-add-more")
            .h(px(36.))
            .ml(px(-10.))
            .pl(px(10.))
            .pr(px(12.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(RADIUS_LG))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(MUTED_FG())
            .cursor_pointer()
            .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
            .child(icon(
                if more { "chevron-down" } else { "chevron-right" },
                14.,
                MUTED_FG(),
            ))
            .child(i18n::text("setup-add-more"));
        let flip = self.pressed("setup-add-more", opens_more, true, cx, |this, cx| {
            if let Some(Dialog::Add { more, .. }) = &mut this.dialog {
                *more = !*more;
            }
            cx.notify();
        });
        div()
            .child(self.closed_by_button(if known { "setup-edit" } else { "setup-add-title" }, cx))
            .child(
                div()
                    .mt(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(self.labelled("setup-field-name", "setup-add-name", &fields.name, window, cx))
                    .child(self.labelled("setup-field-host", "setup-add-host", &fields.host, window, cx))
                    .child(div().child(div().flex().child(flip)).when(more, |b| {
                        let port = self.labelled("setup-field-port", "setup-add-port", &fields.port, window, cx);
                        b.child(port.w(px(160.)).pt(px(8.)))
                    })),
            )
            .children(self.what_is_wrong().map(|wrong| wrong.mt(px(12.))))
            .child(buttons().child(self.cancel(cx)).child(self.button(
                "setup-add",
                Look::Primary,
                i18n::text(if known { "common-save" } else { "setup-add" }),
                true,
                cx,
                Self::add_machine,
            )))
    }

    fn edit_dialog(&self, id: u64, window: &Window, cx: &Context<Self>) -> Div {
        let fields = &self.fields;
        let rejoins = self.machines.get(id).is_some_and(|machine| {
            let place = &machine.place;
            let is = |field: &Entity<TextInput>, text: &str| field.read(cx).text().trim() == text;
            machine.added
                && !(is(&fields.user, &place.user)
                    && is(&fields.address, &place.host)
                    && is(&fields.port, &place.port.to_string()))
        });
        let at = div()
            .flex()
            .items_end()
            .gap(px(8.))
            .child(
                self.labelled("setup-field-user", "setup-edit-user", &fields.user, window, cx)
                    .flex_grow(2.)
                    .flex_basis(px(0.)),
            )
            .child(
                div()
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .text_size(px(14.))
                    .text_color(MUTED_FG())
                    .child("@"),
            )
            .child(
                self.labelled("setup-field-address", "setup-edit-address", &fields.address, window, cx)
                    .flex_grow(3.)
                    .flex_basis(px(0.)),
            );
        div()
            .child(heading(i18n::text("setup-edit")))
            .child(
                div()
                    .mt(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(self.labelled("setup-field-name", "common-name", &fields.name, window, cx))
                    .child(at)
                    .child(
                        self.labelled("setup-field-port", "setup-edit-port", &fields.port, window, cx)
                            .w(px(120.)),
                    ),
            )
            .children(self.what_is_wrong().map(|wrong| wrong.mt(px(12.))))
            .when(rejoins && self.wrong.is_none(), |b| {
                b.child(said(i18n::text("setup-edit-rejoins")).mt(px(12.)).text_size(px(13.)))
            })
            .child(buttons().child(self.cancel(cx)).child(self.button(
                "setup-save",
                Look::Primary,
                i18n::text("common-save"),
                true,
                cx,
                move |this, cx| this.save_edit(id, cx),
            )))
    }

    fn connect_dialog(&self, window: &Window, cx: &Context<Self>) -> Option<Div> {
        let joining = self.joining.as_ref()?;
        let waits = self.ssh_waits();
        let wrong = || self.what_is_wrong();
        let stage = match &joining.stage {
            Stage::Going => div()
                .mt(px(20.))
                .child(going("setup-ssh-goes", i18n::text("setup-ssh-going")).text_size(px(14.)))
                .child(buttons().child(self.cancel(cx))),
            Stage::Trust { print, written: false } => div()
                .mt(px(20.))
                .child(said(i18n::text("setup-trust")))
                .child(
                    div()
                        .debug_selector(|| "setup-print".into())
                        .mt(px(12.))
                        .font_family(MONO)
                        .text_size(px(MONO_SIZE))
                        .line_height(relative(1.6))
                        .child(print.clone()),
                )
                .child(
                    buttons()
                        .child(div().ml(px(-19.)).mr_auto().child(self.button(
                            "setup-print-write",
                            Look::Ghost,
                            i18n::text("setup-print-write"),
                            waits,
                            cx,
                            |this, cx| this.write_print(true, cx),
                        )))
                        .child(self.button(
                            "setup-trust-no",
                            Look::Ghost,
                            i18n::text("setup-trust-no"),
                            true,
                            cx,
                            Self::close_dialog,
                        ))
                        .child(self.waiting_button(
                            "setup-trust-yes",
                            ("setup-trust-yes", "setup-checking"),
                            !waits,
                            cx,
                            Self::trust,
                        )),
                ),
            Stage::Trust { .. } => div()
                .mt(px(20.))
                .child(self.labelled("setup-field-print", "setup-print-label", &self.fields.print, window, cx))
                .children(wrong().map(|wrong| wrong.mt(px(6.))))
                .child(
                    buttons()
                        .child(self.button(
                            "setup-print-back",
                            Look::Ghost,
                            i18n::text("common-back"),
                            waits,
                            cx,
                            |this, cx| this.write_print(false, cx),
                        ))
                        .child(self.waiting_button(
                            "setup-print-match",
                            ("setup-print-match", "setup-checking"),
                            !waits,
                            cx,
                            Self::match_print,
                        )),
                ),
            Stage::Password => div()
                .mt(px(20.))
                .child(self.labelled(
                    "setup-field-password",
                    "setup-password",
                    &self.fields.password,
                    window,
                    cx,
                ))
                .children(wrong().map(|wrong| wrong.mt(px(6.))))
                .child(buttons().child(self.cancel(cx)).child(self.waiting_button(
                    "setup-connect",
                    ("setup-connect", "setup-connecting"),
                    !waits,
                    cx,
                    Self::give_password,
                ))),
            Stage::Refused => {
                let what_to_do = if cfg!(target_os = "macos") {
                    "setup-refused-mac"
                } else {
                    "setup-refused-pc"
                };
                div()
                    .mt(px(20.))
                    .child(super::screens::wrong(i18n::text("setup-refused")).text_size(px(14.)))
                    .child(said(i18n::text(what_to_do)).mt(px(6.)))
                    .child(buttons().child(self.cancel(cx)).child(self.button(
                        "setup-join-again",
                        Look::Primary,
                        i18n::text("common-retry"),
                        true,
                        cx,
                        Self::join_again,
                    )))
            }
        };
        Some(
            div()
                .child(heading(i18n::text("setup-connect-title")))
                .child(
                    div()
                        .mt(px(6.))
                        .font_family(MONO)
                        .text_size(px(13.))
                        .line_height(relative(1.7))
                        .text_color(MUTED_FG())
                        .child(joining.place.address()),
                )
                .child(stage),
        )
    }

    fn confirm_dialog(&self, picking: bool, window: &Window, cx: &Context<Self>) -> Div {
        let workers = self.machines.workers();
        let count = workers.len();
        let list = div()
            .id("setup-workers")
            .mt(px(12.))
            .max_h(px(250.))
            .scroll_down()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(SURFACE_RAISED())
            .children(workers.iter().enumerate().map(|(i, machine)| {
                machine_face(machine)
                    .min_h(px(62.))
                    .px(px(20.))
                    .when(i + 1 < count, |b| b.border_b_1().border_color(border()))
            }));
        let relay = self.machines.relay();
        let on_windows = relay.is_some_and(|machine| machine.system() == System::Windows);
        div()
            .child(self.closed_by_button("setup-confirm-title", cx))
            .child(part("setup-confirm-daemon", "setup-confirm-daemon-note").mt(px(20.)))
            .when(count > 0, |b| b.child(list))
            .when(self.machines.leaves_windows_out(), |b| {
                b.child(said(i18n::text("setup-confirm-windows")).mt(px(8.)).text_size(px(13.)))
            })
            .child(part("setup-relay", "setup-relay-note").mt(px(28.)))
            .child(self.relay_picker(picking, relay, window, cx).mt(px(12.)))
            .when(on_windows, |b| b.child(self.relay_on_windows(cx)))
            .child(buttons().child(self.cancel(cx)).child(self.button(
                "setup-install",
                Look::Primary,
                i18n::text("setup-install"),
                count > 0 && relay.is_some(),
                cx,
                Self::start_install,
            )))
    }

    /// What is under the relay picked, where it is on Windows: the app does not install gasho-hub there, and the person is
    /// to, with the exe (4rtofl/Gasho.Epic#2169). The installation goes on once that gasho-hub runs (`Work::run`).
    fn relay_on_windows(&self, cx: &Context<Self>) -> Div {
        let exe = super::screens::link("setup-relay-exe", RELAY_EXE)
            .debug_selector(|| "setup-relay-exe".into())
            .flex()
            .items_center()
            .gap(px(3.))
            .text_size(px(13.))
            .line_height(px(28.))
            .child(icon("arrow-up-right", 12., MUTED_FG()));
        let exe = self.pressed("setup-relay-exe", exe, true, cx, |_, cx| cx.open_url(RELAY_EXE_URL));
        div()
            .debug_selector(|| "setup-relay-windows".into())
            .mt(px(8.))
            .child(said(i18n::text("setup-relay-windows")).text_size(px(13.)))
            .child(div().flex().child(exe))
    }

    /// The machine picked for gasho-hub, which opens the list of them.
    fn relay_picker(&self, picking: bool, relay: Option<&Machine>, window: &Window, cx: &Context<Self>) -> Div {
        let recommended = self.machines.recommended().map(|machine| machine.id);
        let button = div()
            .debug_selector(|| "setup-relay-picker".into())
            .id("setup-relay-picker")
            .w_full()
            .min_h(px(62.))
            .px(px(20.))
            .flex()
            .items_center()
            .gap(px(16.))
            .rounded(px(RADIUS_XL))
            .border_1()
            .bg(SURFACE_RAISED())
            .cursor_pointer()
            .hover_colors(
                HoverColors::default().border(if picking { border_hover() } else { border() }, border_hover()),
            )
            .children(relay.map(|machine| machine_face(machine).flex_1().min_w_0()))
            .when(relay.is_some_and(|machine| Some(machine.id) == recommended), |b| {
                b.child(best())
            })
            .child(icon("chevrons-up-down", 16., MUTED_FG()));
        let flip = |this: &mut Self, cx: &mut Context<Self>| {
            let picking = matches!(this.dialog, Some(Dialog::Confirm { picking: false }));
            Self::write(&this.fields.find, "", cx);
            this.show(Dialog::Confirm { picking }, cx);
        };
        let button = self.pressed("setup-relay-picker", button, true, cx, flip);
        let list = picking.then(|| {
            let list = self.relay_list(relay.map(|machine| machine.id), recommended, window, cx);
            div().absolute().top(px(70.)).left_0().child(
                // Over the dialog it opens from.
                deferred(anchored().snap_to_window_with_margin(px(8.)).child(list)).with_priority(MENU_PRIORITY),
            )
        });
        div().relative().child(button).children(list)
    }

    fn relay_list(
        &self,
        now: Option<u64>,
        recommended: Option<u64>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let find = &self.fields.find;
        self.controls.keep(Control::Field(find.clone()));
        let found = self.machines.relays(find.read(cx).text());
        let none = found.is_empty();
        let rows = found.into_iter().map(|machine| {
            let id = machine.id;
            let row = machine_face(machine)
                .debug_selector(move || format!("setup-relay-{id}"))
                .id(("setup-relay", id))
                .h(px(52.))
                .px(px(16.))
                .rounded(px(RADIUS_LG))
                .cursor_pointer()
                .hover_colors(HoverColors::default().bg(
                    alpha(SURFACE_HOVER(), if now == Some(id) { 0xff } else { 0 }),
                    SURFACE_HOVER(),
                ))
                .when(recommended == Some(id), |b| b.child(best()))
                .child(
                    div()
                        .flex_none()
                        .w(px(16.))
                        .when(now == Some(id), |b| b.child(icon("check", 16., FOREGROUND()))),
                );
            self.pressed(format!("relay-{id}"), row, true, cx, move |this, cx| {
                this.pick_relay(id, cx)
            })
        });
        // Its mark and its words under those of the machines.
        let add = div()
            .debug_selector(|| "setup-relay-add".into())
            .id("setup-relay-add")
            .w_full()
            .h(px(44.))
            .px(px(16.))
            .flex()
            .items_center()
            .gap(px(16.))
            .rounded(px(RADIUS_LG))
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(MUTED_FG())
            .cursor_pointer()
            .hover_colors(HoverColors::default().bg(alpha(SURFACE_HOVER(), 0), SURFACE_HOVER()))
            .child(
                div()
                    .flex_none()
                    .w(px(22.))
                    .flex()
                    .justify_center()
                    .child(icon("plus", 16., MUTED_FG())),
            )
            .child(i18n::text("setup-machine-add"));
        // As wide as the button it opens from, in a window with no room for the dialog too.
        let width = (f32::from(window.viewport_size().width) - 32.).min(520.) - 58.;
        div()
            .debug_selector(|| "setup-relays".into())
            .id("setup-relays")
            .occlude()
            .w(px(width))
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border_hover())
            .bg(SURFACE_RAISED())
            .shadow(TwShadow::Xl.layers())
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .h(px(44.))
                    .px(px(20.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .border_b_1()
                    .border_color(border())
                    .child(icon("search", 16., MUTED_FG()))
                    .child(div().flex_1().min_w_0().child(find.clone())),
            )
            .child(
                div()
                    .id("setup-relays-found")
                    .max_h(px(216.))
                    .scroll_down()
                    .p(px(4.))
                    .children(rows)
                    .when(none, |b| b.child(said(i18n::text("setup-relay-none")).p(px(16.)))),
            )
            .child(
                div()
                    .p(px(4.))
                    .flex()
                    .border_t_1()
                    .border_color(border())
                    .child(self.pressed("setup-relay-add", add, true, cx, |this, cx| this.open_add(true, cx))),
            )
    }

    /// 「インストール先：A、B」, where there is more than one machine to tell apart.
    fn on_machines(&self, text: &str, machines: &[u64]) -> Option<Div> {
        let install = self.install.as_ref()?;
        // Over the settings, the page is of the one machine, and it is named there all the same.
        (self.over.is_some() || install.workers().count() > 1).then(|| {
            let names = machines.iter().map(|id| install.name(*id));
            said(i18n::text_with(text, [("machines", i18n::listed(names).into())])).mt(px(2.))
        })
    }

    fn terms_dialog(&self, terms: &Terms, cx: &Context<Self>) -> Div {
        let product = terms.product;
        let links = product.terms().iter().enumerate().map(|(i, (term, url))| {
            let label: SharedString = match term {
                Term::Text(id) => i18n::text(id).into(),
                Term::License(name) => (*name).into(),
            };
            let whose = [("maker", product.maker().into()), ("terms", label.to_string().into())];
            let key = format!("setup-term-{i}");
            let link = super::screens::link(SharedString::from(key.clone()), label)
                .flex()
                .items_center()
                .gap(px(3.))
                .text_size(px(14.))
                .line_height(px(28.))
                .tooltip(tooltip::text(i18n::text_with("setup-terms-open", whose)))
                .child(icon("arrow-up-right", 12., MUTED_FG()));
            self.pressed(key, link, true, cx, move |_, cx| cx.open_url(url))
        });
        div()
            .child(heading(i18n::text_with(
                "setup-terms-title",
                [("product", product.name().into())],
            )))
            .child(said(i18n::text("setup-terms-note")).mt(px(6.)))
            .children(self.on_machines("setup-terms-on", &terms.machines))
            .child(
                div()
                    .mt(px(12.))
                    .flex()
                    .flex_wrap()
                    .gap_x(px(20.))
                    .gap_y(px(2.))
                    .children(links),
            )
            .child(buttons().child(self.cancel(cx)).child(self.button(
                "setup-agree",
                Look::Primary,
                i18n::text("setup-agree"),
                true,
                cx,
                Self::agree,
            )))
    }

    fn login_heading(&self, product: Product, machine: u64) -> Div {
        let machine = self.install.as_ref().map_or("", |install| install.name(machine));
        let args = [("machine", machine.into()), ("product", product.name().into())];
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(art::product_mark(product, 22.))
            .child(heading(
                (self.own_login_title(product)).unwrap_or_else(|| i18n::text_with("setup-login-title", args)),
            ))
    }

    /// The person logs in to Qwen Code in the product itself: `/auth` there.
    fn terminal_dialog(&self, product: Product, machine: u64, cx: &Context<Self>) -> Div {
        let name = self.install.as_ref().map_or("", |install| install.name(machine));
        div()
            .child(self.login_heading(product, machine))
            .child(
                at_terminal(name, &["qwen", "/auth"])
                    .debug_selector(|| "setup-at-terminal".into())
                    .mt(px(20.)),
            )
            .child(buttons().child(self.button(
                "setup-terminal-done",
                Look::Primary,
                i18n::text("common-close"),
                true,
                cx,
                Self::close_dialog,
            )))
    }

    fn login_dialog(&self, login: &Login, window: &Window, cx: &Context<Self>) -> Div {
        let now = self.login_now(login);
        let google = login.product == Product::Antigravity;
        let small = |id: &'static str, text: &str, mark: &'static str, lit: bool| {
            let (ground, ink) = if lit {
                (PRIMARY(), PRIMARY_FG())
            } else {
                (alpha(HIGHLIGHT(), 0), FOREGROUND())
            };
            div()
                .debug_selector(move || id.into())
                .id(id)
                .h(px(32.))
                .px(px(12.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(if lit { Hsla::from(PRIMARY()) } else { border().into() })
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink)
                .cursor_pointer()
                .hover_colors(HoverColors::default().bg(ground, if lit { alpha(PRIMARY(), 0xe6) } else { HIGHLIGHT() }))
                .child(i18n::text(text))
                .child(icon(mark, 12., ink))
        };
        let page = if let Some(why) = &login.failed {
            div()
                .child(wrong(why.clone()))
                .child(div().mt(px(8.)).flex().child(self.small_button(
                    "setup-login-again",
                    i18n::text("accounts-login-again"),
                    self.online,
                    cx,
                    Self::start_login,
                )))
        } else if let Some(now) = &now {
            let page = small(
                "setup-login-page",
                "accounts-open-login-page",
                "external-link",
                !login.opened,
            );
            let copy = small("setup-login-copy", "accounts-copy-url", "copy", false);
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .when(opens(now), |b| {
                    b.child(self.pressed("setup-login-page", page, true, cx, |this, cx| {
                        this.open_login_page(false, cx);
                    }))
                })
                .child(self.pressed("setup-login-copy", copy, true, cx, |this, cx| {
                    this.open_login_page(true, cx);
                }))
        } else {
            going("setup-login-starts", i18n::text("accounts-login-starting"))
        };
        let next = if login.opened {
            StepState::Current
        } else {
            StepState::Upcoming
        };
        let mut steps = vec![Step {
            title: i18n::text(if google {
                "accounts-step-google"
            } else {
                "accounts-step-page"
            })
            .into(),
            state: if login.opened {
                StepState::Complete
            } else {
                StepState::Current
            },
            description: Some(div().mt(px(10.)).child(page).into_any_element()),
            opens: None,
        }];
        match &now {
            Some(now) if !now.needs_code => {
                steps.push(Step {
                    title: i18n::text("accounts-step-enter-code").into(),
                    state: next,
                    description: now.user_code.clone().map(|code| {
                        let shown = div()
                            .debug_selector(|| "setup-login-code".into())
                            .id("setup-login-code")
                            .mt(px(10.))
                            .h(px(38.))
                            .px(px(14.))
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .rounded(px(RADIUS_LG))
                            .border_1()
                            .bg(BACKGROUND())
                            .font_family(MONO)
                            .text_size(px(16.))
                            .cursor_pointer()
                            .hover_colors(HoverColors::default().border(border(), border_hover()))
                            .tooltip(tooltip::text(i18n::text("common-copy")))
                            .child(spaced(&code))
                            .child(icon("copy", 14., MUTED_FG()));
                        let copied = self.pressed("setup-login-code", shown, true, cx, move |_, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                        });
                        div().flex().child(copied).into_any_element()
                    }),
                    opens: None,
                });
                steps.push(Step {
                    title: i18n::text("accounts-step-wait").into(),
                    state: StepState::Upcoming,
                    description: login.opened.then(|| {
                        going("setup-login-waits", i18n::text("accounts-login-waiting"))
                            .mt(px(4.))
                            .into_any_element()
                    }),
                    opens: None,
                });
            }
            _ => {
                let ready = now.is_some() && !login.sending && !self.fields.code.read(cx).text().trim().is_empty();
                let send = div()
                    .debug_selector(|| "setup-login-send".into())
                    .id("setup-login-send")
                    .h(px(32.))
                    .min_w(px(58.))
                    .px(px(12.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_MD))
                    .bg(PRIMARY())
                    .text_color(PRIMARY_FG())
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .when(ready, |b| b.cursor_pointer())
                    .when(!ready, |b| b.opacity(0.5))
                    .map(|b| match login.sending {
                        true => b.child(anim::spinner("setup-login-sends", "loader-circle", 14., PRIMARY_FG())),
                        false => b.child(i18n::text("accounts-send-code")),
                    });
                let code = div()
                    .mt(px(10.))
                    .flex()
                    .gap(px(8.))
                    .child(
                        self.boxed("setup-field-code", &self.fields.code, 32., window, cx)
                            .flex_1()
                            .min_w_0()
                            .px(px(12.))
                            .rounded(px(RADIUS_MD)),
                    )
                    .child(self.pressed("setup-login-send", send, ready, cx, Self::send_code));
                steps.push(Step {
                    title: i18n::text(if google {
                        "accounts-step-paste-code-google"
                    } else {
                        "accounts-step-paste-code"
                    })
                    .into(),
                    state: next,
                    description: Some(
                        div()
                            .child(code)
                            .children(self.what_is_wrong().map(|wrong| wrong.mt(px(8.))))
                            .into_any_element(),
                    ),
                    opens: None,
                });
            }
        }
        let rest = (self.install.as_ref())
            .filter(|_| !login.rest.is_empty())
            .map(|install| {
                let names = login.rest.iter().map(|id| install.name(*id));
                let machines = i18n::listed(names);
                said(i18n::text_with("setup-login-next", [("machines", machines.into())])).mt(px(6.))
            });
        div()
            .child(self.login_heading(login.product, login.machine))
            .children(rest)
            .child(
                div()
                    .mt(px(24.))
                    .child(stepper("setup-login-steps", steps, anim::motion_reduced(cx), 1.)),
            )
            .child(buttons().child(self.cancel(cx)))
    }

    fn git_dialog(&self, machines: &[u64], busy: bool, window: &Window, cx: &Context<Self>) -> Div {
        let fields = &self.fields;
        div()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(art::product_mark(Product::Git, 22.))
                    .child(heading(i18n::text("setup-git-title"))),
            )
            .child(said(i18n::text("setup-git-note")).mt(px(6.)))
            .children(self.on_machines("setup-git-on", machines))
            .child(
                div()
                    .mt(px(20.))
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(self.labelled("setup-field-git-name", "setup-git-name", &fields.git_name, window, cx))
                    .child(self.labelled(
                        "setup-field-git-email",
                        "setup-git-email",
                        &fields.git_email,
                        window,
                        cx,
                    )),
            )
            .children(self.what_is_wrong().map(|wrong| wrong.mt(px(12.))))
            .child(buttons().child(self.cancel(cx)).child(self.waiting_button(
                "setup-git-save",
                ("common-save", "common-saving"),
                busy,
                cx,
                Self::save_git,
            )))
    }

    fn relay_dialog(&self, busy: bool, window: &Window, cx: &Context<Self>) -> Div {
        div()
            .child(self.closed_by_button("setup-hub-title", cx))
            .child(
                self.labelled("setup-field-relay", "setup-hub-address", &self.fields.relay, window, cx)
                    .mt(px(20.)),
            )
            .children(self.what_is_wrong().map(|wrong| wrong.mt(px(12.))))
            .child(buttons().child(self.cancel(cx)).child(self.waiting_button(
                "setup-hub-next",
                ("setup-next", "setup-connecting"),
                busy,
                cx,
                Self::find_relay,
            )))
    }
}
