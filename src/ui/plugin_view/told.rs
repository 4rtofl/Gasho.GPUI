// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the plugins are told of this app since plugin API 2.2 (4rtofl/Gasho.GPUI#861), as gasho-web's
//! `plugins/app-info.ts`: the clock, whether the person can see the app, and what they keep on this device. Their views
//! open are drawn again as it changes.

use std::collections::BTreeMap;
use std::time::Duration;

use gasho_gpui::plugin_host::{self, Kept, Now};
use gasho_gpui::plugin_views::ViewFor;
use gasho_gpui::{config, local_time, usage};
use gpui::{Context, Task};

use super::super::{Live, Root};
use super::PluginView;

/// How long the app is out of sight before the plugins are told.
const UNSEEN: Duration = Duration::from_secs(10);

/// What a view may tell of the session it is for, as text: its view is drawn again when that changes. Nothing for a view of
/// none.
pub(super) fn session_key(live: &Live, view_for: &ViewFor) -> String {
    let ViewFor::Session { machine, session_id } = view_for else {
        return String::new();
    };
    let Some((_, s)) = live.machines.session(machine, session_id) else {
        return String::new();
    };
    let of_work = (&s.status, &s.waiting_for, &s.awaiting, s.pending_inputs, &s.hibernation);
    let of_place = (&s.git_branch, &s.github, &s.repos, &s.worktree, &s.pr_links);
    let background: Vec<_> = s.background.iter().map(|task| &task.id).collect();
    let of_agent = (&s.model, &s.effort, background, &s.previous_session_ids);
    format!("{:?}", (&s.name, &s.title, of_work, of_place, of_agent))
}

#[derive(Default)]
pub(super) struct Told {
    /// The app is out of sight, and the plugins are told so.
    unseen: bool,
    /// Until they are.
    leaving: Option<Task<()>>,
    /// What each plugin keeps, once read from the saved file.
    kept: Option<BTreeMap<String, Kept>>,
}

impl Root {
    /// What `plugin` is told of the app now; none, of a gasho-hub that relays no plugin API 2.2.
    pub(super) fn plugin_told(&mut self, plugin: &str) -> Option<Now> {
        let server = self.live_mut()?.machines.server.as_ref();
        if !plugin_host::relays(server?.wasm_api.as_deref(), 2) {
            return None;
        }
        let kept = self.plugins_kept()?.get(plugin).cloned().unwrap_or_default();
        let now = (usage::now_ms() / 1000.) as i64;
        Some(Now {
            utc_offset: local_time::offset_seconds(now) / 60,
            visible: !self.live_mut()?.plugin_views.told.unseen,
            kept,
        })
    }

    fn plugins_kept(&mut self) -> Option<&mut BTreeMap<String, Kept>> {
        let saved = self.path.clone();
        let told = &mut self.live_mut()?.plugin_views.told;
        Some(told.kept.get_or_insert_with(|| {
            let saved = saved.ok().and_then(|path| config::load(&path).ok().flatten());
            saved.map(|saved| saved.plugin_kept).unwrap_or_default()
        }))
    }

    /// `plugin` keeps `value` under `name` on this device, or forgets it: whether that changed anything.
    pub(super) fn plugin_keeps(&mut self, plugin: &str, name: &str, value: Option<&str>) -> bool {
        let Some(all) = self.plugins_kept() else { return false };
        if !plugin_host::keep(all, plugin, name, value) {
            return false;
        }
        let kept = all.get(plugin).cloned();
        // Where it cannot be written, it is kept for this run only, as gasho-web's is where storage is blocked.
        let _ = self.save_config(|saved| {
            match kept {
                Some(kept) => saved.plugin_kept.insert(plugin.to_owned(), kept),
                None => saved.plugin_kept.remove(plugin),
            };
        });
        true
    }

    /// What `plugin` is told changed: its views open are drawn again, but for `drawn`, which is anyway.
    pub(super) fn tell_plugin_views(&mut self, plugin: &str, drawn: Option<&str>, cx: &mut Context<Self>) {
        self.draw_plugin_views(
            |view| view.key.plugin == plugin && view.told_later() && drawn != Some(view.instance.as_str()),
            cx,
        );
    }

    /// [`Root`] is being drawn: the views are drawn again as the window becomes narrow, or wide.
    pub(super) fn tell_plugins_width(&mut self, cx: &mut Context<Self>) {
        let narrow = self.sidebar.narrow;
        self.draw_plugin_views(
            |view| view.goes_on() && view.open.narrow != narrow && view.parts.current().is_some(),
            cx,
        );
    }

    /// The window came into sight, or went out of it (behind another tab of the browser, minimized).
    pub(in crate::ui) fn plugin_views_seen(&mut self, seen: bool, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let told = &mut live.plugin_views.told;
        told.leaving = None;
        if seen {
            if std::mem::take(&mut told.unseen) {
                self.tell_plugins_seen(cx);
            }
        } else if !told.unseen {
            told.leaving = Some(cx.spawn(async move |root, cx| {
                cx.background_executor().timer(UNSEEN).await;
                root.update(cx, |root, cx| {
                    if let Some(live) = root.live_mut() {
                        live.plugin_views.told.unseen = true;
                    }
                    root.tell_plugins_seen(cx);
                })
                .ok();
            }));
        }
    }

    /// Whether the plugins are told that the app is out of sight: what they add to Gasho's own lists, which is of what is
    /// on the screen alone, is not asked for until it is seen again.
    pub(super) fn plugins_unseen(&mut self) -> bool {
        self.live_mut().is_some_and(|live| live.plugin_views.told.unseen)
    }

    fn tell_plugins_seen(&mut self, cx: &mut Context<Self>) {
        let server = self.live_mut().and_then(|live| live.machines.server.as_ref());
        let told = server.is_some_and(|server| plugin_host::relays(server.wasm_api.as_deref(), 2));
        self.draw_plugin_views(|view| view.is_added() || (told && view.told_later()), cx);
        self.ask_session_list(cx);
    }
}
