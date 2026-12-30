// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app parts of the plugins whose views this app draws with them (gasho_gpui::app_part), run in this app. They are
//! made as the first view of one opens and live as long as the connection's screen. What they ask of gasho-hub (their
//! daemon parts' methods, their shared values) comes here to be sent, as what the screens ask.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::StreamExt as _;
use futures::channel::{mpsc, oneshot};
use futures::future::{Either, select};
use gasho_gpui::app_part::{self, AppHub, AppPartOptions, AppParts, EVENT_WAIT, PartStatus, RENDER_WAIT};
use gasho_gpui::i18n;
use gasho_gpui::plugin_host::Now;
use gasho_gpui::plugin_views::{Source, ViewOpen};
use gasho_gpui::state::{ClientToHub, HubToClient};
use gpui::{App, Context, Entity, Task};
use serde_json::Value;

use super::super::{Root, Screen};
use super::view::PluginView;
use super::{NO_ANSWER, plugin};

/// The plugins or the working servers changed, which they do all the time: a part that ended is started again for that
/// once in so long. One that ends each time it draws would do nothing else.
const AGAIN: Duration = Duration::from_mins(1);

/// What an app part says to the screen.
pub(super) enum Said {
    Send(Box<ClientToHub>),
    Invalidate {
        plugin: String,
        instance: String,
    },
    Refresh(String),
    /// What a view asks of the screen by itself.
    Ask {
        plugin: String,
        instance: String,
        actions: Vec<Value>,
    },
}

/// The app parts' way to the screen.
struct UiHub(mpsc::UnboundedSender<Said>);

impl AppHub for UiHub {
    fn send(&self, message: ClientToHub) -> Result<(), String> {
        self.0
            .unbounded_send(Said::Send(Box::new(message)))
            .map_err(|_| app_part::not_sent())
    }

    fn invalidate(&self, plugin: &str, instance: &str) {
        let _ = self.0.unbounded_send(Said::Invalidate {
            plugin: plugin.into(),
            instance: instance.into(),
        });
    }

    fn refresh(&self, plugin: &str) {
        let _ = self.0.unbounded_send(Said::Refresh(plugin.into()));
    }

    fn ask(&self, plugin: &str, instance: &str, actions: Vec<Value>) {
        let _ = self.0.unbounded_send(Said::Ask {
            plugin: plugin.into(),
            instance: instance.into(),
            actions,
        });
    }

    fn log(&self, plugin: &str, level: &str, line: &str) {
        eprintln!("plugin {plugin} ({level}): {line}");
    }
}

#[derive(Default)]
pub(super) struct Apps {
    parts: Option<Arc<AppParts>>,
    /// The component of each part that was started, by plugin.
    started: HashMap<String, String>,
    /// When each part was started again last as the plugins or the working servers changed.
    again: HashMap<String, Instant>,
    _said: Option<Task<()>>,
}

impl Apps {
    pub(super) fn answer(&self, message: &HubToClient) -> bool {
        matches!(
            message,
            HubToClient::PluginResponse { .. } | HubToClient::PluginResult { .. }
        ) && self.parts.as_ref().is_some_and(|parts| parts.answer(message))
    }

    pub(super) fn connection_lost(&self) {
        if let Some(parts) = &self.parts {
            parts.connection_lost();
        }
    }

    /// The plugin's daemon part or hub part has its views read again.
    pub(super) fn refreshed(&self, plugin: &str) {
        if let Some(parts) = &self.parts {
            parts.changed(plugin, "refresh");
        }
    }

    pub(super) fn close(&self, plugin: &str, instance: &str) {
        if let Some(parts) = &self.parts {
            parts.close(plugin, instance);
        }
    }
}

/// Where the app parts keep their components and their files: by the app's settings.
fn folders() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let config = gasho_gpui::config::path().ok()?;
    let base = config.parent()?.join("plugins");
    Some((base.join("components"), base.join("data")))
}

/// Whether the part of `plugin` was started, and ended by itself.
fn ended(parts: &AppParts, plugin: &str) -> bool {
    matches!(parts.status(plugin), Some(PartStatus::Failed(_)))
}

/// `answer`, or why there is none once `wait` went by.
async fn within<T>(
    answer: oneshot::Receiver<Result<T, String>>,
    wait: std::time::Duration,
    cx: &gpui::AsyncApp,
) -> Result<T, String> {
    let timer = cx.background_executor().timer(wait);
    match select(answer, Box::pin(timer)).await {
        Either::Left((Ok(said), _)) => said,
        Either::Left((Err(_), _)) => Err(app_part::stopped()),
        Either::Right(_) => Err(i18n::text(NO_ANSWER).into()),
    }
}

impl Root {
    fn app_parts(&mut self, cx: &mut Context<Self>) -> Option<Arc<AppParts>> {
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        if let Some(parts) = &live.plugin_views.apps.parts {
            return Some(parts.clone());
        }
        let (cache_dir, data_dir) = folders()?;
        let (tx, mut rx) = mpsc::unbounded();
        let connected = self.connection.connected()?;
        let server = connected.server.clone();
        let device = connected.device.clone();
        let parts = Arc::new(AppParts::new(AppPartOptions {
            cache_dir,
            data_dir,
            fetch: Arc::new(move |plugin, sha| {
                gasho_gpui::http::block_on(gasho_gpui::hub::fetch_component(
                    &gasho_gpui::hub::download_agent(),
                    &server,
                    &device,
                    plugin,
                    sha,
                    app_part::MAX_COMPONENT,
                ))
                .map_err(|e| e.to_string())
            }),
            hub: Arc::new(UiHub(tx)),
        }));
        parts.set_servers(app_part::servers_of(&live.machines.list, None));
        live.plugin_views.apps.parts = Some(parts.clone());
        live.plugin_views.apps._said = Some(cx.spawn(async move |root, cx| {
            while let Some(said) = rx.next().await {
                if root.update(cx, |root, cx| root.app_part_said(said, cx)).is_err() {
                    break;
                }
            }
        }));
        Some(parts)
    }

    pub(super) fn app_part_said(&mut self, said: Said, cx: &mut Context<Self>) {
        match said {
            Said::Send(message) => {
                let Some(live) = self.live_mut() else { return };
                let Err(e) = live.send(&message) else { return };
                // Its call has no answer to come.
                if let ClientToHub::PluginRequest { request_id, .. } | ClientToHub::PluginShared { request_id, .. } =
                    &*message
                    && let Some(parts) = &live.plugin_views.apps.parts
                {
                    parts.answer(&HubToClient::PluginResponse {
                        request_id: request_id.clone(),
                        result: None,
                        error: Some(e.to_string()),
                    });
                }
            }
            Said::Invalidate { plugin, instance } => {
                self.plugin_view_invalidated(&plugin, &instance, &Source::App, false, cx);
            }
            Said::Refresh(plugin) => self.draw_plugin_views(
                |view| view.key.plugin == plugin && view.parts.current() == Some(&Source::App),
                cx,
            ),
            Said::Ask {
                plugin,
                instance,
                actions,
            } => self.plugin_view_asks(&plugin, &Source::App, &instance, &actions, cx),
        }
    }

    /// The plugins or the working servers changed: the app parts running are told, and stop with their plugins. Those
    /// started again, in another version or as they had ended (not each time: [`AGAIN`]), whose views are to be made
    /// again.
    pub(super) fn app_parts_changed(&mut self, cx: &mut Context<Self>) -> Vec<String> {
        let now = cx.background_executor().now();
        let mut again = Vec::new();
        let Some(live) = self.live_mut() else { return again };
        let Some(parts) = live.plugin_views.apps.parts.clone() else {
            return again;
        };
        parts.set_servers(app_part::servers_of(&live.machines.list, None));
        for id in parts.running() {
            let runs = plugin(live, &id).filter(|info| app_part::why_not_run(info).is_none());
            let Some(info) = runs else {
                parts.stop(&id);
                live.plugin_views.apps.started.remove(&id);
                live.plugin_views.apps.again.remove(&id);
                continue;
            };
            let Some((component, _)) = app_part::app_component(info) else {
                continue;
            };
            let component = component.to_owned();
            let apps = &live.plugin_views.apps;
            let another = apps.started.get(&id) != Some(&component);
            let ended = ended(&parts, &id);
            let lately = (apps.again.get(&id)).is_some_and(|at| now.saturating_duration_since(*at) < AGAIN);
            if ended && !another && lately {
                continue;
            }
            if parts.ensure(info).is_ok() && (another || ended) {
                let apps = &mut live.plugin_views.apps;
                apps.started.insert(id.clone(), component);
                apps.again.insert(id.clone(), now);
                again.push(id);
            }
        }
        again
    }

    /// Whether the app part that draws `view` ended, and is not started again yet.
    pub(super) fn app_part_ended(&self, view: &Entity<PluginView>, cx: &App) -> bool {
        let view = view.read(cx);
        view.parts.current() == Some(&Source::App)
            && (self.plugin_views())
                .and_then(|views| views.apps.parts.as_ref())
                .is_some_and(|parts| ended(parts, &view.key.plugin))
    }

    /// Asks the app part of `plugin` for the render `n` of the view `instance`, opened with `open`, `told` what the app is
    /// now and the drafts it has; why it cannot run, when it cannot.
    pub(super) fn render_app_part(
        &mut self,
        plugin_id: &str,
        instance: &str,
        n: u64,
        open: &ViewOpen,
        told: Option<(Now, Vec<String>)>,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let parts = self
            .app_parts(cx)
            .ok_or_else(|| i18n::text("plugins-part-unavailable"))?;
        let live = self.live_mut().ok_or_else(app_part::stopped)?;
        let info = plugin(live, plugin_id).ok_or_else(app_part::stopped)?;
        let ended = ended(&parts, plugin_id);
        parts.ensure(info)?;
        let component = app_part::app_component(info).map(|(sha256, _)| sha256.to_owned());
        let mut context = open.to_context(&live.machines.list);
        if let Some((now, drafts)) = told {
            app_part::tell(&mut context, now, drafts);
        }
        let answer = parts.render(plugin_id, instance, context);
        if let Some(component) = component {
            (live.plugin_views.apps.started).insert(plugin_id.to_owned(), component);
        }
        if ended {
            // It starts again with none of its views.
            if let Some(view) = live.plugin_views.get(instance).cloned() {
                view.update(cx, |view, _| view.made_anew_by(n));
            }
            for other in self.app_views_ended(plugin_id, |view| view.instance != instance && !view.lost, cx) {
                self.draw_plugin_view(&other, cx);
            }
        }
        let instance = instance.to_owned();
        cx.spawn(async move |root, cx| {
            let tree = (within(answer, RENDER_WAIT, cx).await).map(|drawn| (drawn.tree, drawn.revision));
            root.update(cx, |root, cx| root.plugin_tree_said(&instance, n, tree, cx))
                .ok();
        })
        .detach();
        Ok(())
    }

    /// Hands the event `n` of the view `instance` to the app part of `plugin`.
    pub(super) fn app_part_event(
        &mut self,
        plugin: &str,
        instance: &str,
        n: u64,
        event: Value,
        cx: &mut Context<Self>,
    ) {
        let parts = self.live_mut().and_then(|live| live.plugin_views.apps.parts.clone());
        let Some(parts) = parts else {
            self.plugin_event_said(instance, n, Err(app_part::stopped()), cx);
            return;
        };
        let answer = parts.event(plugin, instance, event);
        let (plugin, instance) = (plugin.to_owned(), instance.to_owned());
        // They stop with the screen, whatever is still to be answered.
        let parts = Arc::downgrade(&parts);
        cx.spawn(async move |root, cx| {
            let said = within(answer, EVENT_WAIT, cx).await;
            let ended = said.is_err() && parts.upgrade().is_some_and(|parts| ended(&parts, &plugin));
            root.update(cx, |root, cx| {
                root.app_part_event_said(&plugin, &instance, n, said, ended, cx)
            })
            .ok();
        })
        .detach();
    }

    /// The event `n` of the view `instance` was answered by the app part of `plugin`, or by why that `ended`: all its
    /// views are drawn again then, which starts it.
    pub(super) fn app_part_event_said(
        &mut self,
        plugin: &str,
        instance: &str,
        n: u64,
        said: Result<Vec<Value>, String>,
        ended: bool,
        cx: &mut Context<Self>,
    ) {
        let again = if ended {
            self.app_views_ended(plugin, |_| true, cx)
        } else {
            Vec::new()
        };
        self.plugin_event_said(instance, n, said, cx);
        for instance in again {
            self.draw_plugin_view(&instance, cx);
        }
    }

    /// The app part of `plugin` ended: its views `which` says, by instance, have nothing to come from it.
    fn app_views_ended(
        &mut self,
        plugin: &str,
        which: impl Fn(&PluginView) -> bool,
        cx: &mut Context<Self>,
    ) -> Vec<String> {
        let Some(live) = self.live_mut() else { return Vec::new() };
        let views: Vec<_> = (live.plugin_views.all())
            .filter(|view| {
                let view = view.read(cx);
                view.key.plugin == plugin && view.asked && view.parts.current() == Some(&Source::App) && which(view)
            })
            .cloned()
            .collect();
        (views.into_iter())
            .map(|view| {
                view.update(cx, |view, _| {
                    view.part_ended();
                    view.instance.clone()
                })
            })
            .collect()
    }
}

#[cfg(all(test, target_os = "linux"))]
impl Root {
    /// The app parts run from now on, with their files in `dir` and their components got by `fetch`.
    pub(super) fn app_parts_for_test(&mut self, dir: &std::path::Path, fetch: app_part::Fetch) -> Arc<AppParts> {
        let parts = Arc::new(AppParts::new(AppPartOptions {
            cache_dir: dir.join("components"),
            data_dir: dir.join("data"),
            fetch,
            hub: Arc::new(UiHub(mpsc::unbounded().0)),
        }));
        let live = self.live_mut().expect("the tests' window is connected");
        live.plugin_views.apps.parts = Some(parts.clone());
        parts
    }
}
