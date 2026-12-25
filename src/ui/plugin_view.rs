// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views of plugins of plugin API 2 on the session's screen, in Gasho Canary (the trial feature wasm-plugins)
//! (4rtofl/Gasho.Epic#1177): for now in the place "answerSelection", the bubble over a reply's text picked. Text picked
//! in the conversation offers what the plugins add there (gasho-plugin.json `wasm.contributes`), each by its label; the
//! one pressed opens its view in a bubble by the text, drawn from the tree of the first of its parts that can draw it
//! (gasho_gpui::plugin_views): the app part, which this app runs (gasho_gpui::app_part), or the daemon part or the hub
//! part, through gasho-hub (`plugin.view.*`). A part that cannot draw (it does not start, it ends) gives the view to
//! the next one; the last one's error is the view's.
//!
//! The app parts live as long as the connection to gasho-hub ([`Views`], in the screen's state), and stop as the
//! feature is turned Off. What they ask of gasho-hub (their daemon parts' methods, their shared values) comes here to be
//! sent, as what the screens ask.

use crate::ui::touch::ScrollsDown as _;
use std::collections::HashMap;
use std::sync::Arc;

use futures::StreamExt as _;
use futures::channel::{mpsc, oneshot};
use gasho_gpui::app_part::{self, AppHub, AppPartOptions, AppParts, EVENT_WAIT, RENDER_WAIT};
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_tree::{FieldKind, NodeId, Part, Tree, ViewState};
use gasho_gpui::plugin_views::{self, Contributed, Source, ViewOpen, ViewParts};
use gasho_gpui::state::{ClientToHub, HubToClient};
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, MouseButton, Pixels, Point, SharedString, Subscription, Task, Window,
    anchored, deferred, div, point, prelude::*, px,
};
use serde_json::Value;

use super::anim::HoverColorsExt;
use super::dialogs::{Dialog, PluginButtonAsk};
use super::icons::icon;
use super::input::{InputEvent, TextInput};
use super::plugin_tree_view::{Act, Drawing};
use super::theme::*;
use super::{Live, Root};

/// The width of the bubble.
const WIDTH: f32 = 340.;
/// How far below the end of the text picked the bubble starts.
const BELOW: f32 = 10.;
/// What a view shows while its tree is on its way.
const LOADING: &str = "読み込み中…";
/// Why a part did not answer in time.
const NO_TREE: &str = "時間がかかりすぎたので止めました。";

/// What an app part says to the screen.
enum Said {
    Send(Box<ClientToHub>),
    Invalidate(String, String),
    Log(String, String, String),
}

/// The app parts' way to the screen.
struct UiHub(mpsc::UnboundedSender<Said>);

impl AppHub for UiHub {
    fn send(&self, message: ClientToHub) -> Result<(), String> {
        self.0
            .unbounded_send(Said::Send(Box::new(message)))
            .map_err(|_| app_part::NOT_SENT.to_owned())
    }
    fn invalidate(&self, plugin: &str, instance: &str) {
        let _ = self.0.unbounded_send(Said::Invalidate(plugin.into(), instance.into()));
    }
    fn refresh(&self, _plugin: &str) {}
    fn log(&self, plugin: &str, level: &str, line: &str) {
        let _ = self
            .0
            .unbounded_send(Said::Log(plugin.into(), level.into(), line.into()));
    }
}

/// The list of what the plugins add to the text picked, by it.
struct Menu {
    at: Point<Pixels>,
    items: Vec<Contributed>,
    open: ViewOpen,
}

/// A view open in the bubble.
struct Open {
    plugin: String,
    label: String,
    open: ViewOpen,
    parts: ViewParts,
    /// The view's id on this app (`instance`), new for each view opened.
    instance: String,
    /// Which render of it is the newest: an answer to an older one is dropped.
    generation: u64,
    at: Point<Pixels>,
    tree: Option<Tree>,
    error: Option<String>,
    loading: bool,
    state: ViewState,
    inputs: HashMap<String, Entity<TextInput>>,
    /// The text each of [`Self::inputs`] was made with.
    given: HashMap<String, String>,
    _subscriptions: Vec<Subscription>,
    /// What the handlers said to show (`toast`), the newest last.
    notes: Vec<String>,
}

/// What was asked of gasho-hub for a view: a render (its generation) or an event.
enum Asked {
    Render(String, u64),
    Event(String),
}

/// The plugins' views of the screen, and the app parts that draw them.
#[derive(Default)]
pub(super) struct Views {
    parts: Option<Arc<AppParts>>,
    _said: Option<Task<()>>,
    menu: Option<Menu>,
    open: Option<Open>,
    next: u64,
    asked: HashMap<String, Asked>,
}

impl Views {
    /// Whether it shows anything.
    pub(super) fn shown(&self) -> bool {
        self.menu.is_some() || self.open.is_some()
    }

    /// Takes the answer `message` is to a call of an app part (`plugin.response`, `plugin.result`): whether it was one.
    pub(super) fn answer(&self, message: &HubToClient) -> bool {
        matches!(
            message,
            HubToClient::PluginResponse { .. } | HubToClient::PluginResult { .. }
        ) && self.parts.as_ref().is_some_and(|p| p.answer(message))
    }

    /// Whether something is written in a field of the view open: other than what the field was made with, and than what
    /// the plugin has of it by now. A search is not looked at.
    pub(super) fn written(&self, cx: &App) -> bool {
        let Some(open) = &self.open else { return false };
        let Some(tree) = &open.tree else { return false };
        tree.nodes.iter().enumerate().any(|(id, node)| {
            let Part::Field { kind, value, .. } = &node.part else {
                return false;
            };
            let key = tree.state_key(id);
            let Some(input) = open.inputs.get(&key).filter(|_| *kind != FieldKind::Search) else {
                return false;
            };
            let text = input.read(cx).text();
            !text.trim().is_empty() && text != value && open.given.get(&key).is_none_or(|given| text != given)
        })
    }

    /// The connection to gasho-hub ended: the app parts' calls waiting have no answer to come.
    pub(super) fn connection_lost(&self) {
        if let Some(parts) = &self.parts {
            parts.connection_lost();
        }
    }
}

/// Where the app parts keep their components and their files: by the app's settings.
fn folders() -> Option<(std::path::PathBuf, std::path::PathBuf)> {
    let config = gasho_gpui::config::path().ok()?;
    let base = config.parent()?.join("plugins");
    Some((base.join("components"), base.join("data")))
}

fn plugin<'a>(live: &'a Live, id: &str) -> Option<&'a PluginInfo> {
    live.machines.plugins.iter().find(|p| p.id == id)
}

impl Root {
    fn redraw_views(&self, cx: &mut Context<Self>) {
        self.parts.conversation.update(cx, |_, cx| cx.notify());
    }

    /// The app parts, made as the first view of one opens.
    fn app_parts(&mut self, cx: &mut Context<Self>) -> Option<Arc<AppParts>> {
        let live = self.live_mut()?;
        if let Some(p) = &live.plugin_views.parts {
            return Some(p.clone());
        }
        let (cache_dir, data_dir) = folders()?;
        let (tx, mut rx) = mpsc::unbounded();
        let server = live.connected.server.clone();
        let device = live.connected.device.clone();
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
        live.plugin_views.parts = Some(parts.clone());
        live.plugin_views._said = Some(cx.spawn(async move |root, cx| {
            while let Some(said) = rx.next().await {
                if root.update(cx, |root, cx| root.app_part_said(said, cx)).is_err() {
                    break;
                }
            }
        }));
        Some(parts)
    }

    fn app_part_said(&mut self, said: Said, cx: &mut Context<Self>) {
        match said {
            Said::Send(message) => {
                if let Some(live) = self.live_mut()
                    && let Err(e) = live.send(&message)
                    && let Some(parts) = &live.plugin_views.parts
                {
                    // Its call has no answer to come.
                    let id = match &*message {
                        ClientToHub::PluginRequest { request_id, .. }
                        | ClientToHub::PluginShared { request_id, .. } => Some(request_id.clone()),
                        _ => None,
                    };
                    if let Some(id) = id {
                        parts.answer(&HubToClient::PluginResponse {
                            request_id: id,
                            result: None,
                            error: Some(e.to_string()),
                        });
                    }
                }
            }
            Said::Invalidate(plugin, instance) => {
                let shown = self
                    .live_mut()
                    .and_then(|l| l.plugin_views.open.as_ref())
                    .is_some_and(|o| {
                        o.plugin == plugin && o.instance == instance && o.parts.current() == Some(&Source::App)
                    });
                if shown {
                    self.render_view(cx);
                }
            }
            Said::Log(plugin, level, line) => eprintln!("plugin {plugin} ({level}): {line}"),
        }
    }

    /// The plugins or the working servers changed: the app parts follow.
    pub(super) fn plugin_views_changed(&mut self, _: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(parts) = live.plugin_views.parts.clone() else {
            return;
        };
        parts.set_servers(app_part::servers_of(&live.machines.list, None));
        for id in parts.running() {
            match plugin(live, &id) {
                Some(info) if app_part::why_not_run(info).is_none() => {
                    let _ = parts.ensure(info);
                }
                _ => parts.stop(&id),
            }
        }
    }

    /// What gasho-hub said that is the plugins' views' (or their app parts' answers): whether it was.
    pub(super) fn plugin_view_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        let Some(live) = self.live_mut() else { return false };
        match message {
            HubToClient::PluginViewTree {
                request_id,
                tree,
                error,
                ..
            } => {
                let Some(Asked::Render(instance, generation)) = live.plugin_views.asked.remove(request_id) else {
                    return false;
                };
                let r = match (tree, error) {
                    (_, Some(e)) => Err(e.clone()),
                    (Some(t), None) => Ok(t.clone()),
                    (None, None) => Err(gasho_gpui::plugin_tree::BAD_TREE.into()),
                };
                self.view_tree(&instance, generation, r, cx);
                true
            }
            HubToClient::PluginViewResult {
                request_id,
                screen,
                error,
            } => {
                let Some(Asked::Event(instance)) = live.plugin_views.asked.remove(request_id) else {
                    return false;
                };
                let r = match error {
                    Some(e) => Err(e.clone()),
                    None => Ok(screen.clone()),
                };
                self.view_handled(&instance, r, cx);
                true
            }
            HubToClient::PluginViewInvalidate {
                plugin,
                machine,
                instance,
            } => {
                let shown = live.plugin_views.open.as_ref().is_some_and(|o| {
                    &o.plugin == plugin
                        && &o.instance == instance
                        && o.parts.current().and_then(Source::machine) == machine.as_deref()
                });
                if shown {
                    self.render_view(cx);
                }
                true
            }
            HubToClient::PluginViewRefresh { plugin, .. } => {
                if let Some(parts) = &live.plugin_views.parts {
                    parts.changed(plugin, "refresh");
                }
                let shown = live
                    .plugin_views
                    .open
                    .as_ref()
                    .is_some_and(|o| &o.plugin == plugin && o.parts.current() != Some(&Source::App));
                if shown {
                    self.render_view(cx);
                }
                true
            }
            _ => false,
        }
    }

    /// The pick of the conversation's text was let go of at `at`: what the plugins add to it is offered there.
    pub(super) fn text_picked(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let had = live.plugin_views.menu.take().is_some();
        let picked = live
            .detail
            .as_ref()
            .and_then(|d| d.text_picks.text())
            .filter(|t| !t.trim().is_empty());
        let items = plugin_views::contributed(&live.machines.plugins, "answerSelection", true);
        if let (Some(text), Some(detail), false) = (picked, live.detail.as_ref(), items.is_empty()) {
            let pick = plugin_views::answer_pick(&detail.transcript.entries, &text);
            let session = Some((detail.transcript.machine.clone(), detail.transcript.session_id.clone()));
            live.plugin_views.menu = Some(Menu {
                at: point(at.x, at.y + px(BELOW)),
                items,
                open: ViewOpen {
                    slot: plugin_views::slot("answerSelection").unwrap_or_default().into(),
                    id: String::new(),
                    session,
                    pick: Some(pick),
                    narrow: false,
                },
            });
            self.redraw_views(cx);
        } else if had {
            self.redraw_views(cx);
        }
    }

    /// A press in the conversation out of the bubble: it goes.
    pub(super) fn close_plugin_views(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let shown = live.plugin_views.shown();
        live.plugin_views.menu = None;
        if let Some(open) = live.plugin_views.open.take() {
            close(live, &open);
        }
        if shown {
            self.redraw_views(cx);
        }
    }

    /// Opens the view of the menu's item `i`.
    fn open_plugin_view(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(menu) = live.plugin_views.menu.take() else {
            return;
        };
        let Some(item) = menu.items.get(i).cloned() else { return };
        if let Some(open) = live.plugin_views.open.take() {
            close(live, &open);
        }
        let Some(info) = live.machines.plugins.iter().find(|p| p.id == item.plugin) else {
            return;
        };
        let machine = menu.open.session.as_ref().map(|(m, _)| m.as_str());
        let parts = ViewParts::new(plugin_views::sources(
            info,
            &item.contribution,
            item.place_part,
            true,
            &live.machines.list,
            machine,
        ));
        let label = item
            .contribution
            .label
            .clone()
            .unwrap_or_else(|| info.name().to_owned());
        live.plugin_views.next += 1;
        let instance = format!("gpui-{}-{}", std::process::id(), live.plugin_views.next);
        let mut open = menu.open.clone();
        open.id = item.contribution.id.clone();
        live.plugin_views.open = Some(Open {
            plugin: item.plugin.clone(),
            label,
            open,
            error: parts.current().is_none().then(|| plugin_views::NO_PART.to_owned()),
            parts,
            instance,
            generation: 0,
            at: menu.at,
            tree: None,
            loading: true,
            state: ViewState::default(),
            inputs: HashMap::new(),
            given: HashMap::new(),
            _subscriptions: Vec::new(),
            notes: Vec::new(),
        });
        self.render_view(cx);
    }

    /// Asks the part drawing the open view for its tree.
    fn render_view(&mut self, cx: &mut Context<Self>) {
        let parts = if self
            .live_mut()
            .and_then(|l| l.plugin_views.open.as_ref())
            .is_some_and(|o| o.parts.current() == Some(&Source::App))
        {
            self.app_parts(cx)
        } else {
            None
        };
        let Some(live) = self.live_mut() else { return };
        let machines = live.machines.list.to_vec();
        let infos = live.machines.plugins.clone();
        let Some(open) = live.plugin_views.open.as_mut() else {
            return;
        };
        open.generation += 1;
        open.loading = open.tree.is_none();
        let (instance, generation) = (open.instance.clone(), open.generation);
        let Some(source) = open.parts.current().cloned() else {
            open.loading = false;
            open.error.get_or_insert_with(|| plugin_views::NO_PART.to_owned());
            self.redraw_views(cx);
            return;
        };
        match source {
            Source::App => {
                let Some(parts) = parts else {
                    self.part_failed(
                        &instance,
                        generation,
                        "この機械では app の部分を動かせません。".into(),
                        cx,
                    );
                    return;
                };
                let Some(info) = infos.iter().find(|p| p.id == open.plugin) else {
                    return;
                };
                if let Err(why) = parts.ensure(info) {
                    self.part_failed(&instance, generation, why, cx);
                    return;
                }
                let context = open.open.to_context(&machines, &app_part::app_settings(info));
                let answer = parts.render(&open.plugin, &instance, context);
                self.wait_tree(instance, generation, answer, cx);
            }
            Source::Daemon(_) | Source::Hub => {
                let request_id = format!("{instance}-render-{generation}");
                let message = ClientToHub::PluginViewRender {
                    request_id: request_id.clone(),
                    plugin: open.plugin.clone(),
                    machine: source.machine().map(str::to_owned),
                    instance: instance.clone(),
                    view: open.open.to_json(),
                };
                match live.send(&message) {
                    Ok(()) => {
                        live.plugin_views
                            .asked
                            .insert(request_id, Asked::Render(instance, generation));
                    }
                    Err(e) => {
                        self.view_tree(&instance, generation, Err(e.to_string()), cx);
                        return;
                    }
                }
            }
        }
        self.redraw_views(cx);
    }

    fn wait_tree(
        &mut self,
        instance: String,
        generation: u64,
        answer: oneshot::Receiver<Result<Value, String>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |root, cx| {
            let timer = cx.background_executor().timer(RENDER_WAIT);
            let r = futures::future::select(answer, Box::pin(timer)).await;
            let r = match r {
                futures::future::Either::Left((Ok(r), _)) => r,
                futures::future::Either::Left((Err(_), _)) => Err(app_part::STOPPED.into()),
                futures::future::Either::Right(_) => Err(NO_TREE.into()),
            };
            root.update(cx, |root, cx| root.view_tree(&instance, generation, r, cx))
                .ok();
        })
        .detach();
    }

    /// The part drawing the view cannot: the next one draws it, or the view says why.
    fn part_failed(&mut self, instance: &str, generation: u64, why: String, cx: &mut Context<Self>) {
        let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) else {
            return;
        };
        if open.instance != instance || open.generation != generation {
            return;
        }
        if open.parts.current() == Some(&Source::App) && open.parts.sources.len() > open.parts.at + 1 {
            eprintln!(
                "plugin {} の app の部分を使えないので、次の部分で描きます: {why}",
                open.plugin
            );
            open.parts.next_source();
            self.render_view(cx);
            return;
        }
        open.loading = false;
        open.error = Some(why);
        self.redraw_views(cx);
    }

    fn view_tree(&mut self, instance: &str, generation: u64, r: Result<Value, String>, cx: &mut Context<Self>) {
        let tree = r.and_then(|t| Tree::from_json(&t));
        let tree = match tree {
            Ok(t) => t,
            Err(why) => {
                // A tree the app part made wrong is its error, not a reason to leave it.
                let from_app = self
                    .live_mut()
                    .and_then(|l| l.plugin_views.open.as_ref())
                    .is_some_and(|o| o.tree.is_none());
                if from_app {
                    self.part_failed(instance, generation, why, cx);
                } else if let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut())
                    && open.instance == instance
                {
                    open.loading = false;
                    open.error = Some(why);
                    self.redraw_views(cx);
                }
                return;
            }
        };
        let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) else {
            return;
        };
        if open.instance != instance || open.generation != generation {
            return;
        }
        open.loading = false;
        open.error = None;
        open.tree = Some(tree);
        self.make_inputs(cx);
        self.redraw_views(cx);
    }

    /// The fields of the tree, each an input of its own, kept by node across renders.
    fn make_inputs(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) else {
            return;
        };
        let Some(tree) = open.tree.clone() else { return };
        let mut made = Vec::new();
        for (id, node) in tree.nodes.iter().enumerate() {
            let Part::Field { kind, placeholder, .. } = &node.part else {
                continue;
            };
            let key = tree.state_key(id);
            if open.inputs.contains_key(&key) {
                continue;
            }
            made.push((
                key,
                id,
                *kind,
                placeholder.clone().unwrap_or_default(),
                open.state.text(&tree, id),
            ));
        }
        for (key, id, kind, placeholder, text) in made {
            let input = cx.new(|cx| TextInput::new(kind == FieldKind::Multiline, &text, placeholder, cx).bare());
            let sub = cx.subscribe(&input, move |root, input, event: &InputEvent, cx| {
                let text = input.read(cx).text().to_owned();
                root.field_said(id, &text, event, cx);
            });
            if let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) {
                open.given.insert(key.clone(), input.read(cx).text().to_owned());
                open.inputs.insert(key, input);
                open._subscriptions.push(sub);
            }
        }
    }

    fn field_said(&mut self, id: NodeId, text: &str, event: &InputEvent, cx: &mut Context<Self>) {
        let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) else {
            return;
        };
        let Some(tree) = open.tree.clone() else { return };
        open.state.type_text(&tree, id, text);
        let event = match event {
            InputEvent::Blur => open.state.change_event(&tree, id),
            InputEvent::Submit => {
                let form = tree
                    .nodes
                    .iter()
                    .enumerate()
                    .find(|(f, n)| matches!(n.part, Part::Form { .. }) && tree.under(*f).contains(&id))
                    .map(|(f, _)| f);
                match form {
                    Some(f) => open.state.form_event(&tree, f),
                    None => open.state.change_event(&tree, id),
                }
            }
            _ => None,
        };
        if let Some(e) = event {
            self.send_view_event(e, cx);
        }
    }

    fn view_act(&mut self, act: Act, cx: &mut Context<Self>) {
        if let Act::Ask {
            text,
            label,
            danger,
            event,
        } = act
        {
            self.ask_before_button(text, label, danger, event, cx);
            return;
        }
        let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) else {
            return;
        };
        let Some(tree) = open.tree.clone() else { return };
        let event = match act {
            Act::Event(e) => Some(e),
            // Asked above.
            Act::Ask { .. } => None,
            Act::PickTab(id, tab) => open.state.pick_tab(&tree, id, &tab),
            Act::Toggle(id) => {
                open.state.toggle(&tree, id);
                None
            }
            Act::Check(id) => open.state.toggle_check(&tree, id),
            Act::Pick(id, value) => open.state.pick(&tree, id, &value),
            Act::Submit(id) => open.state.form_event(&tree, id),
            Act::Open(url) => {
                if url.starts_with("https://") {
                    cx.open_url(&url);
                }
                None
            }
        };
        match event {
            Some(e) => self.send_view_event(e, cx),
            None => self.redraw_views(cx),
        }
    }

    /// A button with `confirm` pressed: the person is asked first ([`super::dialogs::PluginButtonAsk`]).
    fn ask_before_button(&mut self, text: String, label: String, danger: bool, event: Value, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(open) = live.plugin_views.open.as_ref() else {
            return;
        };
        let instance = open.instance.clone();
        self.open_dialog(
            Dialog::PluginButton(PluginButtonAsk {
                instance,
                text,
                label,
                danger,
                event,
            }),
            cx,
        );
    }

    /// The person said yes to a button's `confirm`: its event goes to the view, if it is still the one open.
    pub(in crate::ui) fn plugin_button_yes(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::PluginButton(d)) = self.live_mut().and_then(|l| l.dialog.as_ref()) else {
            return;
        };
        let (instance, event) = (d.instance.clone(), d.event.clone());
        self.close_modal(cx);
        let open = self
            .live_mut()
            .and_then(|l| l.plugin_views.open.as_ref())
            .is_some_and(|o| o.instance == instance);
        if open {
            self.send_view_event(event, cx);
        }
    }

    fn send_view_event(&mut self, event: Value, cx: &mut Context<Self>) {
        let parts = self.live_mut().and_then(|l| l.plugin_views.parts.clone());
        let Some(live) = self.live_mut() else { return };
        let Some(open) = live.plugin_views.open.as_mut() else {
            return;
        };
        let instance = open.instance.clone();
        match open.parts.current().cloned() {
            Some(Source::App) => {
                let Some(parts) = parts else { return };
                let answer = parts.event(&open.plugin, &instance, event);
                cx.spawn(async move |root, cx| {
                    let timer = cx.background_executor().timer(EVENT_WAIT);
                    let r = match futures::future::select(answer, Box::pin(timer)).await {
                        futures::future::Either::Left((Ok(r), _)) => r.map(|s| s.into_iter().collect()),
                        futures::future::Either::Left((Err(_), _)) => Err(app_part::STOPPED.into()),
                        futures::future::Either::Right(_) => Err(NO_TREE.into()),
                    };
                    root.update(cx, |root, cx| root.view_handled(&instance, r, cx)).ok();
                })
                .detach();
            }
            Some(source) => {
                open.generation += 1;
                let request_id = format!("{instance}-event-{}", open.generation);
                let message = ClientToHub::PluginViewEvent {
                    request_id: request_id.clone(),
                    plugin: open.plugin.clone(),
                    machine: source.machine().map(str::to_owned),
                    instance: instance.clone(),
                    event,
                };
                match live.send(&message) {
                    Ok(()) => {
                        live.plugin_views.asked.insert(request_id, Asked::Event(instance));
                    }
                    Err(e) => self.view_handled(&instance, Err(e.to_string()), cx),
                }
            }
            None => {}
        }
    }

    /// What the handler asked of the screen (protocol's `PluginScreenAction`), done, then the view drawn again.
    fn view_handled(&mut self, instance: &str, r: Result<Vec<Value>, String>, cx: &mut Context<Self>) {
        let Some(open) = self.live_mut().and_then(|l| l.plugin_views.open.as_mut()) else {
            return;
        };
        if open.instance != instance {
            return;
        }
        match r {
            Ok(actions) => {
                for a in actions {
                    let s = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                    match a.get("type").and_then(Value::as_str) {
                        Some("toast") => open.notes.push(s("message")),
                        Some("copy-text") => cx.write_to_clipboard(gpui::ClipboardItem::new_string(s("text"))),
                        Some("open-url") if s("url").starts_with("https://") => cx.open_url(&s("url")),
                        _ => {}
                    }
                }
                open.notes.truncate(3);
                self.render_view(cx);
            }
            Err(why) => {
                open.notes.push(why);
                self.redraw_views(cx);
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
impl Root {
    /// Draws `tree` in the view open, or in one opened for it, as a part's answer.
    pub(super) fn show_view_for_test(&mut self, tree: Value, cx: &mut Context<Self>) {
        const INSTANCE: &str = "test";
        let live = self.live_mut().expect("connected");
        live.plugin_views.open.get_or_insert_with(|| Open {
            plugin: "p".into(),
            label: "P".into(),
            open: ViewOpen::default(),
            parts: ViewParts::new(Vec::new()),
            instance: INSTANCE.into(),
            generation: 0,
            at: Point::default(),
            tree: None,
            error: None,
            loading: true,
            state: ViewState::default(),
            inputs: HashMap::new(),
            given: HashMap::new(),
            _subscriptions: Vec::new(),
            notes: Vec::new(),
        });
        self.view_tree(INSTANCE, 0, Ok(tree), cx);
    }

    /// The input of the field `key` of the view open.
    pub(super) fn view_input_for_test(&self, key: &str) -> Entity<TextInput> {
        let super::Screen::Connected(live) = &self.screen else {
            panic!("connected");
        };
        let open = live.plugin_views.open.as_ref().expect("a view is open");
        open.inputs[&format!("k:{key}")].clone()
    }
}

/// The view is no longer shown: its part forgets it.
fn close(live: &Live, open: &Open) {
    match open.parts.current() {
        Some(Source::App) => {
            if let Some(parts) = &live.plugin_views.parts {
                parts.close(&open.plugin, &open.instance);
            }
        }
        Some(source) => {
            live.send(&ClientToHub::PluginViewClose {
                plugin: open.plugin.clone(),
                machine: source.machine().map(str::to_owned),
                instance: open.instance.clone(),
            })
            .ok();
        }
        None => {}
    }
}

/// The card the menu and the bubble are drawn in.
fn card(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .occlude()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE_RAISED())
        .text_color(FOREGROUND())
        .shadow(TwShadow::Lg.layers())
        // What is pressed in it is its own: the conversation under it neither picks its text nor offers the menu again.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// The menu of the text picked, or the view open in the bubble, over the conversation.
pub(super) fn bubble(live: &Live, window: &Window, cx: &mut Context<Root>) -> Option<AnyElement> {
    let views = &live.plugin_views;
    if let Some(menu) = &views.menu {
        let items = menu.items.iter().enumerate().map(|(i, item)| {
            let label = item.contribution.label.clone().unwrap_or_else(|| item.plugin.clone());
            div()
                .id(SharedString::from(format!("plugin-view-item-{i}")))
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .py(px(6.))
                .rounded(px(RADIUS_MD))
                .tw_text_sm()
                .cursor_pointer()
                .hover_now(|s| s.bg(SECONDARY()))
                .children(
                    item.contribution
                        .icon
                        .as_deref()
                        .and_then(super::plugin_tree_view::named)
                        .map(|n| icon(n, 14., MUTED_FG())),
                )
                .child(label)
                .on_click(cx.listener(move |root, _, _, cx| root.open_plugin_view(i, cx)))
        });
        let menu = card("plugin-view-menu")
            .p(px(4.))
            .flex()
            .flex_col()
            .min_w(px(160.))
            .children(items);
        return Some(
            deferred(
                anchored()
                    .position(views.menu.as_ref()?.at)
                    .snap_to_window_with_margin(px(8.))
                    .child(super::touch::fit(menu, 8.)),
            )
            .with_priority(1)
            .into_any_element(),
        );
    }
    let open = views.open.as_ref()?;
    let root = cx.entity().downgrade();
    let body: AnyElement = match (&open.tree, &open.error) {
        (_, Some(why)) => div()
            .tw_text_sm()
            .text_color(rgb(RED_400))
            .child(why.clone())
            .into_any_element(),
        (Some(tree), None) => {
            let drawing = Drawing {
                tree,
                state: &open.state,
                inputs: &open.inputs,
                key: format!("plugin-view-{}", open.instance).into(),
                act: std::rc::Rc::new(move |act, _: &mut Window, cx: &mut gpui::App| {
                    root.update(cx, |root, cx| root.view_act(act, cx)).ok();
                }),
                now: gasho_gpui::usage::now_ms(),
                offset: gasho_gpui::local_time::offset_seconds((gasho_gpui::usage::now_ms() / 1000.) as i64),
            };
            drawing.root().unwrap_or_else(|| div().into_any_element())
        }
        (None, None) => div()
            .tw_text_sm()
            .text_color(MUTED_FG())
            .child(LOADING)
            .into_any_element(),
    };
    let max_h = (super::touch::room(window).height - px(32.)).max(px(120.));
    let bubble = card("plugin-view")
        .w(px(WIDTH))
        .max_h(max_h)
        .scroll_down()
        .p(px(12.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(MUTED_FG())
                        .child(open.label.clone()),
                )
                .child(
                    div()
                        .id("plugin-view-close")
                        .cursor_pointer()
                        .rounded(px(RADIUS_SM))
                        .p(px(2.))
                        .hover_now(|s| s.bg(SECONDARY()))
                        .child(icon("x", 14., MUTED_FG()))
                        .on_click(cx.listener(|root, _, _, cx| root.close_plugin_views(cx))),
                ),
        )
        .child(body)
        .children(
            open.notes
                .iter()
                .map(|n| div().tw_text_xs().text_color(MUTED_FG()).child(n.clone())),
        );
    Some(
        deferred(
            anchored()
                .position(open.at)
                .snap_to_window_with_margin(px(8.))
                .child(super::touch::fit(bubble, 8.)),
        )
        .with_priority(1)
        .into_any_element(),
    )
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};
    use serde_json::json;

    use super::super::detail::layer_tests::Written;
    use super::super::parts::window_for_test;
    use super::super::sidebar::heading::tests::connect;
    use super::super::tests::root_for_test;
    use super::*;

    /// The view `instance` open in the bubble, drawn by the plugin p's hub part.
    fn open(instance: &str) -> Open {
        Open {
            plugin: "p".into(),
            label: "p".into(),
            open: ViewOpen {
                slot: "answerSelection".into(),
                id: "v".into(),
                session: None,
                pick: None,
                narrow: false,
            },
            parts: ViewParts::new(vec![Source::Hub]),
            instance: instance.into(),
            generation: 0,
            at: Point::default(),
            tree: None,
            error: None,
            loading: false,
            state: ViewState::default(),
            inputs: HashMap::new(),
            given: HashMap::new(),
            _subscriptions: Vec::new(),
            notes: Vec::new(),
        }
    }

    // 4rtofl/Gasho.GPUI#809 (4): a button with `confirm` asks first, as gasho-web's `ButtonPart`: the button's label
    // over the text of its `confirm`, its lines kept, and 「やめる」 beside a button that says the label again (「確かめる」
    // and 「続ける」 for a button with none). Its event goes to the view's part once when the person says yes, and not
    // when they cancel, nor once the view they were asked of has closed.
    #[test]
    fn a_button_s_event_is_sent_once_the_person_says_yes_to_its_confirm() {
        let written = std::sync::Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = window_for_test(&mut app, |cx| root_for_test("", "", cx));
        let event = json!({"action": "remove", "key": "b1", "value": {"tag": "none"}});
        let sent = root.update(cx, |root, cx| {
            root.live_mut().unwrap().plugin_views.open = Some(open("i1"));
            connect(root, "plugin.view.event", cx)
        });
        let redraw = |cx: &mut VisualTestContext| {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        };
        let ask = |label: &str, cx: &mut VisualTestContext| {
            let label = label.to_owned();
            let event = event.clone();
            // Before: gpui draws the window as the update ends, and reuses the lines of the frame before after that.
            written.clear();
            root.update(cx, |root, cx| {
                root.ask_before_button("本当に消しますか？\n元には戻せません。".into(), label, true, event, cx);
                assert!(
                    matches!(root.live_mut().unwrap().dialog, Some(Dialog::PluginButton(_))),
                    "it asks first"
                );
            });
            redraw(cx);
        };

        ask("消す", cx);
        for drawn in ["消す", "本当に消しますか？", "元には戻せません。", "やめる"] {
            assert!(written.drew(drawn), "{drawn}");
        }
        assert!(
            !written.drew("確かめる") && !written.drew("続ける"),
            "the label is the button's"
        );
        assert_eq!(sent(), None, "nothing is sent before the answer");
        root.update(cx, |root, cx| root.close_modal(cx));
        assert_eq!(sent(), None, "cancelled");

        ask("", cx);
        for drawn in ["確かめる", "続ける", "やめる"] {
            assert!(written.drew(drawn), "{drawn}, of a button with no label");
        }
        root.update(cx, |root, cx| root.plugin_button_yes(cx));
        assert!(
            root.update(cx, |root, _| root.live_mut().unwrap().dialog.is_none()),
            "the dialog closes"
        );
        let wire = sent().expect("sent as the person says yes");
        assert_eq!((&wire["instance"], &wire["event"]), (&json!("i1"), &event));
        assert_eq!(sent(), None, "once");

        ask("消す", cx);
        root.update(cx, |root, cx| {
            root.live_mut().unwrap().plugin_views.open = Some(open("i2"));
            root.plugin_button_yes(cx);
        });
        assert_eq!(sent(), None, "not to another view");
    }
}
