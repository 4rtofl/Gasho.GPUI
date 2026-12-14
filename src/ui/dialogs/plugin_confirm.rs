//! The dialogs of the plugins screen, as gasho-web's (`views/plugins.tsx`, `views/plugins-common.tsx`,
//! `components/update-all.tsx`, `views/plugins-grid.tsx`): adding a plugin of the catalog (`AddDialog`) and removing an
//! installed one (`RemoveDialog`), which stay open while gasho-hub answers, saying 「追加しています…」「外しています…」 and
//! in them why it did not go; 「すべて更新」's (`ConfirmUpdateAll`), which lists what it updates and closes as the run
//! starts; and, on the grid of cards, what a plugin asks Gasho to do before it is added (`InstallDialog`), which closes
//! as the card starts adding it.

use gasho_gpui::plugin::{self, CatalogPlugin, UPDATE_ALL_NOTES, UpdateTarget};
use gpui::{Context, FontWeight, SharedString, div, prelude::*, px, rgb};

use super::super::theme::*;
use super::{Control, Dialog, DialogFocus, LOST, Root, danger, error_text, pressable_button, primary, secondary};

/// What the dialog asks.
pub enum PluginAsk {
    Install(Box<CatalogPlugin>),
    Remove {
        id: String,
        name: String,
        dev: bool,
    },
    UpdateAll(Vec<UpdateTarget>),
    /// The grid's: a plugin that asks Gasho to do something, before its card adds it.
    InstallFromGrid(Box<CatalogPlugin>),
}

pub struct PluginConfirm {
    pub ask: PluginAsk,
    /// The `requestId` of the `plugin.install` or `plugin.remove` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl PluginConfirm {
    pub fn new(ask: PluginAsk) -> Self {
        Self {
            ask,
            busy: None,
            error: None,
        }
    }

    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(LOST.into());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes. A failure that says nothing is said as what
    /// was asked.
    pub(in crate::ui) fn answered(&mut self, request_id: &str, ok: bool, why: Option<&str>) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if !ok {
            let failed = match self.ask {
                PluginAsk::Remove { .. } => "外せませんでした。",
                _ => "追加できませんでした。",
            };
            self.error = Some(why.unwrap_or(failed).to_owned().into());
        }
        Some(ok)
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
        .text_color(rgb(MUTED_FG))
}

/// The version and the description, on one line.
fn version_line(plugin: &CatalogPlugin, v: &str) -> impl IntoElement {
    div().child(format!(
        "{v}{}{}",
        plugin.version,
        plugin
            .description
            .as_deref()
            .map_or_else(String::new, |d| format!("　{d}"))
    ))
}

/// A box with a line for each thing (`rounded-xl border border-border bg-background`).
fn listed(items: impl IntoIterator<Item = gpui::AnyElement>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(rgb(BACKGROUND))
        .children(items)
}

pub(super) fn render(d: &PluginConfirm, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let (heading, body, cancel, confirm, danger_button): (String, gpui::Div, &str, &str, bool) = match &d.ask {
        PluginAsk::Install(p) => (
            format!("{} を追加", p.name),
            lines()
                .child(version_line(p, ""))
                .children(plugin::permissions_text(&p.permissions).map(|t| div().child(t)))
                .child("追加すると、すぐに有効になります。プラグインは、Gasho の画面と同じ権限で動きます。")
                .when(p.daemon, |b| {
                    b.child("working server で動く部分は、すべての working server で動かします（あとから登録したものでも）。")
                }),
            "やめる",
            if busy { "追加しています…" } else { "追加して有効にする" },
            false,
        ),
        PluginAsk::Remove { name, dev, .. } => (
            format!("{name} を外しますか？"),
            if *dev {
                lines().child(
                    "Gasho サーバーに置いたリンクだけを消します。作っているプラグインのフォルダーは、そのまま残ります。",
                )
            } else {
                lines()
                    .child("プラグインのファイルと、Gasho サーバーに保存したこのプラグインの設定を消します。開いている画面と gasho-daemon からも、すぐに外れます。")
                    .child("ブラウザーに覚えた設定は、それぞれのブラウザーに残ります。")
            },
            "キャンセル",
            if busy { "外しています…" } else { "外す" },
            true,
        ),
        PluginAsk::UpdateAll(targets) => (
            format!("{} 個のプラグインを更新しますか？", targets.len()),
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
                                .text_color(rgb(FOREGROUND))
                                .child(div().font_weight(FontWeight::MEDIUM).child(t.name.clone()))
                                .child(
                                    div()
                                        .tw_text_xs()
                                        .text_color(rgb(MUTED_FG))
                                        .tabular_nums()
                                        .child(if t.from.is_empty() {
                                            t.to.clone()
                                        } else {
                                            format!("{} → {}", t.from, t.to)
                                        }),
                                ),
                        )
                        .children(
                            plugin::permissions_text(&t.permissions).map(|p| div().mt_0p5().tw_text_xs().child(p)),
                        )
                        .into_any_element()
                })))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .children(UPDATE_ALL_NOTES.iter().map(|&n| div().child(n))),
                ),
            "キャンセル",
            "更新する",
            false,
        ),
        PluginAsk::InstallFromGrid(p) => (
            format!("{} を入れますか？", p.name),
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
                        .bg(rgb(BACKGROUND))
                        .child(div().tw_text_xs().child("Gasho に頼む操作"))
                        .child(
                            div()
                                .mt_1()
                                .text_color(rgb(FOREGROUND))
                                .children(p.permissions.iter().map(|x| div().child(plugin::permission_name(x).to_owned()))),
                        ),
                )
                .child("入れると、すぐに有効になります。プラグインは、Gasho の画面と同じ権限で動きます。")
                .when(p.daemon, |b| {
                    b.child("working server で動く部分は、すべての working server で動かします（あとから登録したものでも）。")
                }),
            "やめる",
            "入れる",
            false,
        ),
    };
    let run = if danger_button {
        danger("plugin-confirm-run", confirm, !busy)
    } else {
        primary("plugin-confirm-run", confirm, !busy)
    };
    div()
        .flex()
        .flex_col()
        .child(title(heading))
        .child(body)
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("plugin-confirm-cancel", cancel, !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    run,
                    focus.get(&Control::Confirm),
                    !busy,
                    cx,
                    |this, _, cx| this.confirm_plugin_dialog(cx),
                )),
        )
}

impl Root {
    /// The answer gasho-hub gave to what the dialog sent (or that none came): whether the dialog was waiting for it.
    pub(in crate::ui) fn plugin_dialog_answered(&mut self, request_id: &str, ok: bool, why: Option<&str>) -> bool {
        let Some(live) = self.live_mut() else {
            return false;
        };
        let Some(Dialog::Plugin(d)) = &mut live.dialog else {
            return false;
        };
        match d.answered(request_id, ok, why) {
            None => false,
            Some(closes) => {
                if closes {
                    live.dialog = None;
                }
                true
            }
        }
    }
}
