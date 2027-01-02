// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「端末」 of the settings in Gasho Canary (4rtofl/Gasho.Epic#2165), in place of the 端末 screen and of 「バージョン」: this
//! app over the machines, a row each ([`gasho_gpui::trial::machines`]), and the other devices. A machine's row opens its
//! page: what is on it, which versions, and whether the agents are logged in to. What is installed and logged in to, and
//! how this app connects to a machine it added, is the setup's ([`crate::ui::trial::setup_over`]).

use gasho_gpui::devices_cards::{self, AgentState, CardNote, SummaryMark};
use gasho_gpui::hub::DeviceInfo;
use gasho_gpui::i18n;
use gasho_gpui::senju::{self, POLICIES, SenjuState};
use gasho_gpui::server_setup::software::{At, Product};
use gasho_gpui::state::{MachineInfo, SenjuInfo};
use gasho_gpui::trial::machines::{self, APP, DAEMON, Machine, Part, SENJU};
use gasho_gpui::trial::update_together::{Kind, Target, highest_to};
use gasho_gpui::usage::now_ms;
use gpui::{
    AnyElement, Context, Div, ElementId, FontWeight, Hsla, MouseButton, Point, SharedString, Window, div, prelude::*,
    px, relative,
};

use super::{Category, Page, modal};
use crate::ui::anim::{self, HoverColors, HoverColorsExt};
use crate::ui::clock::Clock;
use crate::ui::devices::cards::{self, CardItem};
use crate::ui::devices::register::RegisterTab;
use crate::ui::devices::{Devices, UpdateAsk};
use crate::ui::dialogs::{Menu, MenuAction};
use crate::ui::icons::icon;
use crate::ui::radios::Radios;
use crate::ui::tab_stops::{BUTTON_KEYS, act, pressable, pressable_itself};
use crate::ui::theme::{
    AMBER_400, BACKGROUND, DESTRUCTIVE, EMERALD_400, FOREGROUND, HIGHLIGHT, MONO, MUTED_FG, NEUTRAL_300, NEUTRAL_500,
    PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, RED_400, SURFACE_HOVER, alpha, border, border_hover, rgb, row_hover_bg,
    selected_bg, selected_fg,
};
use crate::ui::trial::{Setup, logo, product_mark, setup_over, system_mark};
use crate::ui::{Link, Root, Screen, ScrollFocus, focus_ring::FocusRingExt, tooltip, touch, trial};

#[cfg(all(test, target_os = "linux"))]
mod tests;

const AGENTS: [Product; 4] = [Product::Claude, Product::Codex, Product::Antigravity, Product::Qwen];
const TOOLS: [Product; 2] = [Product::Git, Product::GitHub];

/// What a machine's 「…」 is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::ui) struct MachineMenu {
    pub(in crate::ui) part: Part,
    /// gasho-hub runs on it: its registration is not to be revoked from here.
    hub: bool,
    /// This app knows how to connect to it.
    placed: bool,
    /// There is no Gasho server, which has its registration.
    direct: bool,
}

/// What a machine's 「…」 offers: the version it came from, its name or how it is connected to, and revoking it. On the
/// direct way, the version alone.
pub(in crate::ui) fn menu_items(live: &super::Live, menu: &MachineMenu) -> Vec<CardItem> {
    let id = match &menu.part {
        Part::Daemon(id) | Part::Senju(id) => Some(id.as_str()),
        Part::Hub => None,
    };
    let mut items: Vec<CardItem> = (cards::card_items(live, id, false).into_iter())
        .filter(|item| match &item.action {
            // Its update has a button of its own.
            Some(MenuAction::DeviceUpdate(target)) => target.back,
            _ if menu.direct => false,
            Some(MenuAction::DeviceRename(_)) => !menu.placed,
            Some(MenuAction::DeviceRevoke(_)) => !menu.hub,
            _ => true,
        })
        .collect();
    if let (true, Some(id)) = (menu.placed && !menu.direct, id) {
        let edit = CardItem {
            label: i18n::text("setup-edit").into(),
            action: Some(MenuAction::MachineEdit(id.to_owned())),
            danger: false,
        };
        items.insert(0, edit);
    }
    items
}

impl Root {
    /// The page of the machine `part` is on, or the list of them.
    pub(in crate::ui) fn open_machine(&mut self, part: Option<Part>, cx: &mut Context<Self>) {
        let device = match &part {
            Some(Part::Daemon(id)) => Some(id.clone()),
            _ => None,
        };
        let changed = self.settings_page(cx).machine != part;
        self.change_settings(cx, |settings| settings.machine = part);
        if changed {
            self.settings_page(cx).scroll.set_offset(Point::default());
        }
        if let Some(setup) = setup_over(self).cloned() {
            setup.update(cx, |setup, cx| setup.look_at(device, cx));
        }
        cx.notify();
    }

    /// 「端末」 of the settings opens, at its list.
    pub(in crate::ui) fn show_machines(&mut self, cx: &mut Context<Self>) {
        self.change_settings(cx, |settings| settings.nav.show(Category::Devices));
        self.open_machine(None, cx);
        self.devices_reload(cx);
    }

    /// Whether 「端末」 of the settings is what is shown.
    pub(in crate::ui) fn machines_shown(&self, cx: &gpui::App) -> bool {
        self.settings_modal_open() && self.settings_page(cx).category() == Some(Category::Devices)
    }

    /// 「更新」 of a machine: asked first, of all that runs on it and can be updated.
    fn ask_update_machine(&mut self, targets: Vec<Target>, window: &Window, cx: &mut Context<Self>) {
        self.confirm_device_action(UpdateAsk::Together(trial::TogetherAsk { targets }), window, cx);
    }

    /// 「接続内容を編集」.
    pub(in crate::ui) fn edit_machine(&mut self, device: &str, cx: &mut Context<Self>) {
        if let Some(setup) = setup_over(self).cloned() {
            setup.update(cx, |setup, cx| setup.edit_over(device, cx));
        }
    }

    /// The machines as they are shown.
    pub(in crate::ui) fn machine_rows(&self, cx: &gpui::App) -> Vec<Machine> {
        let Screen::Connected(live) = &self.screen else {
            return vec![];
        };
        rows_of(live, &self.devices.read(cx).page)
    }

    /// What else is registered from the machine of `id`: its gasho-senju, whose registration goes with its gasho-daemon's.
    pub(in crate::ui) fn registered_beside(&self, id: &str, cx: &gpui::App) -> Vec<String> {
        let rows = self.machine_rows(cx);
        let of_it = Part::Daemon(id.to_owned());
        (rows.into_iter().filter(|row| row.has(&of_it)))
            .filter_map(|row| row.senju)
            .collect()
    }
}

/// The machines `live` tells of, with those registered that never connected.
fn rows_of(live: &super::Live, devices: &Devices) -> Vec<Machine> {
    let never: Vec<(String, String)> = (devices.rows.iter().flatten())
        .filter(|d| d.kind == "machine" && !live.machines.list.iter().any(|m| m.id == d.id))
        .map(|d| (d.id.clone(), d.name.clone()))
        .collect();
    let rows = machines::rows(&live.machines, &never, matches!(live.link, Link::Online));
    if live.direct { machines::without_hub(rows) } else { rows }
}

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Primary,
    Outline,
    Ghost,
}

/// What the category is drawn from.
struct Drawn<'a, 'b> {
    page: &'a Page<'a>,
    devices: &'a Devices,
    setup: Option<&'a Setup>,
    rows: Vec<Machine>,
    online: bool,
    /// There is no Gasho server: nothing is registered with one, renamed nor revoked from here.
    direct: bool,
    clock: Clock,
    cx: &'a Context<'b, Root>,
}

/// 「端末」: the list, or the page of the machine opened.
pub(in crate::ui) fn sections(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    let devices = &page.root.devices.read(cx).page;
    let drawn = Drawn {
        page,
        devices,
        setup: setup_over(page.root).map(|setup| setup.read(cx)),
        rows: rows_of(page.live, devices),
        online: matches!(page.live.link, Link::Online),
        direct: page.live.direct,
        clock: Clock::new(now_ms()),
        cx,
    };
    let held = match drawn.opened() {
        Some(machine) => drawn.machine(machine),
        None if drawn.direct => vec![drawn.app(), drawn.list(), drawn.register()],
        None => vec![drawn.app(), drawn.list(), drawn.others()],
    };
    if let Some(d) = crate::ui::devices::register::open(page.live, cx) {
        d.redraw_with(&drawn.clock);
    }
    devices.redraw_at.set(drawn.clock.changes.get());
    let last = held.len() - 1;
    (held.into_iter().enumerate())
        .map(|(i, section)| {
            section
                .px_4()
                .pt(px(if i == 0 { 4. } else { 18. }))
                .pb(px(if i == last { 28. } else { 18. }))
        })
        .collect()
}

/// 「‹ 端末」 over a machine's page, which goes back to the list.
pub(super) fn back(page: &Page, cx: &Context<Root>) -> Option<AnyElement> {
    let at = page.settings.machine.as_ref()?;
    rows_of(page.live, &page.root.devices.read(cx).page)
        .iter()
        .any(|row| row.has(at))
        .then(|| {
            super::nav::back(
                "machines-to-list",
                i18n::text("devices-title").into(),
                &page.settings.stops.get("machines-to-list", cx),
                act(cx, |this, _, cx| this.open_machine(None, cx)),
            )
            .into_any_element()
        })
}

/// What 「端末を追加」 says over the code.
pub(in crate::ui) fn device_note(server: &str) -> Div {
    let label = |id: &str| said(i18n::text(id));
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(said(i18n::text("machines-device-add-note")).line_height(relative(1.7)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(label("machines-device-address"))
                .child(
                    div()
                        .debug_selector(|| "register-address".into())
                        .font_family(MONO)
                        .text_size(px(14.))
                        .child(server.to_owned()),
                ),
        )
        .child(label("machines-device-code").mb(px(-12.)))
}

fn card() -> Div {
    div()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
}

/// What is said under a name.
fn said(text: impl IntoElement) -> Div {
    div().text_size(px(13.)).text_color(MUTED_FG()).child(text)
}

fn heading(title: &str, add: Option<AnyElement>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .min_h(px(32.))
        .mb(px(10.))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .child(i18n::text(title)),
        )
        .children(add)
}

fn going(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.))
        .min_h(px(36.))
        .text_size(px(13.))
        .text_color(MUTED_FG())
        .child(anim::spinner(id, "loader-circle", 14., MUTED_FG()))
        .child(text.into())
}

/// A version, and the one it can be updated to.
fn version(from: Option<&str>, to: Option<&str>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap_x(px(10.))
        .font_family(MONO)
        .text_size(px(12.5))
        .text_color(MUTED_FG())
        .children(from.map(str::to_owned))
        .children(to.map(|to| div().text_color(rgb(EMERALD_400)).child(i18n::from_to(None, to))))
}

/// Keeps a press on `control` from the row it is in.
fn apart(control: AnyElement) -> Div {
    div()
        .flex_none()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(control)
}

impl Drawn<'_, '_> {
    fn opened(&self) -> Option<&Machine> {
        let at = self.page.settings.machine.as_ref()?;
        self.rows.iter().find(|row| row.has(at))
    }

    /// A button `height` high, which does `f`.
    #[allow(clippy::too_many_arguments)]
    fn button(
        &self,
        id: impl Into<SharedString>,
        look: Look,
        height: f32,
        glyph: Option<&'static str>,
        label: impl Into<SharedString>,
        usable: bool,
        f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
    ) -> AnyElement {
        let id = id.into();
        let selector = id.clone();
        let (rest, over, ink): (Hsla, Hsla, Hsla) = match look {
            Look::Primary => (PRIMARY().into(), NEUTRAL_300().into(), PRIMARY_FG().into()),
            Look::Outline => (alpha(HIGHLIGHT(), 0).into(), HIGHLIGHT().into(), FOREGROUND().into()),
            Look::Ghost => (alpha(HIGHLIGHT(), 0).into(), HIGHLIGHT().into(), MUTED_FG().into()),
        };
        let button = div()
            .id(id.clone())
            .debug_selector(move || selector.to_string())
            .h(px(height))
            .px(px(if height < 36. { 12. } else { 14. }))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .rounded(px(RADIUS_LG))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(ink)
            .when(look == Look::Outline, |b| b.border_1().border_color(border_hover()))
            .when(usable, |b| b.cursor_pointer())
            .when(!usable, |b| b.opacity(0.5))
            // What leads out of the app says so after its words.
            .when(glyph == Some("external-link"), |b| b.flex_row_reverse())
            .children(glyph.map(|glyph| icon(glyph, 15., ink)))
            .child(label.into())
            .hover_colors(HoverColors::default().bg(rest, if usable { over } else { rest }));
        pressable(
            button,
            &self.page.settings.stops.get(id, self.cx),
            BUTTON_KEYS,
            usable.then(|| act(self.cx, f)),
        )
    }

    /// A square button with an icon alone.
    fn icon_button(
        &self,
        id: impl Into<SharedString>,
        glyph: &'static str,
        name: Option<&str>,
        f: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
    ) -> AnyElement {
        let id = id.into();
        let selector = id.clone();
        pressable(
            div()
                .id(id.clone())
                .debug_selector(move || selector.to_string())
                .size(px(32.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(RADIUS_LG))
                .cursor_pointer()
                .when_some(name, |b, name| b.tooltip(tooltip::text(i18n::text(name))))
                .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
                .child(icon(glyph, 15., MUTED_FG())),
            &self.page.settings.stops.get(id, self.cx),
            BUTTON_KEYS,
            Some(act(self.cx, f)),
        )
    }

    /// The 「…」 that opens `menu`.
    fn menu(&self, key: &str, menu: impl Fn() -> Menu + 'static) -> AnyElement {
        let triggers = self.devices.triggers.clone();
        let (key, opens) = (key.to_owned(), key.to_owned());
        let button = self.icon_button(
            format!("machine-menu-{key}"),
            "ellipsis-vertical",
            None,
            move |this, _, cx| this.open_card_menu(menu(), &opens, cx),
        );
        div()
            .flex_none()
            .child(button)
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(bounds) = bounds.first() {
                    triggers.borrow_mut().insert(key.clone(), *bounds);
                }
            })
            .into_any_element()
    }

    /// This app, over the rest: its version, when the latest ones were looked for, and what can be updated.
    fn app(&self) -> Div {
        let (root, cx, narrow) = (self.page.root, self.cx, self.page.narrow);
        let app = root.app_update(&self.page.settings.stops, cx);
        let standing = cards::standing(
            self.page.live,
            self.devices,
            &root.together,
            app.part.as_ref(),
            false,
            &self.clock,
        );
        let latest = self.page.live.machines.latest.as_ref();
        let targets = trial::together_targets(root);
        let this = (self.devices.rows.iter().flatten()).find(|d| d.current);
        let checked = latest
            .filter(|l| l.error.is_none())
            .and_then(|l| l.checked_at)
            .map(|at| i18n::text_with("devices-checked", [("ago", self.clock.relative(at).into())]));
        let summary = &standing.summary;
        let (words, sub, warns) = match (summary.mark, checked) {
            _ if self.online && latest.is_some_and(|l| l.checking) => {
                (i18n::text("machines-checking").into(), None, false)
            }
            (SummaryMark::Latest, Some(checked)) => (
                i18n::dotted([i18n::text("machines-all-latest").into_owned(), checked]),
                None,
                false,
            ),
            (SummaryMark::Up, Some(checked)) if !targets.is_empty() => (checked, None, false),
            (mark, _) => (summary.title.clone(), summary.sub.clone(), mark == SummaryMark::Warn),
        };
        let check = (summary.check && !latest.is_some_and(|l| l.checking)).then(|| {
            self.icon_button(
                "machines-check",
                "refresh-cw",
                Some("devices-check-now"),
                |this, _, cx| this.check_latest(cx),
            )
        });
        let to = targets.iter().find(|t| t.kind == Kind::App).map(|t| t.to.as_str());
        // In a window this narrow, the button has no room beside the name: it is under it. 「⋮」 stays at the top, over the
        // room the name leaves it, and what is under the name has the whole width.
        let under = self.page.sidebar.window_width < 380.;
        let about = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_baseline()
                    .gap_x(px(10.))
                    .when(under && this.is_some(), |b| b.pr(px(36.)))
                    .child(
                        div()
                            .text_size(px(20.))
                            .line_height(relative(1.4))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(APP),
                    )
                    .children(this.map(|d| {
                        said(d.name.clone())
                            .debug_selector(|| "machines-app-name".into())
                            .min_w_0()
                            .max_w_full()
                    })),
            )
            .child(
                version(Some(env!("CARGO_PKG_VERSION")), to)
                    .debug_selector(|| "machines-app-version".into())
                    .mt(px(3.)),
            )
            // On the direct way, gasho-daemon is what looks for the versions, where it does: nothing is known without it.
            .when(!self.direct || (self.online && latest.is_some()), |b| {
                b.child(
                    div()
                        .mt(px(2.))
                        .min_h(px(32.))
                        .flex()
                        .items_center()
                        .gap(px(2.))
                        .child(
                            said(words)
                                .debug_selector(|| "machines-checked".into())
                                .min_w_0()
                                .when(warns, |b| b.text_color(rgb(AMBER_400))),
                        )
                        .children(check),
                )
                .children(sub.map(said))
            });
        let menu = this.map(|d| {
            let card = d.id.clone();
            self.menu("app", move || Menu::DeviceCard {
                card: Some(card.clone()),
                running: false,
            })
        });
        let (menu, over) = if under { (None, menu) } else { (menu, None) };
        let actions = (app.action.is_some() || menu.is_some()).then(|| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(4.))
                .when(under, |b| b.w_full().pl(px(76.)))
                .children(app.action)
                .children(menu)
        });
        let top = div()
            .flex()
            .when(narrow, |b| {
                b.flex_wrap()
                    .gap(px(16.))
                    .pt(px(20.))
                    .pr(px(12.))
                    .pb(px(20.))
                    .pl(px(16.))
            })
            .when(!narrow, |b| {
                b.gap(px(20.)).pt(px(24.)).pr(px(16.)).pb(px(24.)).pl(px(24.))
            })
            .items_center()
            .child(self.hands(if narrow { 60. } else { 80. }))
            .child(about)
            .children(actions)
            .relative()
            .children(over.map(|menu| div().absolute().top(px(18.)).right(px(12.)).child(menu)));
        let notes = cards::notes("machines-app", app.note.into_iter().collect(), false);
        let out = (!targets.is_empty() && self.online).then(|| self.update_all(&targets, standing.changes));
        div().child(
            card()
                .debug_selector(|| "machines-app".into())
                .child(top)
                .children(root.gassho.on().then(|| self.gassho_mode()))
                .children(notes)
                .children(app.done.map(|done| {
                    div().mx_4().mb_4().h(px(3.)).rounded_full().bg(border()).child(
                        div()
                            .h_full()
                            .rounded_full()
                            .bg(FOREGROUND())
                            .w(relative(done.clamp(0., 1.))),
                    )
                }))
                .children(out),
        )
    }

    /// Gasho's 🙏, which 合掌モード's easter egg (`ui/gassho.rs`) starts from: its place is empty while that is open.
    fn hands(&self, size: f32) -> impl IntoElement + use<> {
        let gassho = &self.page.root.gassho;
        let at = gassho.logo.clone();
        div()
            .on_children_prepainted(move |bounds, _, _| {
                if let Some(bounds) = bounds.first() {
                    at.set(*bounds);
                }
            })
            .id("machines-app-logo")
            .debug_selector(|| "machines-app-logo".into())
            .flex_none()
            .when(gassho.open(), |b| b.invisible())
            .on_click(self.cx.listener(|this, _, window, cx| this.tap_gassho(window, cx)))
            .child(logo(size))
    }

    /// That 合掌モード is on, and 「オフにする」.
    fn gassho_mode(&self) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(4.))
            .px(px(if self.page.narrow { 16. } else { 24. }))
            .pb(px(16.))
            .child(said(i18n::text("machines-gassho-on")))
            .child(said("·"))
            .child(self.button(
                "machines-gassho-off",
                Look::Ghost,
                32.,
                None,
                i18n::text("machines-gassho-turn-off"),
                true,
                |this, _, cx| this.set_gassho_mode(false, cx),
            ))
    }

    /// That updates are out, and 「すべて更新」.
    fn update_all(&self, targets: &[Target], changes: Option<String>) -> Div {
        let lines = machines::lines(targets, &self.rows);
        let out = i18n::text_with("devices-update-out", [("version", highest_to(targets).into())]);
        let changes = changes.or_else(|| {
            let app = targets.iter().find(|t| t.kind == Kind::App)?;
            Some(gasho_gpui::bulk_update::app_changes_url(app.from.as_deref()?, &app.to))
        });
        div()
            .debug_selector(|| "machines-updates".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.))
            .gap_y(px(10.))
            .pt(px(14.))
            .pr(px(16.))
            .pb(px(14.))
            .pl(px(24.))
            .border_t_1()
            .border_color(border())
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).child(out))
                    .children(
                        machines::can_update(&lines)
                            .map(|can| said(can).debug_selector(|| "machines-can-update".into())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.))
                    .children(changes.map(|url| {
                        self.button(
                            "machines-changes",
                            Look::Ghost,
                            36.,
                            Some("external-link"),
                            i18n::text("devices-see-changes"),
                            true,
                            move |_, _, cx| cx.open_url(&url),
                        )
                    }))
                    .child(self.button(
                        "machines-update-all",
                        Look::Primary,
                        36.,
                        None,
                        i18n::text("machines-update-all"),
                        true,
                        |this, window, cx| this.ask_update_all(window, cx),
                    )),
            )
    }

    /// The machines, a row each, and those a gasho-daemon goes on now.
    fn list(&self) -> Div {
        // Neither the web nor Android has an ssh, and a phone is not where a server is set up from.
        // Nor is there a Gasho server to register a machine with on the direct way.
        let has_ssh = !cfg!(any(target_family = "wasm", target_os = "android"));
        let can_add = self.setup.is_some() && !self.direct && !touch::on() && has_ssh;
        let add = can_add.then(|| {
            self.button(
                "machines-add",
                Look::Ghost,
                36.,
                Some("plus"),
                i18n::text("setup-machine-add"),
                self.online,
                |this, _, cx| {
                    if let Some(setup) = setup_over(this).cloned() {
                        setup.update(cx, Setup::add_over);
                    }
                },
            )
        });
        let updates: Vec<Vec<Target>> = self.rows.iter().map(|row| self.updates(row)).collect();
        let any = updates.iter().any(|targets| !targets.is_empty());
        let rows = (self.rows.iter().zip(updates)).map(|(row, targets)| self.row(row, targets, any));
        let coming = self.coming();
        let received = self.page.live.machines.received;
        let list = if rows.len() + coming.len() > 0 {
            card().overflow_hidden().children(
                (rows.chain(coming).enumerate())
                    .map(|(i, row)| div().when(i > 0, |b| b.border_t_1().border_color(border())).child(row)),
            )
        } else {
            let none = match (self.online, received) {
                (false, _) => "machines-shown-once-connected",
                (true, false) => "common-loading",
                (true, true) => "machines-none",
            };
            card().p_4().child(said(i18n::text(none)))
        };
        div()
            .child(heading("setup-step-machines", add))
            .child(list.debug_selector(|| "machines-list".into()))
    }

    /// What of a machine 「更新」 updates now.
    fn updates(&self, machine: &Machine) -> Vec<Target> {
        if self.online {
            machines::updates(machine, &self.page.live.machines)
        } else {
            vec![]
        }
    }

    fn info(&self, machine: &Machine) -> Option<&MachineInfo> {
        let id = machine.daemon.as_ref()?;
        self.page.live.machines.list.iter().find(|m| m.id == *id)
    }

    fn senju(&self, machine: &Machine) -> Option<&SenjuInfo> {
        let id = machine.senju.as_ref()?;
        (self.page.live.machines.senju.iter().flatten()).find(|s| s.id == *id)
    }

    fn restarts(&self, machine: &Machine) -> bool {
        (self.setup.zip(machine.daemon.as_deref())).is_some_and(|(setup, id)| setup.restarts(id))
    }

    /// How a machine stands, and whether it is on its way to another state.
    fn state(&self, machine: &Machine) -> (String, bool) {
        if self.restarts(machine) {
            return (i18n::text("machines-restarting").into(), true);
        }
        let (info, senju) = (self.info(machine), self.senju(machine));
        if machine.connected {
            let updates = (info
                .and_then(|m| m.update.as_ref())
                .is_some_and(|u| u.progress.as_ref().is_some_and(|p| p.step != "trial")))
                || senju
                    .and_then(|s| s.update.as_ref())
                    .is_some_and(|u| u.progress.is_some());
            if updates {
                return (i18n::text("machines-updating").into(), true);
            }
            return (i18n::text("common-connected").into(), false);
        }
        let seen = (self.devices.rows.iter().flatten())
            .find(|d| Some(&d.id) == machine.daemon.as_ref().or(machine.senju.as_ref()))
            .map(|d| d.last_seen_at)
            .or_else(|| senju.map(|s| s.last_seen));
        let text = match seen {
            Some(Some(at)) => cards::offline_since(self.clock.relative(at)),
            Some(None) if info.is_none() && senju.is_none() && machine.daemon.is_some() => {
                i18n::text("devices-not-connected-yet").into()
            }
            _ => i18n::text("common-offline").into(),
        };
        (text, false)
    }

    /// The line of how a machine stands.
    fn stands(&self, machine: &Machine, place: &str) -> Div {
        let (text, busy) = self.state(machine);
        let key = machine.key().to_owned();
        let mark = if busy {
            anim::spinner(
                SharedString::from(format!("{place}-busy-{key}")),
                "loader-circle",
                13.,
                MUTED_FG(),
            )
            .into_any_element()
        } else {
            let color: Hsla = if machine.connected {
                rgb(EMERALD_400).into()
            } else {
                NEUTRAL_500().into()
            };
            div().size(px(7.)).rounded_full().bg(color).into_any_element()
        };
        let (of_dot, of_line) = (format!("{place}-dot-{key}"), format!("{place}-state-{key}"));
        said(div().flex_none().debug_selector(move || of_dot).child(mark))
            .debug_selector(move || of_line)
            .flex()
            .items_center()
            .gap(px(7.))
            .child(div().min_w_0().truncate().child(text))
    }

    /// What a machine tells of its agents, or told last where it is offline.
    fn agents_of(&self, info: &MachineInfo) -> Vec<devices_cards::AgentLine> {
        let server = self.page.live.machines.server.as_ref().map(|s| s.version.as_str());
        if info.connected {
            return devices_cards::agent_lines(info, server);
        }
        let told = MachineInfo {
            connected: true,
            ..info.clone()
        };
        let mut lines = devices_cards::agent_lines(&told, server);
        lines.retain(|line| line.state != AgentState::Absent);
        lines
    }

    /// The marks of what is on a machine: its agents, and Senju.
    fn marks(&self, machine: &Machine) -> Vec<AnyElement> {
        let lines = self.info(machine).map(|m| self.agents_of(m)).unwrap_or_default();
        let marked = |name: &'static str, mark: AnyElement| {
            div()
                .id(name)
                .debug_selector(move || format!("machine-mark-{name}"))
                .flex_none()
                .tooltip(tooltip::text(name))
                .child(mark)
                .into_any_element()
        };
        let agents = (AGENTS.into_iter())
            .filter(|product| (lines.iter()).any(|line| line.agent == product.id() && line.state != AgentState::Absent))
            .map(|product| marked(product.name(), product_mark(product, 20.).into_any_element()));
        let senju = (machine.senju.is_some())
            .then(|| marked(SENJU, icon("mouse-pointer-click", 19., MUTED_FG()).into_any_element()));
        agents.chain(senju).collect()
    }

    /// 「更新」 of a machine, of `targets`.
    fn update_button(&self, key: &str, targets: Vec<Target>) -> AnyElement {
        self.button(
            format!("machine-update-{key}"),
            Look::Outline,
            32.,
            None,
            i18n::text("sidebar-devices-update"),
            true,
            move |this, window, cx| this.ask_update_machine(targets.clone(), window, cx),
        )
    }

    fn row(&self, machine: &Machine, targets: Vec<Target>, room: bool) -> AnyElement {
        let (key, part, narrow) = (machine.key().to_owned(), machine.part(), self.page.narrow);
        let faded = if machine.connected { 1. } else { 0.45 };
        let marks = self.marks(machine);
        let marks = (!marks.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .opacity(faded)
                .children(marks)
        });
        let update = (!targets.is_empty()).then(|| apart(self.update_button(&key, targets)));
        let line = div()
            .flex()
            .items_center()
            .gap(px(if narrow { 14. } else { 16. }))
            .child(
                div()
                    .flex_none()
                    .opacity(faded)
                    .child(system_mark(machine.os.name(), 26.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .debug_selector({
                                let key = key.clone();
                                move || format!("machine-name-{key}")
                            })
                            .truncate()
                            .text_size(px(15.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(machine.name.clone()),
                    )
                    .child(self.stands(machine, "machine")),
            );
        let (beside, under) = if narrow { (None, marks) } else { (marks, None) };
        let line = line
            .children(beside)
            .when(room && !(narrow && update.is_none()), |b| {
                b.child(
                    div()
                        .flex_none()
                        .min_w(px(52.))
                        .flex()
                        .justify_center()
                        .children(update),
                )
            })
            .child(icon("chevron-right", 16., MUTED_FG()));
        let stop = format!("machine-row-{key}");
        let selector = stop.clone();
        pressable_itself(
            div()
                .id(SharedString::from(stop.clone()))
                .debug_selector(move || selector)
                .w_full()
                .min_h(px(64.))
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(10.))
                .pr(px(12.))
                .pl(px(16.))
                .py(px(if narrow { 12. } else { 9. }))
                .cursor_pointer()
                .hover_now(|b| b.bg(SURFACE_HOVER()))
                .child(line)
                .children(under.map(|marks| marks.pl(px(40.)))),
            &self.page.settings.stops.get(stop, self.cx),
            BUTTON_KEYS,
            Some(act(self.cx, move |this, _, cx| {
                this.open_machine(Some(part.clone()), cx)
            })),
        )
    }

    /// The machines a gasho-daemon goes on, and those it did not.
    fn coming(&self) -> Vec<AnyElement> {
        let coming = self.setup.map(Setup::coming).unwrap_or_default();
        coming
            .into_iter()
            .map(|row| {
                let id = row.machine;
                let retry = row.failed.is_some().then(|| {
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(4.))
                        .child(self.button(
                            format!("machine-coming-again-{id}"),
                            Look::Outline,
                            32.,
                            None,
                            i18n::text("common-retry"),
                            self.online,
                            move |this, _, cx| {
                                if let Some(setup) = setup_over(this).cloned() {
                                    setup.update(cx, |setup, cx| setup.take_in_again(id, cx));
                                }
                            },
                        ))
                        .child(self.icon_button(
                            format!("machine-coming-close-{id}"),
                            "x",
                            Some("common-close"),
                            move |this, _, cx| {
                                if let Some(setup) = setup_over(this).cloned() {
                                    setup.update(cx, |setup, cx| setup.give_up_coming(id, cx));
                                }
                            },
                        ))
                });
                let state = match row.failed {
                    Some(why) => said(why).text_color(DESTRUCTIVE()),
                    None => going(("machine-coming", id as usize), i18n::text("machines-coming"))
                        .min_h_0()
                        .justify_start(),
                };
                div()
                    .debug_selector(move || format!("machine-coming-{id}"))
                    .min_h(px(64.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(16.))
                    .py(px(9.))
                    .pr(px(12.))
                    .pl(px(16.))
                    .child(div().flex_none().opacity(0.45).child(system_mark(&row.os, 26.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.))
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(row.name),
                            )
                            .child(state),
                    )
                    .children(retry)
                    .into_any_element()
            })
            .collect()
    }

    /// In place of the other devices on the direct way: that the app is on it, and the ways to a relay server: one the
    /// person has, or one the server setup makes.
    fn register(&self) -> Div {
        div().child(
            card()
                .debug_selector(|| "devices-card-direct".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(16.))
                .gap_y(px(12.))
                .py(px(14.))
                .px(px(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(i18n::text("devices-direct-state")),
                        )
                        .child(said(i18n::text("devices-direct-note")).line_height(relative(1.6))),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(self.button(
                            "direct-register",
                            Look::Outline,
                            36.,
                            None,
                            i18n::text("devices-direct-register"),
                            true,
                            |this, _, cx| trial::register_from_direct(this, cx),
                        ))
                        .child(self.button(
                            "direct-servers",
                            Look::Primary,
                            36.,
                            None,
                            i18n::text("setup-servers"),
                            true,
                            |this, _, cx| trial::open_setup_from_app(this, cx),
                        )),
                ),
        )
    }

    /// The other devices registered: the browsers, and the apps.
    fn others(&self) -> Div {
        let add = self.button(
            "machines-add-device",
            Look::Ghost,
            36.,
            Some("plus"),
            i18n::text("machines-device-add"),
            self.online,
            |this, window, cx| this.open_device_register(RegisterTab::Device, window, cx),
        );
        let rows: Option<Vec<&DeviceInfo>> = (self.devices.rows.as_ref())
            .map(|rows| rows.iter().filter(|d| d.kind == "browser" && !d.current).collect());
        let list = match rows {
            _ if !self.online => card().p_4().child(said(i18n::text("machines-shown-once-connected"))),
            _ if self.devices.error.is_some() => card()
                .p_4()
                .text_size(px(13.))
                .text_color(DESTRUCTIVE())
                .children(self.devices.error.clone()),
            None => card().p_4().child(said(i18n::text("common-loading"))),
            Some(rows) if rows.is_empty() => card().p_4().child(said(i18n::text("machines-devices-none"))),
            Some(rows) => card().children(rows.into_iter().enumerate().map(|(i, d)| self.other(d, i > 0))),
        };
        div()
            .child(heading("machines-devices", Some(add)))
            .child(list.debug_selector(|| "machines-devices".into()))
    }

    fn other(&self, d: &DeviceInfo, divided: bool) -> Div {
        let named = |of: &[&str]| of.iter().any(|name| d.name.contains(name));
        let glyph = if named(&["iPhone", "iPad", "Android"]) {
            "smartphone"
        } else if named(&["Firefox", "Chrome", "Safari", "Edge"]) {
            "globe"
        } else {
            "laptop"
        };
        let (id, card) = (d.id.clone(), Some(d.id.clone()));
        div()
            .debug_selector(move || format!("machines-device-{id}"))
            .min_h(px(56.))
            .flex()
            .items_center()
            .gap(px(16.))
            .py(px(8.))
            .pr(px(8.))
            .pl(px(16.))
            .when(divided, |b| b.border_t_1().border_color(border()))
            .child(
                div()
                    .flex_none()
                    .w(px(26.))
                    .flex()
                    .justify_center()
                    .child(icon(glyph, 20., NEUTRAL_300())),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(d.name.clone()),
            )
            .child(
                said(cards::last_seen(d.last_seen_at, |at| self.clock.relative(at)))
                    .id(SharedString::from(format!("machines-seen-{}", d.id)))
                    .flex_none()
                    .tooltip(tooltip::text(i18n::text("devices-last-seen"))),
            )
            .child(self.menu(&d.id, move || Menu::DeviceCard {
                card: card.clone(),
                running: false,
            }))
    }

    /// A machine's page.
    fn machine(&self, machine: &Machine) -> Vec<Div> {
        let targets = self.updates(machine);
        let mut held = vec![self.head(machine, &targets)];
        held.extend(self.not_reached(machine));
        held.extend(self.notes(machine));
        held.extend(self.software(machine));
        held.extend(self.screen(machine));
        held.push(self.versions(machine, &targets));
        held
    }

    /// Whether this app knows how to connect to the machine.
    fn placed(&self, machine: &Machine) -> bool {
        (self.setup.zip(machine.daemon.as_deref())).is_some_and(|(setup, id)| setup.place_of(id).is_some())
    }

    fn head(&self, machine: &Machine, targets: &[Target]) -> Div {
        let key = machine.key();
        let menu = MachineMenu {
            part: machine.part(),
            hub: machine.hub,
            placed: self.placed(machine),
            direct: self.direct,
        };
        let menu = (!menu_items(self.page.live, &menu).is_empty())
            .then(|| self.menu(key, move || Menu::Machine(menu.clone())));
        let update = (!targets.is_empty()).then(|| {
            let to = i18n::text_with("devices-menu-update", [("version", highest_to(targets).into())]);
            let targets = targets.to_vec();
            self.button(
                "machine-update",
                Look::Primary,
                36.,
                None,
                to,
                true,
                move |this, window, cx| this.ask_update_machine(targets.clone(), window, cx),
            )
        });
        div().child(
            div()
                .debug_selector(|| "machine-page".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(16.))
                .gap_y(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(200.))
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(div().flex_none().child(system_mark(machine.os.name(), 32.)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(17.))
                                        .line_height(relative(1.35))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(machine.name.clone()),
                                )
                                .child(self.stands(machine, "machine-page").mt(px(3.))),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .children(update)
                        .children(menu),
                ),
        )
    }

    /// What to do about a machine that does not answer, where this app can start its gasho-daemon again.
    fn not_reached(&self, machine: &Machine) -> Option<Div> {
        if machine.connected || !self.placed(machine) || touch::on() {
            return None;
        }
        let id = machine.daemon.clone()?;
        let why = (self.setup.and_then(|setup| setup.not_restarted(&id))).map(str::to_owned);
        let button = if self.restarts(machine) {
            going("machine-restarting", i18n::text("machines-restarting")).into_any_element()
        } else {
            self.button(
                "machine-restart",
                Look::Outline,
                36.,
                None,
                i18n::text("machines-restart"),
                true,
                move |this, _, cx| {
                    if let Some(setup) = setup_over(this).cloned() {
                        setup.update(cx, |setup, cx| setup.restart(&id, cx));
                    }
                },
            )
        };
        Some(
            div()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(16.))
                        .gap_y(px(12.))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(220.))
                                .text_size(px(14.))
                                .line_height(relative(1.6))
                                .child(i18n::text("machines-not-reached")),
                        )
                        .child(button),
                )
                .children(why.map(|why| said(why).mt_2().text_color(DESTRUCTIVE()))),
        )
    }

    /// What is to be done about what runs on the machine: an update that failed or went back, or is done by a command.
    fn notes(&self, machine: &Machine) -> Option<Div> {
        let (live, root) = (self.page.live, self.page.root);
        let machines = &live.machines;
        let standing = cards::standing(live, self.devices, &root.together, None, false, &self.clock);
        let failure = |id: Option<&str>| trial::update_together_failure(&root.together, id);
        let mut notes: Vec<CardNote> = vec![];
        if machine.hub {
            notes.extend(devices_cards::hub_notes(
                machines.server.as_ref(),
                self.online,
                standing.hub.lost,
                failure(None).as_deref(),
                &self.clock,
            ));
        }
        if let Some(info) = self.info(machine) {
            let id = Some(info.id.as_str());
            let lost = (standing.machines.iter()).any(|part| part.machine.as_deref() == id && part.lost);
            notes.extend(devices_cards::machine_notes(
                info,
                machines.latest.as_ref(),
                lost,
                failure(id).as_deref(),
                &self.clock,
            ));
        }
        if let Some(senju) = self.senju(machine) {
            notes.extend(senju::notes(senju));
            notes.extend(trial::senju_update_notes(live, &root.together, senju));
        }
        cards::notes("machine", notes, false).map(|notes| div().child(notes.px_0().pb_0()))
    }

    /// The agents, Git and the GitHub CLI of a machine with a gasho-daemon.
    fn software(&self, machine: &Machine) -> Option<Div> {
        let info = self.info(machine)?;
        let lines = self.agents_of(info);
        let wide = modal::section_width(self.page) >= 600.;
        let faded = if machine.connected { 1. } else { 0.5 };
        let mut troubles = vec![];
        let mut at = |product: Product| {
            let at = self.setup.and_then(|setup| setup.product_at(&info.id, product));
            match &at {
                Some(At::Failed(why)) => troubles.push(
                    said(trial::not_installed(product.name(), &machine.name, why))
                        .text_color(DESTRUCTIVE())
                        .mt(px(12.)),
                ),
                Some(At::Manual(command)) => {
                    troubles.push(trial::at_terminal(&machine.name, &[command.as_str()]).mt(px(12.)));
                }
                _ => {}
            }
            at
        };
        let line = |product: Product| lines.iter().find(|line| line.agent == product.id());
        let agents: Vec<Div> = (AGENTS.into_iter())
            .map(|product| {
                let at = at(product);
                let line = line(product);
                let version = (line.and_then(|line| line.version.clone()))
                    .or_else(|| self.setup.and_then(|setup| setup.product_version(&info.id, product)));
                card()
                    .debug_selector(move || format!("software-{}", product.id()))
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(px(22.))
                    .px(px(14.))
                    .pb(px(14.))
                    .opacity(faded)
                    .child(product_mark(product, 40.))
                    .child(
                        div()
                            .mt(px(14.))
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(product.name()),
                    )
                    .child(
                        div()
                            .debug_selector(move || format!("software-version-{}", product.id()))
                            .h(px(20.))
                            .font_family(MONO)
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .text_color(MUTED_FG())
                            .children(version),
                    )
                    .child(
                        div()
                            .w_full()
                            .mt(px(10.))
                            .flex()
                            .flex_col()
                            .children(self.product_action(machine, info, product, at, line)),
                    )
            })
            .collect();
        // An older gasho-daemon does not tell of them.
        let tools: Vec<Div> = (TOOLS.into_iter())
            .filter_map(|product| {
                let at = at(product)?;
                let version = self.setup.and_then(|setup| setup.product_version(&info.id, product));
                Some(
                    card()
                        .debug_selector(move || format!("software-{}", product.id()))
                        .min_h(px(68.))
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .py(px(12.))
                        .pr(px(16.))
                        .pl(px(18.))
                        .opacity(faded)
                        .child(product_mark(product, 28.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(product.name()),
                                )
                                .children(version.map(|version| {
                                    div()
                                        .truncate()
                                        .font_family(MONO)
                                        .text_size(px(12.))
                                        .text_color(MUTED_FG())
                                        .child(version)
                                })),
                        )
                        .children(self.product_action(machine, info, product, Some(at), None)),
                )
            })
            .collect();
        Some(
            div()
                .debug_selector(|| "machine-software".into())
                .child(heading("machines-software", None))
                .child(
                    div()
                        .grid()
                        .grid_cols(if wide { 4 } else { 2 })
                        .gap(px(12.))
                        .children(agents),
                )
                .when(!tools.is_empty(), |b| {
                    b.child(
                        div()
                            .mt(px(12.))
                            .grid()
                            .grid_cols(if self.page.narrow { 1 } else { 2 })
                            .gap(px(12.))
                            .children(tools),
                    )
                })
                .children(troubles),
        )
    }

    /// The button of a product, or how it stands. `line`: what the working server itself tells of an agent, for an older
    /// one that does not tell of what is installed.
    fn product_action(
        &self,
        machine: &Machine,
        info: &MachineInfo,
        product: Product,
        at: Option<At>,
        line: Option<&devices_cards::AgentLine>,
    ) -> Option<AnyElement> {
        let git = product == Product::Git;
        let (id, usable) = (info.id.clone(), machine.connected && info.can_set_up_tools);
        let acts = |label: &str| {
            let id = id.clone();
            self.button(
                format!("software-act-{}", product.id()),
                Look::Outline,
                36.,
                None,
                i18n::text(label),
                usable,
                move |this, _, cx| {
                    if let Some(setup) = setup_over(this).cloned() {
                        setup.update(cx, |setup, cx| setup.act_on_device(&id, product, cx));
                    }
                },
            )
        };
        let stands = |label: SharedString| {
            div()
                .debug_selector(move || format!("software-stands-{}", product.id()))
                .min_h(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .text_size(px(13.))
                .text_color(MUTED_FG())
                .child(icon("check", 14., MUTED_FG()))
                .child(label)
                .into_any_element()
        };
        let busy = |label: &str| {
            going(
                SharedString::from(format!("software-busy-{}", product.id())),
                i18n::text(label),
            )
            .into_any_element()
        };
        Some(match at {
            Some(At::Missing) => acts("setup-install"),
            Some(At::Waiting) => busy("setup-waiting"),
            Some(At::Running) => busy("setup-installing"),
            Some(At::Failed(_) | At::Manual(_)) => acts("common-retry"),
            Some(At::Login) => acts(if git { "setup-git-set" } else { "setup-login" }),
            Some(At::Done) => stands(i18n::text(if git { "setup-git-done" } else { "setup-logged-in" }).into()),
            None => match line? {
                line if line.state == AgentState::Ok => stands(i18n::text("setup-logged-in").into()),
                line => said(line.note.clone()?).text_center().into_any_element(),
            },
        })
    }

    /// What the sessions may do with the screen of a machine with a gasho-senju.
    fn screen(&self, machine: &Machine) -> Option<Div> {
        let senju = self.senju(machine)?;
        let (live, settings, cx) = (self.page.live, self.page.settings, self.cx);
        let id = senju.id.clone();
        let sending = live.senju.policy_sending(&id);
        let shown = sending.unwrap_or_else(|| senju::policy_of(senju));
        let stop = settings.stops.stop(format!("senju-policy-{id}"), cx);
        let focus = ScrollFocus {
            handle: stop.focus.clone(),
            layout: stop.scroll().clone(),
        };
        let device = id.clone();
        let columns = if self.page.narrow { 1 } else { 2 };
        let radios = Radios::new(
            vec![true; POLICIES.len()],
            POLICIES.iter().position(|policy| policy.id == shown),
            Some(&focus),
            &settings.scroll,
            cx,
            move |this, at, cx| this.set_senju_policy(&device, POLICIES[at].id, cx),
        );
        let options = POLICIES.iter().enumerate().map(|(at, policy)| {
            let on = shown == policy.id;
            let ring = if on { selected_fg(FOREGROUND()) } else { NEUTRAL_500() };
            let circle = div()
                .flex_none()
                .mt(px(1.))
                .size(px(18.))
                .rounded_full()
                .border_1()
                .border_color(ring)
                .flex()
                .items_center()
                .justify_center()
                .when(on, |b| b.child(div().size(px(8.)).rounded_full().bg(ring)));
            let option = div()
                .id(("machine-policy", at))
                .debug_selector(move || format!("machine-policy-{at}"))
                .flex()
                .items_start()
                .gap(px(12.))
                .px(px(12.))
                .py(px(11.))
                .rounded(px(RADIUS_XL))
                .when(on, |b| {
                    b.bg(selected_bg(HIGHLIGHT())).text_color(selected_fg(FOREGROUND()))
                })
                .when(sending.is_none(), |b| b.cursor_pointer())
                .when(sending.is_some(), |b| b.opacity(0.6))
                .hover_now(|b| {
                    if !on && sending.is_none() {
                        b.bg(row_hover_bg(alpha(HIGHLIGHT(), 0)))
                    } else {
                        b
                    }
                })
                .child(circle.focus_ring(radios.focus(at)).browser_outline())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(i18n::text(policy.label)),
                        )
                        .child(
                            said(i18n::text(policy.note))
                                .text_size(px(12.5))
                                .line_height(relative(1.5)),
                        ),
                );
            radios.option(at, option)
        });
        let operator = senju.operator.as_ref().map(|operator| {
            let (before, after) = i18n::around("senju-operator", "session", []);
            let (machine, session, device) = (operator.machine.clone(), operator.session_id.clone(), id.clone());
            div()
                .debug_selector(|| "machine-operator".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(12.))
                .gap_y(px(8.))
                .mt(px(6.))
                .mx(px(6.))
                .pt(px(10.))
                .px(px(6.))
                .pb(px(6.))
                .border_t_1()
                .border_color(border())
                .child(
                    said(before)
                        .flex_1()
                        .min_w(px(180.))
                        .flex()
                        .flex_wrap()
                        .child(
                            div()
                                .text_color(FOREGROUND())
                                .child(senju::screen_session_name(operator, &live.machines.list)),
                        )
                        .child(after),
                )
                .child(self.button(
                    "machine-revoke",
                    Look::Outline,
                    32.,
                    None,
                    i18n::text("senju-revoke"),
                    self.online,
                    move |this, _, cx| this.revoke_screen(&machine, &session, &device, cx),
                ))
        });
        let stopped = matches!(senju::senju_state(senju), SenjuState::Stopped | SenjuState::NeedsHuman);
        let error = live.senju.policy_error(&id);
        Some(
            div()
                .debug_selector(|| "machine-screen".into())
                .child(heading("machines-screen", None))
                .child(
                    card()
                        .p(px(6.))
                        .child(
                            said(i18n::text("senju-policy-heading"))
                                .pt(px(10.))
                                .px(px(12.))
                                .pb(px(8.)),
                        )
                        .child(div().grid().grid_cols(columns).gap(px(4.)).children(options))
                        .children(operator),
                )
                .when(stopped, |b| {
                    b.child(
                        said(senju::state_text(senju::senju_state(senju)))
                            .mt_2()
                            .text_color(rgb(AMBER_400)),
                    )
                })
                .children(error.map(|error| said(error).mt_2().text_color(rgb(RED_400)))),
        )
    }

    /// How this app connects to the machine, where it added it, and the versions of what runs on it.
    fn versions(&self, machine: &Machine, targets: &[Target]) -> Div {
        let to = |is: fn(&Kind) -> bool| targets.iter().find(|t| is(&t.kind)).map(|t| t.to.as_str());
        let server = self.page.live.machines.server.as_ref();
        let named = self.page.narrow;
        let line = |label: SharedString, held: AnyElement| {
            div()
                .min_h(px(52.))
                .flex()
                .items_center()
                .gap(px(12.))
                .py(px(8.))
                .pl(px(20.))
                .pr(px(20.))
                .child(
                    div()
                        .flex_none()
                        .w(px(if named { 96. } else { 112. }))
                        .text_size(px(14.))
                        .child(label),
                )
                .child(held)
        };
        let place = (self.setup.zip(machine.daemon.as_deref())).and_then(|(setup, id)| setup.place_of(id));
        let mut held: Vec<Div> = vec![];
        if let Some(place) = place {
            let id = machine.daemon.clone().unwrap_or_default();
            held.push(
                line(
                    i18n::text("setup-add-host").into(),
                    div()
                        .debug_selector(|| "machine-host".into())
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_family(MONO)
                        .text_size(px(12.5))
                        .text_color(MUTED_FG())
                        .child(place.address())
                        .into_any_element(),
                )
                .pr(px(10.))
                .child(self.button(
                    "machine-edit",
                    Look::Ghost,
                    32.,
                    None,
                    i18n::text("machines-edit"),
                    true,
                    move |this, _, cx| this.edit_machine(&id, cx),
                )),
            );
        }
        let shown = |part: &'static str, from: Option<&str>, to: Option<&str>| {
            version(from.or(Some("-")), to)
                .debug_selector(move || format!("machine-version-{part}"))
                .flex_1()
                .min_w_0()
                .into_any_element()
        };
        if let Some(server) = server.filter(|_| machine.hub) {
            let to = to(|kind| *kind == Kind::Hub);
            held.push(line(
                i18n::text("setup-relay").into(),
                shown("hub", Some(&server.version), to),
            ));
        }
        if machine.daemon.is_some() {
            let from = self.info(machine).and_then(|m| m.daemon_version.as_deref());
            let to = to(|kind| matches!(kind, Kind::Daemon(_)));
            held.push(line(DAEMON.into(), shown("daemon", from, to)));
        }
        if let Some(senju) = self.senju(machine) {
            let to = to(|kind| matches!(kind, Kind::Senju(_)));
            held.push(line(SENJU.into(), shown("senju", senju.version.as_deref(), to)));
        }
        let title = if place.is_some() {
            "machines-connection"
        } else {
            "settings-versions"
        };
        div()
            .child(heading(title, None))
            .child(
                card().debug_selector(|| "machine-versions".into()).children(
                    (held.into_iter().enumerate())
                        .map(|(i, line)| line.when(i > 0, |b| b.border_t_1().border_color(border()))),
                ),
            )
    }
}
