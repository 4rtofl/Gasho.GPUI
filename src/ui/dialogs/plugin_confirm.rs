// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialogs of the plugins screen, as gasho-web's (`views/plugins.tsx`, `views/plugins-common.tsx`,
//! `components/update-all.tsx`, `views/plugins-grid.tsx`): 「すべて更新」's (`ConfirmUpdateAll`), which lists what it
//! updates and closes as the run starts; and, on the grid of cards, what a plugin asks Gasho to do before it is added
//! (`InstallDialog`), which closes as the card starts adding it.

use std::borrow::Cow;

use gasho_gpui::i18n;
use gasho_gpui::plugin::{self, CatalogPlugin, UPDATE_ALL_NOTES, UpdateTarget};
use gpui::{Context, FontWeight, div, prelude::*, px};

use super::super::Live;
use super::super::theme::*;
use super::{Control, DialogFocus, Root, pressable_button, primary, secondary};

/// What the dialog asks.
pub enum PluginAsk {
    UpdateAll(Vec<UpdateTarget>),
    /// The grid's: a plugin that asks Gasho to do something, before its card adds it.
    InstallFromGrid(Box<CatalogPlugin>),
}

pub struct PluginConfirm {
    pub ask: PluginAsk,
}

impl PluginConfirm {
    pub fn new(ask: PluginAsk) -> Self {
        Self { ask }
    }
}

fn title(text: String) -> impl IntoElement {
    div().tw_text_base().font_weight(FontWeight::SEMIBOLD).child(text)
}

fn lines() -> gpui::Div {
    div()
        .mt_2()
        .flex()
        .flex_col()
        .gap(px(6.))
        .tw_text_sm()
        .text_color(MUTED_FG())
}

/// The version and the description, on one line.
fn version_line(plugin: &CatalogPlugin, v: &str) -> impl IntoElement {
    let version = format!("{v}{}", plugin.version);
    div().child(match plugin.description.as_deref() {
        Some(d) => i18n::text_with(
            "plugins-version-description",
            [("version", version.into()), ("description", d.into())],
        ),
        None => version,
    })
}

/// A box with a line for each thing (`rounded-xl border border-border bg-background`).
fn listed(items: impl IntoIterator<Item = gpui::AnyElement>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
        .children(items)
}

/// The commands a plugin may run, one after another (`rounded bg-surface-raised px-1.5 py-0.5 font-mono text-xs`).
fn commands(names: &[String]) -> gpui::Div {
    div()
        .mt_1()
        .flex()
        .flex_wrap()
        .gap(px(6.))
        .text_color(FOREGROUND())
        .children(names.iter().cloned().map(|name| {
            div()
                .px(px(6.))
                .py_0p5()
                .rounded(px(4.))
                .bg(HIGHLIGHT())
                .font_family(MONO)
                .tw_text_xs()
                .child(name.clone())
                .debug_selector(move || format!("plugin-confirm-command-{name}"))
        }))
}

/// That a gasho-daemon is too old for what is added or updated.
fn warning(note: String) -> gpui::Div {
    div().text_color(rgb(AMBER_400)).child(note)
}

pub(super) fn render(
    live: &Live,
    d: &PluginConfirm,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let machines = &live.machines;
    let (heading, body, cancel, confirm): (String, gpui::Div, Cow<'static, str>, Cow<'static, str>) = match &d.ask {
        PluginAsk::UpdateAll(targets) => (
            i18n::text_with("plugins-update-all-ask", [("count", i18n::plain(targets.len()))]),
            lines()
                .gap_3()
                .child(listed(targets.iter().enumerate().map(|(i, t)| {
                    div()
                        .px_3()
                        .py_2()
                        .when(i > 0, |b| b.border_t_1().border_color(border()))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_baseline()
                                .gap_x_2()
                                .text_color(FOREGROUND())
                                .child(div().font_weight(FontWeight::MEDIUM).child(t.name.clone()))
                                .child(div().tw_text_xs().text_color(MUTED_FG()).tabular_nums().child(
                                    if t.from.is_empty() {
                                        t.to.clone()
                                    } else {
                                        i18n::from_to(Some(&t.from), &t.to)
                                    },
                                )),
                        )
                        .children(
                            plugin::permissions_text(&t.permissions, &t.commands)
                                .map(|p| div().mt_0p5().tw_text_xs().child(p)),
                        )
                        .into_any_element()
                })))
                .children(
                    plugin::old_daemons_note_of_all(
                        targets,
                        &machines.plugins,
                        machines.catalog.as_ref(),
                        &machines.list,
                    )
                    .map(warning),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .children(UPDATE_ALL_NOTES.iter().map(|&n| div().child(i18n::text(n)))),
                ),
            i18n::text("common-cancel"),
            i18n::text("plugins-confirm-update"),
        ),
        PluginAsk::InstallFromGrid(p) => (
            i18n::text_with("plugins-install-ask", [("name", p.name.as_str().into())]),
            lines()
                .gap_3()
                .child(version_line(p, "v"))
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .bg(BACKGROUND())
                        .child(div().tw_text_xs().child(i18n::text("plugins-asks")))
                        .child(
                            div()
                                .mt_1()
                                .text_color(FOREGROUND())
                                .children(p.asks().into_iter().map(|x| {
                                    div()
                                        .child(plugin::permission_name(&x).into_owned())
                                        .debug_selector(move || format!("plugin-confirm-permission-{x}"))
                                })),
                        )
                        .when(!p.runs().is_empty(), |b| {
                            b.child(div().mt_2().tw_text_xs().child(i18n::text("plugins-runs")))
                                .child(commands(p.runs()))
                        }),
                )
                .children(plugin::old_daemons_note(p, &machines.list).map(warning))
                .child(i18n::text("plugins-install-note"))
                .when(p.daemon, |b| b.child(i18n::text("plugins-install-servers"))),
            i18n::text("common-stop-doing"),
            i18n::text("plugins-install"),
        ),
    };
    div().flex().flex_col().child(title(heading)).child(body).child(
        div()
            .mt_5()
            .flex()
            .justify_end()
            .gap_2()
            .child(pressable_button(
                secondary("plugin-confirm-cancel", cancel, true),
                focus.get(&Control::Cancel),
                true,
                cx,
                |this, _, cx| this.close_modal(cx),
            ))
            .child(pressable_button(
                primary("plugin-confirm-run", confirm, true),
                focus.get(&Control::Confirm),
                true,
                cx,
                |this, _, cx| this.confirm_plugin_dialog(cx),
            )),
    )
}
