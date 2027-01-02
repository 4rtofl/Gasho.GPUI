// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Notifications, sidebar lists, route navigation, and command palette on `Root`.

use super::*;

/// The notifications of the home screen.
impl Root {
    pub(super) fn window_activation_changed(&mut self, active: bool, cx: &mut Context<Self>) {
        self.window_active = active;
        if active {
            anim::read_reduced_motion(cx);
            self.reconnect_now(cx);
        } else {
            focus_ring::keys_gone(cx);
            // What is dragged is let go where it is, as gasho-web's `onBlur`: the button's release may go elsewhere.
            self.release_sorted(cx);
            self.release_tab(cx);
            self.release_home_tile(cx);
            self.release_sidebar_item(cx);
            trial::plugin_keys_let_go(self, cx);
            trial::release_candidate(self, cx);
        }
        trial::sync_monitor(self, cx);
        self.mark_open_session_read(cx);
    }

    /// Marks read the notifications of the open session, and of the subtask in the panel beside it.
    pub(super) fn mark_open_session_read(&mut self, cx: &mut Context<Self>) {
        if self.window_active
            && let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            let mut ids = live.unread_for_open_session();
            ids.extend(live.unread_for_subtask_beside());
            if !ids.is_empty() {
                self.mark_read(ids, cx);
            }
        }
    }

    /// Marks read the notifications for an orchestrator alone ([`Machines::for_orchestrator_alone`]) and those of a
    /// request settled ([`Machines::request_settled`]), whose desktop notifications were shown as they came. Once their
    /// sessions are gone, nothing tells them from the others, and the home would list them.
    pub(super) fn mark_read_what_needs_no_person(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if !matches!(live.link, Link::Online) {
            return;
        }
        let ids: Vec<String> = (live.machines.notifications.iter())
            .filter(|n| !n.read && (live.machines.for_orchestrator_alone(n) || live.machines.request_settled(n)))
            .map(|n| n.id.clone())
            .collect();
        if !ids.is_empty()
            && self.mark_read(ids.clone(), cx)
            && let Screen::Connected(live) = &mut self.screen
        {
            // Not left to gasho-hub's answer: they would be sent again each time the sessions change before it.
            live.machines_take(HubToClient::NotificationRead { ids });
        }
    }

    /// Marks notifications read, on every client: gasho-hub tells them all. Whether it was sent.
    pub(super) fn mark_read(&mut self, ids: Vec<String>, cx: &mut Context<Self>) -> bool {
        cx.notify();
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        match live.send(&ClientToHub::NotificationRead { ids }) {
            Ok(()) => true,
            Err(e) => {
                self.notice = Some(e.to_string().into());
                false
            }
        }
    }

    /// Opens the session a notification is of, which is then read: from under an image or a file open over it too.
    pub(super) fn open_notification(&mut self, id: &str, machine: &str, session_id: &str, cx: &mut Context<Self>) {
        self.mark_read(vec![id.to_owned()], cx);
        self.close_viewer(cx);
        self.open_session(machine, session_id, cx);
    }

    /// What a click on the desktop notification of `notification` does, called on the notification's thread: brings
    /// the app to the front and opens the session it is of (gasho-web's `gasho.open`).
    pub(super) fn on_notification_clicked(
        notification: &GashoNotification,
        cx: &mut Context<Self>,
    ) -> impl FnOnce(Press) + Send + 'static {
        let (clicked, click) = async_channel::bounded(1);
        let (id, machine, session_id) = (
            notification.id.clone(),
            notification.machine.clone(),
            notification.session_id.clone(),
        );
        cx.spawn(async move |this, cx| {
            if let Ok(press) = click.recv().await {
                this.update(cx, |this, cx| {
                    desktop_notices::bring_to_front(desktop_notices::BY_WINDOW, &press, cx);
                    this.open_notification(&id, &machine, &session_id, cx);
                })
                .ok();
            }
        })
        .detach();
        move |press| {
            clicked.try_send(press).ok();
        }
    }
}

/// What the sidebar's rows and the palette's commands are worked out from: [`Lists`] is worked out again once any of
/// it changes.
pub(super) struct ListInputs {
    machines: u64,
    headings: Option<Vec<WorktreeHeading>>,
    plugins: Vec<PluginInfo>,
    online: bool,
    route: Route,
    narrow: bool,
    collapsed: bool,
    grouping: Grouping,
    placing: Vec<(String, Option<String>)>,
    order: Vec<String>,
    repos: HashSet<String>,
    unnested: bool,
    folded: HashSet<String>,
    folded_groups: BTreeMap<Grouping, Vec<String>>,
    group_order: BTreeMap<Grouping, Vec<String>>,
    row_order: BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
    held: Option<HeldList>,
    /// [`session_tabs::unread_notified`]: with the machines, which of the palette's dots are bells.
    unread: Vec<(String, String)>,
    /// [`Machines::failures`]: with the machines, which of them have the mark of an error.
    failures: HashMap<(String, String), gasho_gpui::state::TurnFailure>,
    seen_failures: HashMap<(String, String), f64>,
    /// The order of the sidebar's items the palette lists its pages in, while the trial feature `sidebar-items` is on.
    sidebar_items: Option<gasho_gpui::state::SidebarItems>,
    /// [`reactions::shown`]: the palette has 「Reactions」 in place of 「自動処理」.
    reactions: bool,
    /// The one the headings and the palette's commands are in.
    language: &'static i18n::Language,
    /// [`trial::plugin_list_made`]: the palette goes through the rows of the sidebar's list.
    plugin_list: Option<u64>,
}

impl ListInputs {
    pub(super) fn of(root: &Root, live: &Live, cx: &App) -> Self {
        let place = &root.sidebar;
        let sidebar = root.sidebar_view.read(cx);
        Self {
            machines: live.machines.list.version(),
            headings: headings(live).map(<[_]>::to_vec),
            plugins: live.machines.plugins.clone(),
            online: matches!(live.link, Link::Online),
            route: live.route.clone(),
            narrow: place.narrow,
            collapsed: place.collapsed,
            grouping: sidebar.grouping,
            placing: sidebar
                .placing
                .iter()
                .map(|p| (p.key.clone(), p.heading.clone()))
                .collect(),
            order: sidebar.order.clone(),
            repos: sidebar.repos.clone(),
            unnested: sidebar.unnested,
            folded: sidebar.folded.clone(),
            folded_groups: sidebar.folded_groups.clone(),
            group_order: sidebar.group_order.clone(),
            row_order: sidebar.row_order.clone(),
            held: sidebar.held.clone(),
            unread: session_tabs::unread_notified(&live.machines)
                .map(|(machine, session_id)| (machine.to_owned(), session_id.to_owned()))
                .collect(),
            failures: live.machines.failures().clone(),
            seen_failures: live.machines.seen_failures().clone(),
            sidebar_items: sidebar::items::kept(live).cloned(),
            reactions: reactions::shown(live),
            language: i18n::in_use(),
            plugin_list: trial::plugin_list_made(root, live, cx),
        }
    }

    /// Whether `root` and `live` are still as these were taken from them, compared in place, so that nothing is copied
    /// while they are.
    pub(super) fn hold_for(&self, root: &Root, live: &Live, cx: &App) -> bool {
        let Self {
            machines,
            headings: kept_headings,
            plugins,
            online,
            route,
            narrow,
            collapsed,
            grouping,
            placing,
            order,
            repos,
            unnested,
            folded,
            folded_groups,
            group_order,
            row_order,
            held,
            unread,
            failures,
            seen_failures,
            sidebar_items,
            reactions,
            language,
            plugin_list,
        } = self;
        let place = &root.sidebar;
        let sidebar = root.sidebar_view.read(cx);
        *machines == live.machines.list.version()
            && *reactions == reactions::shown(live)
            && *language == i18n::in_use()
            && *plugin_list == trial::plugin_list_made(root, live, cx)
            && sidebar_items.as_ref() == sidebar::items::kept(live)
            && kept_headings.as_deref() == headings(live)
            && *plugins == live.machines.plugins
            && *online == matches!(live.link, Link::Online)
            && *route == live.route
            && *narrow == place.narrow
            && *collapsed == place.collapsed
            && *grouping == sidebar.grouping
            && placing.len() == sidebar.placing.len()
            && placing
                .iter()
                .zip(&sidebar.placing)
                .all(|((key, heading), p)| *key == p.key && *heading == p.heading)
            && *order == sidebar.order
            && *repos == sidebar.repos
            && *unnested == sidebar.unnested
            && *folded == sidebar.folded
            && *folded_groups == sidebar.folded_groups
            && *group_order == sidebar.group_order
            && *row_order == sidebar.row_order
            && *held == sidebar.held
            && failures == live.machines.failures()
            && seen_failures == live.machines.seen_failures()
            && unread
                .iter()
                .map(|(machine, session_id)| (machine.as_str(), session_id.as_str()))
                .eq(session_tabs::unread_notified(&live.machines))
    }
}

/// The sidebar's rows as it shows them, and the palette's commands once it is opened, kept by [`Root::lists`].
pub(super) struct Lists {
    sidebar: SidebarUiState,
    palette: OnceCell<Palette>,
}

/// What reads the rows need not know that they are kept with the palette.
impl std::ops::Deref for Lists {
    type Target = SidebarUiState;

    fn deref(&self) -> &SidebarUiState {
        &self.sidebar
    }
}

/// The palette's commands, and the rows of them the last search shows.
pub(super) struct Palette {
    pub(super) entries: Rc<Vec<PaletteEntry>>,
    index: PaletteIndex,
    found: RefCell<Option<(String, Rc<Vec<usize>>)>>,
}

impl Lists {
    pub(super) fn of(root: &Root, live: &Live, cx: &App) -> Self {
        Self {
            sidebar: SidebarUiState::new(&root.sidebar_input(live, cx), route_worktree_key(live).flatten()),
            palette: OnceCell::new(),
        }
    }

    pub(super) fn palette(&self, root: &Root, live: &Live, cx: &App) -> &Palette {
        self.palette.get_or_init(|| {
            let entries = root.palette_entries(live, self, cx);
            Palette {
                index: PaletteIndex::new(entries.iter().map(|e| &e.item)),
                entries: Rc::new(entries),
                found: RefCell::new(None),
            }
        })
    }
}

impl Palette {
    /// The rows `query` shows, in the palette's order.
    pub(super) fn found(&self, query: &str) -> Rc<Vec<usize>> {
        let mut found = self.found.borrow_mut();
        match &*found {
            Some((kept, rows)) if kept == query => rows.clone(),
            _ => {
                let rows = Rc::new(self.index.shown(query));
                *found = Some((query.to_owned(), rows.clone()));
                rows
            }
        }
    }
}

/// The sidebar, the shortcuts and the command palette.
impl Root {
    /// The sidebar's rows and the palette's commands, worked out again only once what they come from changes.
    pub(super) fn lists(&self, live: &Live, cx: &App) -> Rc<Lists> {
        if let Some((inputs, lists)) = &*self.lists.borrow()
            && inputs.hold_for(self, live, cx)
        {
            return lists.clone();
        }
        let lists = Rc::new(Lists::of(self, live, cx));
        *self.lists.borrow_mut() = Some((ListInputs::of(self, live, cx), lists.clone()));
        lists
    }

    /// What the sidebar's list is worked out from.
    pub(super) fn sidebar_input<'a>(&self, live: &'a Live, cx: &'a App) -> SidebarInput<'a> {
        let sidebar = self.sidebar_view.read(cx);
        SidebarInput {
            worktrees: live.machines.list.shared_worktrees(),
            headings: headings(live),
            several: live.machines.list.len() > 1,
            grouping: sidebar.grouping,
            picked_repos: &sidebar.repos,
            unnested: sidebar.unnested,
            folded: &sidebar.folded,
            folded_groups: &sidebar.folded_groups,
            dragged: sidebar.dragged(),
            held: sidebar.held.as_ref(),
            placed: sidebar
                .placing
                .iter()
                .map(|p| Placed {
                    key: &p.key,
                    heading: p.heading.as_deref(),
                })
                .collect(),
        }
    }

    /// The keys of the repositories the list is narrowed to ([`worktree::narrowed`]).
    pub(super) fn narrowed(&self, live: &Live, cx: &App) -> HashSet<String> {
        self.sidebar_input(live, cx).narrowed()
    }

    /// The sidebar's rows, from `lists`.
    pub(super) fn shown_list<'a>(&'a self, live: &'a Live, lists: &'a Lists, cx: &'a App) -> sidebar::List<'a> {
        sidebar::List {
            entries: &lists.entries,
            rows: &lists.rows,
            groups: &lists.groups,
            grouping: lists.grouping,
            manual_offered: lists.manual_offered,
            open: lists.open.as_deref(),
            repos: &lists.repos,
            narrowed: &lists.narrowed,
            several: live.machines.list.len() > 1,
            selection: &self.sidebar_view.read(cx).selection,
            removals: &live.remove_in_turn,
            ordered: lists.ordered,
        }
    }

    /// The grouping the sidebar shows ([`SidebarInput::shown_grouping`]).
    pub(super) fn shown_grouping(&self, live: &Live, cx: &App) -> Grouping {
        self.sidebar_input(live, cx).shown_grouping()
    }

    /// What gasho-hub answered to a `worktree.place`: the row goes back where it was when it was refused.
    pub(super) fn place_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(at) = self
            .sidebar_view
            .read(cx)
            .placing
            .iter()
            .position(|p| p.request_id == request_id)
        else {
            return;
        };
        let placing = self.sidebar_view.as_mut(cx).placing.remove(at);
        if !result.ok {
            self.unplace_held(&placing, cx);
            self.sidebar_view.as_mut(cx).refused.push(Refused {
                key: placing.key,
                reason: why_failed(result).into_owned(),
                drop: placing.drop,
            });
        }
        self.tell_refused(cx);
        cx.notify();
    }

    /// Tells under the worktrees' heading, for [`MOVE_ERROR`], that the worktrees `refused` could not be put under
    /// another heading, and why: as gasho-web's `moveRow`, 「<name>」「<name>」を移せませんでした（<reason>、<reason>）。
    pub(super) fn show_move_error(&mut self, refused: &[Refused], cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let worktrees = live.machines.list.worktrees();
        let mut names = String::new();
        let mut reasons: Vec<&str> = Vec::new();
        for r in refused {
            let title = worktrees
                .iter()
                .find(|e| e.key == r.key)
                .map_or(r.key.as_str(), WorktreeEntry::title);
            names = if names.is_empty() {
                i18n::text_with("app-worktree-not-moved-first", [("worktree", title.into())])
            } else {
                i18n::text_with(
                    "app-worktree-not-moved-next",
                    [("worktrees", names.into()), ("worktree", title.into())],
                )
            };
            if !reasons.contains(&r.reason.as_str()) {
                reasons.push(&r.reason);
            }
        }
        self.tell_move_error(
            i18n::text_with(
                "app-worktree-not-moved",
                [("worktrees", names.into()), ("reason", i18n::listed(reasons).into())],
            ),
            cx,
        );
    }

    /// Tells `text` under the list's heading, for [`MOVE_ERROR`].
    pub(super) fn tell_move_error(&mut self, text: String, cx: &mut Context<Self>) {
        let clear = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(MOVE_ERROR).await;
            this.update(cx, |this, cx| {
                this.sidebar_view.as_mut(cx).move_error = None;
            })
            .ok();
        });
        self.sidebar_view.as_mut(cx).move_error = Some((text.into(), clear));
    }

    /// The worktrees of all working servers, as held, and in the order dragged into where there is one.
    pub(super) fn arranged(&self, live: &Live, cx: &App) -> Vec<WorktreeEntry> {
        self.sidebar_input(live, cx).arranged()
    }

    /// Keeps the worktrees with sessions, so that they stay in the list once their sessions are gone, as gasho-web's
    /// `rememberWorktrees`; the list lists those kept.
    pub(super) fn remember_worktrees(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let known = &self.sidebar_view.read(cx).kept;
        if live.machines.list.kept() != known {
            live.machines.list.keep(known.clone());
        }
        let Some(kept) = known.with(live.machines.list.worktrees()) else {
            return;
        };
        live.machines.list.keep(kept.clone());
        self.sidebar_view.as_mut(cx).kept = kept;
        // Not written, they are kept while the app runs, as gasho-web keeps them for the page's view.
        self.write_sidebar(cx).ok();
    }

    /// Forgets the worktrees kept whose working server says they are gone, and asks it about the others when something
    /// came that may have removed one ([`worktree::Checks`]).
    pub(super) fn check_worktrees(&mut self, cx: &mut Context<Self>) {
        let Some(Machines { list, checks, .. }) = self.live_mut().map(|live| &mut live.machines) else {
            return;
        };
        let gone = checks.take_gone(list, list.kept());
        self.forget_worktrees(&gone, cx);
        let Some(Machines { list, checks, .. }) = self.live_mut().map(|live| &mut live.machines) else {
            return;
        };
        for (machine, paths) in checks.questions(list, list.kept()) {
            let sent = self.send_command(|request_id| ClientToHub::WorktreeCheck {
                request_id,
                machine: machine.clone(),
                paths: paths.clone(),
            });
            if let (Ok(request_id), Some(live)) = (sent, self.live_mut()) {
                live.machines.checks.asked(&machine, request_id, paths);
            }
        }
    }

    /// Takes the worktree `key` removed off the list: it shows again while it has sessions.
    pub(super) fn forget_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        self.forget_worktrees(&[key.to_owned()], cx);
    }

    /// [`Self::forget_worktree`] of each of `keys`, the settings written once.
    pub(super) fn forget_worktrees(&mut self, keys: &[String], cx: &mut Context<Self>) {
        let Some(kept) = self.sidebar_view.read(cx).kept.without(keys) else {
            return;
        };
        if let Screen::Connected(live) = &mut self.screen {
            live.machines.list.keep(kept.clone());
        }
        self.sidebar_view.as_mut(cx).kept = kept;
        // Those alone are taken off the settings as they are now, which another window may have written to since.
        let Ok(path) = &self.path else {
            return;
        };
        let Ok(Some(mut saved)) = config::load(path) else {
            return;
        };
        if let Some(others) = saved.sidebar.kept.without(keys) {
            saved.sidebar.kept = others;
            if config::save(path, &saved).is_err() {
                return;
            }
        }
        // What could not be written before is still to be.
        if let Some(written) = &mut self.kept_sidebar
            && let Some(others) = written.kept.without(keys)
        {
            written.kept = others;
        }
    }

    /// Keeps how the sidebar was left, so that the app opens it the same next time, and tells when it cannot.
    pub(super) fn keep_sidebar(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = self.write_sidebar(cx) {
            self.notice = Some(i18n::text_with("app-sidebar-not-kept", [("error", e.into())]).into());
            cx.notify();
        }
    }

    /// Writes how the sidebar was left into `gpui.json`, unless it is written so already.
    pub(super) fn write_sidebar(&mut self, cx: &App) -> Result<(), String> {
        let sorted = |set: &HashSet<String>| {
            let mut keys: Vec<String> = set.iter().cloned().collect();
            keys.sort();
            keys
        };
        let view = self.sidebar_view.read(cx);
        let sidebar = config::Sidebar {
            width: (self.sidebar.width != sidebar::WIDTH).then_some(self.sidebar.width.round() as u16),
            repos: sorted(&view.repos),
            unnested: view.unnested,
            order: view.order.clone(),
            folded: sorted(&view.folded),
            reactions_folded: view.reactions_folded,
            item_tiles: view.item_tiles,
            grouping: view.grouping,
            folded_groups: view.folded_groups.clone(),
            plugin_lists: view.plugin_lists.clone(),
            group_order: view.group_order.clone(),
            row_order: view.row_order.clone(),
            heading_order: BTreeMap::new(),
            kept: view.kept.clone(),
            last_opened: self.last_opened.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            selected: self.selected.clone(),
            selected_tab: self.selected_tab.clone(),
        };
        if self.kept_sidebar.as_ref() == Some(&sidebar) {
            return Ok(());
        }
        let save = |sidebar: &config::Sidebar| -> Result<(), String> {
            let path = self.path.as_ref().map_err(Clone::clone)?;
            let mut saved = config::load(path)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| i18n::text("settings-file-missing").into_owned())?;
            if saved.sidebar == *sidebar {
                return Ok(());
            }
            saved.sidebar = sidebar.clone();
            config::save(path, &saved).map_err(|e| e.to_string())
        };
        save(&sidebar)?;
        self.kept_sidebar = Some(sidebar);
        Ok(())
    }

    /// What the settings are drawn from: `view`, which is not read here, as it is what is being drawn.
    pub(super) fn settings_drawn<'a>(
        &'a self,
        live: &'a Live,
        view: &'a settings::SettingsView,
        cx: &'a App,
    ) -> settings::Page<'a> {
        settings::Page {
            #[cfg(feature = "canary")]
            root: self,
            live,
            size: self.chat_text_size,
            notify: &self.notify,
            ctrl_enter_send: self.ctrl_enter_send,
            #[cfg(feature = "canary")]
            island: &self.island,
            #[cfg(feature = "canary")]
            picked_theme: self.picked_theme,
            #[cfg(feature = "canary")]
            language: &self.language,
            settings: &view.page,
            fields: &view.fields,
            narrow: trial::settings_narrow(&self.sidebar),
            width: self.room(),
            plugins: self.plugins_page(cx),
            #[cfg(feature = "canary")]
            sidebar: &self.sidebar,
            sidebar_view: self.sidebar_view.read(cx),
        }
    }

    pub(super) fn go(&mut self, route: Route, cx: &mut Context<Self>) {
        if trial::go_over(self, &route, cx) {
            return;
        }
        let from = self.place();
        self.show_route(route, cx);
        self.passed(from);
    }

    pub(super) fn show_route(&mut self, route: Route, cx: &mut Context<Self>) {
        if let Route::Session { machine, session_id } = &route {
            let (machine, session_id) = (machine.clone(), session_id.clone());
            self.show_session(&machine, &session_id, route, cx);
            return;
        }
        self.reactions.show_run = None;
        self.keep_draft(cx);
        #[cfg(feature = "canary")]
        self.browser_goes_with_session(cx);
        self.close_panel(cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        // The home's own form goes with the home, as gasho-web's goes once another page shows in its place.
        if route != Route::Home || live.route != Route::Home {
            if live.leave_launcher(cx) {
                self.dialog_opener = None;
            }
        } else {
            live.close_launcher(cx);
        }
        let hid = live.hide_detail();
        live.sync_watch();
        if hid {
            Self::forget_hidden_later(cx);
        }
        if route != Route::Devices {
            self.devices.update(cx, |devices, _| devices.page.leave());
        }
        if route != Route::Plugins {
            self.plugins_leave(cx);
        }
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if route == Route::JustChat {
            self.just_chat.update(cx, |view, _| view.page.enter());
        }
        // The settings open at their list. Opened from another screen, they go back to it, and what was searched for
        // there before is let go.
        let entering_settings = route == Route::Settings && live.route != Route::Settings;
        // The 「自動処理」 screen reads its record again, and forgets what it showed, as it is opened from another.
        let entering_automations = route == Route::Automations && live.route != Route::Automations;
        let reactions_shown = reactions::shown(live);
        let to_automations = route == Route::Automations;
        if route == Route::Settings {
            let from = entering_settings.then(|| live.route.clone());
            self.settings.update(cx, |view, _| view.page.nav.open(from));
        }
        if entering_automations {
            live.reaction_records.retry_failed();
        }
        if live.route != route {
            live.worktree_history = History::default();
            live.tab_launch_error = None;
            live.drop_hidden_launch(&route);
            live.route = route;
            self.popover = None;
            self.dismissed = None;
        }
        let (devices, plugins) = (live.route == Route::Devices, live.route == Route::Plugins);
        let settings = live.route == Route::Settings;
        if devices {
            self.devices_reload(cx);
        }
        if settings {
            self.plugin_fields(cx);
        }
        if plugins {
            self.request_catalog(false, cx);
        }
        if entering_settings {
            self.set_settings_field(settings::SettingsField::Query, "", cx);
        }
        if entering_automations {
            self.automations
                .update(cx, |automations, cx| automations.page.enter(reactions_shown, cx));
            self.sync_automation_runs(cx);
        }
        // The Reactions' screen opens the conversation it shows, which went as the route changed.
        if to_automations {
            self.sync_reactions(cx);
        }
        if self.select_open() {
            self.keep_sidebar(cx);
        }
        self.chat_sync(cx);
        cx.notify();
    }

    /// The pages back at their tops as another shows, as gasho-web's `main`, which they all scroll in: before a page
    /// scrolls to a part of itself as it is drawn (the devices' updates, a plugin's settings).
    pub(super) fn top_of_page(&mut self, cx: &mut Context<Self>) {
        // A page that came to be behind the settings is, once they close.
        if trial::settings_modal_open(self) {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let category = self
            .settings_page(cx)
            .category()
            .filter(|_| live.route == Route::Settings);
        if self
            .drawn_page
            .as_ref()
            .is_some_and(|drawn| drawn.route == live.route && drawn.category == category)
        {
            return;
        }
        self.drawn_page = Some(ShownPage {
            route: live.route.clone(),
            category,
        });
        let devices = self.devices.read(cx).page.scroll.clone();
        for scroll in [&self.home.read(cx).scroll, &devices, &self.settings_page(cx).scroll] {
            scroll.set_offset(gpui::Point::default());
        }
        // Nor is the keyboard of a device used by touch up, until a field of the page is touched.
        if touch::on() {
            let device_name = self.devices.read(cx).name.clone();
            let add = self.accounts.read(cx).add.clone();
            let message = self.message_box(cx);
            let query = self.pages_view.read(cx).query.clone();
            for input in (self.inputs.iter())
                .chain([&message, &query, &device_name])
                .chain(add.iter())
            {
                input.update(cx, |input, _| input.set_touched(false));
            }
            self.overlay.update(cx, |overlay, cx| overlay.untouched(cx));
            {
                let name = self.just_chat.read(cx).name.clone();
                name.update(cx, |input, _| input.set_touched(false));
            }
            self.launch.untouched(cx);
            self.settings_untouched(cx);
        }
    }

    /// Takes the worktree the route opens as the one to open again when the app starts. Returns whether it changed.
    pub(super) fn select_open(&mut self) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        // A session not known yet leaves the one before: its worktree is not known either.
        let Some(key) = route_worktree_key(live) else {
            return false;
        };
        let tab = match &live.route {
            Route::PluginTab { view, .. } => Some(view.clone()),
            _ => None,
        };
        let changed = self.selected != key || self.selected_tab != tab;
        self.selected = key;
        self.selected_tab = tab;
        changed
    }

    /// Opens again the worktree open when the app was left, with the session it had open: the home stays when it is
    /// gone, its working server is not connected, or something else was opened meanwhile.
    pub(super) fn restore_selected(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.route != Route::Home || live.launcher_open(cx).is_some() {
            return;
        }
        let entries = live.machines.list.worktrees();
        let Some(entry) = worktree::to_restore(entries, self.selected.as_deref()) else {
            return;
        };
        let key = entry.key.clone();
        let tab = self.selected_tab.clone().map(|view| Route::PluginTab {
            machine: entry.machine_id.clone(),
            path: entry.path.clone(),
            view,
        });
        // The place the app starts at, as gasho-web's page loaded: none before it.
        self.replacing(cx, |this, cx| match tab {
            Some(tab) => this.go(tab, cx),
            None => this.visit_worktree(&key, true, cx),
        });
    }

    /// Opens a worktree of the sidebar: the session it had open last, or the one used last, or its page without one.
    pub(super) fn open_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        self.visit_worktree(key, false, cx);
    }

    pub(super) fn visit_worktree(&mut self, key: &str, restoring: bool, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(entry) = live.machines.list.worktrees().iter().find(|e| e.key == key).cloned() else {
            return;
        };
        // Opened without Shift: the rows selected together are let go, and a range starts from this one.
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.selection.clear();
        sidebar.range_start = Some(key.to_owned());
        drop(sidebar);
        let route = match entry.session_to_open(self.last_opened.get(key).map(String::as_str)) {
            Some(session_id) => Route::Session {
                machine: entry.machine_id.clone(),
                session_id: session_id.to_owned(),
            },
            None => Route::Worktree {
                machine: entry.machine_id.clone(),
                path: entry.path.clone(),
            },
        };
        if restoring {
            self.restore_route(route, cx);
        } else {
            self.go(route, cx);
        }
    }

    /// Automatic navigation does not acknowledge a failure, even when it brings the session into view.
    pub(super) fn restore_route(&mut self, route: Route, cx: &mut Context<Self>) {
        if let Route::Session { machine, session_id } = &route {
            if !trial::go_over(self, &route, cx) {
                self.display_session(machine, session_id, route.clone(), cx);
            }
        } else {
            self.go(route, cx);
        }
    }

    /// The keys of the worktrees' rows as the sidebar shows them, and the key of the open one among them.
    pub(super) fn shown_worktrees(&self, live: &Live, cx: &App) -> (Vec<String>, Option<String>) {
        let lists = self.lists(live, cx);
        let keys = lists
            .rows
            .iter()
            .chain(lists.groups.iter().flat_map(|group| &group.rows))
            .map(|r| lists.entries[r.index].key.clone())
            .collect();
        (keys, lists.open.clone())
    }

    /// Opens the worktree under (`step` 1) or over (-1) the open one, as the sidebar shows them; the first or the last
    /// from elsewhere. It stops at the ends.
    pub(super) fn move_worktree(&mut self, step: isize, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if let Some(next) = trial::session_from(self, live, step, cx) {
            if let Some((machine, session_id)) = next {
                self.open_session(&machine, &session_id, cx);
            }
            return;
        }
        let next = self.lists(live, cx).worktree_from(step).map(str::to_owned);
        if let Some(key) = next {
            self.open_worktree(&key, cx);
        }
    }

    /// A worktree's row pressed with Shift: the rows from the one opened last from the sidebar (or the open one) to it
    /// are selected, as in Web.
    pub(super) fn select_worktrees_to(&mut self, key: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let (shown, open) = self.shown_worktrees(live, cx);
        let start = [self.sidebar_view.read(cx).range_start.clone(), open]
            .into_iter()
            .flatten()
            .find(|k| shown.contains(k))
            .unwrap_or_else(|| key.to_owned());
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.selection = worktree::range(&shown, &start, key).into_iter().collect();
        sidebar.range_start = Some(start);
    }

    /// The worktrees selected together, in the order the sidebar shows them.
    pub(super) fn selected_worktrees(&self, live: &Live, cx: &App) -> Vec<String> {
        let (shown, _) = self.shown_worktrees(live, cx);
        shown
            .into_iter()
            .filter(|k| self.sidebar_view.read(cx).selection.contains(k))
            .collect()
    }

    pub(super) fn clear_worktree_selection(&mut self, cx: &mut Context<Self>) {
        self.sidebar_view.as_mut(cx).selection.clear();
    }

    /// Folds the sidebar to its icons or unfolds it; while the window is narrow, opens or closes the drawer instead.
    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_view.as_mut(cx).close_menus();
        if self.sidebar.narrow {
            self.sidebar.drawer = !self.sidebar.drawer;
        } else {
            self.sidebar.collapsed = !self.sidebar.collapsed;
            self.sidebar.edge.cancel();
            self.sidebar_view.as_mut(cx).tip.go();
        }
        cx.notify();
    }

    pub(super) fn open_drawer(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.narrow && !self.sidebar.drawer {
            self.sidebar.drawer = true;
            // The command palette opens it from over a file too, which would go on with the keys under it.
            if let Some(detail) = self.detail_mut().filter(|detail| trial::viewing_file(detail)) {
                detail.stop_viewing();
            }
            cx.notify();
        }
    }

    pub(super) fn run_sidebar_command(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.narrow {
            self.open_drawer(cx);
        } else {
            self.toggle_sidebar(cx);
        }
    }

    pub(super) fn close_drawer(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.drawer {
            self.sidebar.drawer = false;
            self.sidebar_view.as_mut(cx).close_menus();
            cx.notify();
        }
    }

    /// A page of the sidebar was picked: it opens, and the drawer it was picked in closes.
    pub(super) fn pick_page(&mut self, route: Route, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.go(route, cx);
    }

    /// An item of the sidebar, or of 「その他のツール」, was picked: its page opens, and the drawer it was picked in
    /// closes.
    pub(super) fn open_sidebar_item(&mut self, open: Command, cx: &mut Context<Self>) {
        match open {
            Command::Go(route) => self.pick_page(route, cx),
            Command::Chat => {
                self.close_drawer(cx);
                self.open_chat(cx);
            }
            _ => {}
        }
    }

    /// A worktree of the sidebar was picked: it opens, and the drawer it was picked in closes.
    pub(super) fn pick_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        self.close_drawer(cx);
        self.open_worktree(key, cx);
    }

    pub(super) fn toggle_filter(&mut self, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.filter_open = !sidebar.filter_open;
        sidebar.filter_highlight = None;
        drop(sidebar);
        // The menu's backdrop is the window's.
        cx.notify();
    }

    pub(super) fn close_filter(&mut self, cx: &mut Context<Self>) {
        if self.sidebar_view.read(cx).filter_open {
            self.sidebar_view.as_mut(cx).filter_open = false;
            cx.notify();
        }
    }

    pub(super) fn pick_grouping(&mut self, grouping: Grouping, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.grouping = grouping;
        sidebar.close_menus();
        drop(sidebar);
        self.keep_sidebar(cx);
        cx.notify();
    }

    pub(super) fn toggle_fold_group(&mut self, id: &str, cx: &mut Context<Self>) {
        if trial::fold_plugin_category(self, id, cx) {
            return;
        }
        let mut sidebar = self.sidebar_view.as_mut(cx);
        let grouping = sidebar.grouping;
        let folded = sidebar.folded_groups.entry(grouping).or_default();
        if let Some(i) = folded.iter().position(|key| key == id) {
            folded.remove(i);
            if folded.is_empty() {
                sidebar.folded_groups.remove(&grouping);
            }
        } else {
            folded.push(id.to_owned());
        }
        drop(sidebar);
        self.keep_sidebar(cx);
    }

    /// Narrows the list to a repository too, or no longer; `None` shows them all.
    pub(super) fn pick_repo(&mut self, repo: Option<&str>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let mut sidebar = self.sidebar_view.as_mut(cx);
        // As gasho-web's: those checked now, of the repositories offered; one picked before that is not among them goes.
        sidebar.repos = match repo {
            None => HashSet::new(),
            Some(repo) => worktree::repo_choices(live.machines.list.worktrees())
                .into_iter()
                .filter(|c| (c.key == repo) != sidebar.repos.contains(&c.key))
                .map(|c| c.key)
                .collect(),
        };
        drop(sidebar);
        self.keep_sidebar(cx);
    }

    /// The repository just cloned into `path` on `machine` is added to those the list is narrowed to, while it is
    /// narrowed: it would not show otherwise (gasho-web's `showCloned`).
    pub(super) fn show_cloned(&mut self, machine: &str, path: &str, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if self.narrowed(live, cx).is_empty() {
            return;
        }
        self.sidebar_view.as_mut(cx).repos.insert(worktree::key(machine, path));
        self.keep_sidebar(cx);
    }

    /// Nests the worktrees under those they were started from, or no longer.
    pub(super) fn toggle_nesting(&mut self, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.unnested = !sidebar.unnested;
        drop(sidebar);
        self.keep_sidebar(cx);
    }

    pub(super) fn toggle_fold_worktree(&mut self, key: &str, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        if !sidebar.folded.remove(key) {
            sidebar.folded.insert(key.to_owned());
        }
        drop(sidebar);
        self.keep_sidebar(cx);
    }

    /// What the top bar of a narrow window shows, as gasho-web's: the heading of the panel that takes the page's place;
    /// the session on the page, if Gasho started it; or the logo.
    pub(super) fn top_bar(&self, live: &Live, cx: &Context<Self>) -> sidebar::TopBar {
        if let Some(bar) = self.panel_alone().then(|| self.panel_bar(cx)).flatten() {
            return bar;
        }
        if let Some(bar) = trial::plugin_panel_bar(self, cx) {
            return bar;
        }
        match live.open_session() {
            Some((machine, session)) if matches!(live.route, Route::Session { .. }) && session.managed => {
                sidebar::TopBar::Session {
                    name: gasho_gpui::state::display_name(session).into(),
                    state: session_tabs::status_badge(
                        "top-bar-ping",
                        &live.machines,
                        machine,
                        session,
                        &self.parts.root_motion,
                    ),
                    toggle: (!trial::header_stays(self)).then(|| {
                        let (open, stops) = (self.header_open(), &self.tabs(cx).stops);
                        let toggle = session_tabs::header_toggle("top-bar-header", open, stops, cx);
                        match trial::hidden_browser_button(self, live, stops, cx) {
                            None => toggle.into_any_element(),
                            Some(button) => (div().flex_none().flex().items_center())
                                .child(button)
                                .child(toggle)
                                .into_any_element(),
                        }
                    }),
                }
            }
            _ => sidebar::TopBar::Logo,
        }
    }

    /// How large the sidebar and the page are laid out: as what is seen of the window, but, behind a video that has the
    /// window be the whole screen, as that was before. In a larger window, what is read near the end of a conversation
    /// would be further up in it, and stay there once the window is back.
    pub(super) fn laid_out_in(&self, window: &Window) -> gpui::Size<Pixels> {
        if trial::video_has_window() {
            gpui::size(px(self.sidebar.window_width), px(self.sidebar.window_height))
        } else {
            touch::room(window)
        }
    }

    /// The top of the conversation's column is the window's top right, where the window's buttons are.
    pub(super) fn controls_room(&self) -> bool {
        window_controls::shown() && !self.sidebar.narrow
    }

    /// What the sidebar leaves the page, as the window was drawn last.
    pub(super) fn room(&self) -> f32 {
        let sidebar_width = if self.sidebar.narrow {
            0.
        } else if self.sidebar.collapsed {
            sidebar::COLLAPSED
        } else {
            self.sidebar.shown_width()
        };
        self.sidebar.window_width - sidebar_width
    }

    /// Opens the launch form with the first machine that can start a session selected.
    pub(super) fn new_session(&mut self, placement: LaunchPlacement, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if placement == LaunchPlacement::Home {
            self.home.read(cx).scroll.set_offset(gpui::point(px(0.), px(0.)));
            if live.launcher_at(placement, cx) {
                cx.notify();
                return;
            }
        }
        let machines = &live.machines.list;
        let machine = machines
            .iter()
            .find(|m| m.connected && m.can_launch)
            .or_else(|| machines.first());
        let machine = machine.map(|m| m.id.clone()).unwrap_or_default();
        self.sidebar_view.as_mut(cx).close_menus();
        self.open_launcher(&machine, "", placement, cx);
    }

    /// Whether a plan's 直してほしいところを伝える has the focus, given back from the field it opened.
    pub(super) fn revise_focused(&self, window: &Window) -> bool {
        self.details()
            .flat_map(|d| &d.forms)
            .filter_map(|f| f.revise.as_ref())
            .any(|button| button.is_focused(window))
    }

    /// The fields of the window and of what opens over it.
    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn own_fields<'a>(&'a self, cx: &'a App) -> impl Iterator<Item = &'a Entity<TextInput>> {
        (self.inputs.iter())
            .chain([&self.composer.read(cx).input, &self.pages_view.read(cx).query])
            .chain(self.overlay.read(cx).fields.iter())
    }

    pub(super) fn additional_fields<'a>(&'a self, cx: &'a App) -> impl Iterator<Item = &'a Entity<TextInput>> {
        let settings_over = trial::settings_modal_open(self);
        // An image or a file open on the screen lies under them.
        let viewing = !settings_over && self.detail_ref().is_some_and(|d| d.viewing());
        let under_none = !self.palette_open(cx) && !self.dialog_open(cx) && !viewing;
        let unobscured = under_none && !settings_over;
        let chat_name = self.chat_name_field(cx);
        self.form_fields(cx)
            .chain(self.device_name_field(cx))
            .chain(chat_name)
            .chain(self.account_add_fields(cx))
            .chain((self.settings_fields(cx).iter()).map(|&field| &self.settings.read(cx).fields[field]))
            .chain(trial::sidebar_field(self.sidebar_view.read(cx)))
            .chain(trial::plugin_view_fields(self).filter(move |_| unobscured))
            .chain(trial::plugin_settings_fields(self, cx).filter(move |_| !self.palette_open(cx)))
            .chain(self.accounts_page(cx).inputs().filter(move |_| unobscured))
            .chain(unobscured.then(|| self.panel_file_input(cx)).flatten())
            .chain(unobscured.then(|| trial::panel_field(self, cx)).flatten())
            .chain(
                (!self.palette_open(cx) && !self.dialog_open(cx) && !settings_over)
                    .then(|| trial::file_field(self, cx))
                    .flatten(),
            )
            .chain(
                (unobscured && self.plugins_open())
                    .then(|| self.plugins_page(cx).inputs())
                    .into_iter()
                    .flatten(),
            )
            .chain(
                (under_none && trial::settings_shown(self))
                    .then(|| self.plugins_page(cx).setting_inputs(self.settings_page(cx)))
                    .into_iter()
                    .flatten(),
            )
            .chain(trial::language_field(self, cx).filter(move |_| under_none))
            .chain(
                (under_none && trial::settings_shown(self))
                    .then(|| trial::orchestration_fields(self.settings_page(cx)))
                    .into_iter()
                    .flatten(),
            )
            .chain(
                (unobscured && self.automations_open())
                    .then(|| self.automations.read(cx).page.inputs())
                    .into_iter()
                    .flatten(),
            )
    }

    /// Esc once nothing before it in [`Self::dismiss`] took it, `in_prompt` when the message box has the keys; whether
    /// it did anything.
    pub(super) fn escape_last(&mut self, in_prompt: bool, cx: &mut Context<Self>) -> bool {
        // As on gasho-web: Esc in the message box stops the work, keeping what is written there. Not the button back,
        // pressed to leave: the message box keeps the focus as it closes the keyboard.
        if in_prompt && !self.esc_is_back && self.open_busy() {
            self.interrupt(cx);
        } else if self.sidebar.drawer {
            self.close_drawer(cx);
        } else {
            return false;
        }
        true
    }

    /// Whether the keys belong to what is open over the screen (the palette, a dialog, a menu, a popover, the sidebar's
    /// filter, the accounts or the drawer), and are not the screen's shortcuts: gasho-web's `useShortcuts` leaves the
    /// keys pressed in a dialog or a menu to it.
    pub(super) fn keys_owned(&self, cx: &App) -> bool {
        self.own_keys(cx) || trial::plugin_dialog_open(self)
    }

    /// [`Self::keys_owned`], by what is not a plugin's: over the dialog of one of its views too.
    pub(super) fn own_keys(&self, cx: &App) -> bool {
        self.modal_open(cx) || self.keys_over_dialogs(cx)
    }

    /// [`Self::own_keys`], by what is open over a dialog too.
    pub(super) fn keys_over_dialogs(&self, cx: &App) -> bool {
        self.popover.is_some() || self.keys_beside_popover(cx)
    }

    /// As [`Self::keys_over_dialogs`], by any of them but a popover.
    pub(super) fn keys_beside_popover(&self, cx: &App) -> bool {
        self.palette_open(cx)
            || self.menu.is_some()
            || self.sidebar_view.read(cx).menu_open()
            || self.reactions.more_open
            || self.sidebar.drawer
            || self.accounts_page(cx).open
    }

    /// Whether the field with the focus has what the IME is converting, which takes the keys first.
    pub(super) fn composing_in_focus(&self, window: &Window, cx: &App) -> bool {
        self.field_in_focus(window, cx) == Some(true)
    }

    /// Whether the box that text is written in with the focus has what the IME is converting: none while no box has
    /// the focus (gasho-web's `typingIn`).
    pub(super) fn field_in_focus(&self, window: &Window, cx: &App) -> Option<bool> {
        let own = self
            .visible_fields(cx)
            .iter()
            .map(|&i| self.field(i, cx))
            .chain(self.additional_fields(cx))
            .find(|field| field.read(cx).focus_handle(cx).is_focused(window))
            .or_else(|| self.dialog_focus.focused_repo_field(window, cx))
            .map(|field| field.read(cx).is_composing());
        own.or_else(|| {
            self.dialog_focus
                .searches(cx)
                .map(|search| search.read(cx))
                .find(|search| search.focus_handle(cx).is_focused(window))
                .map(|search| search.is_composing())
        })
    }

    pub(super) fn toggle_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette_open(cx) {
            self.close_palette(cx);
            return;
        }
        self.menu = None;
        self.popover = None;
        self.sidebar_view.as_mut(cx).close_menus();
        self.palette_opener = window.focused(cx);
        self.overlay.as_mut(cx).open_palette();
        self.set_value(PALETTE, "", cx);
        window.focus(&self.focus(PALETTE, cx), cx);
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, cx: &mut Context<Self>) {
        self.drop_palette(cx);
        cx.notify();
    }

    pub(super) fn open_chat(&mut self, cx: &mut Context<Self>) {
        if matches!(&self.screen, Screen::Connected(live) if live.has_chat())
            && let Some(plugin) = builtin_plugins::REGISTERED
                .iter()
                .find(|plugin| plugin.id() == gasho_gpui::just_chat::JustChat::ID)
            && let Some(route) = plugin.route()
        {
            self.go(route, cx);
        }
    }

    pub(super) fn palette_rows<R>(&self, cx: &App, read: impl FnOnce(&[PaletteEntry], &[usize]) -> R) -> R {
        let Screen::Connected(live) = &self.screen else {
            return read(&[], &[]);
        };
        let lists = self.lists(live, cx);
        let palette = lists.palette(self, live, cx);
        read(
            &palette.entries,
            &palette.found(self.field(PALETTE, cx).read(cx).text()),
        )
    }

    /// Closes the palette and does what its row `row` does.
    pub(super) fn run_palette_row(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        // Rows may have gone since it was picked: the last one is run, as the palette shows it picked.
        let Some(command) = self.palette_rows(cx, |entries, rows| {
            let i = rows.get(row).or_else(|| rows.last())?;
            let entry = &entries[*i];
            entry.unavailable.is_none().then(|| entry.command.clone())
        }) else {
            return;
        };
        self.drop_palette(cx);
        // The focus goes back before the row is run, as on gasho-web: a dialog the row opens gives it back there.
        if let Some(opener) = self.palette_opener.take() {
            self.focus_back(&opener, window, cx);
        }
        // What is gone to may be the screen under the image or the file open already, which would stay over it.
        if matches!(
            command,
            Command::Reactions | Command::Worktree(_) | Command::Session(..)
        ) {
            self.close_viewer(cx);
        }
        match command {
            Command::Sidebar => self.run_sidebar_command(cx),
            Command::Next => self.move_worktree(1, cx),
            Command::Previous => self.move_worktree(-1, cx),
            Command::RemoveSession => self.ask_remove_open(cx),
            Command::Launch => self.new_session(LaunchPlacement::Modal, cx),
            Command::Repos => trial::register_repos(self, window, cx),
            Command::CloneRepo => self.open_clone(window, cx),
            Command::Chat => self.open_chat(cx),
            Command::Go(route) => self.go(route, cx),
            Command::Reactions => self.open_reactions(cx),
            Command::Worktree(key) => self.open_worktree(&key, cx),
            Command::Session(machine, session_id) => self.open_session(&machine, &session_id, cx),
        }
        cx.notify();
    }

    /// The palette's commands, as gasho-web's `paletteItems`: what can be done, each with the keys of its shortcut and,
    /// while it cannot be done, why; the sidebar's pages; every worktree, however the sidebar narrows, groups or folds
    /// them, in the order dragged into; and the sessions, those of the worktree used last first.
    pub(super) fn palette_entries(&self, live: &Live, lists: &Lists, cx: &App) -> Vec<PaletteEntry> {
        let entry =
            |group: &str, label: &str, description: String, icon: &'static str, command: Command| PaletteEntry {
                item: PaletteItem {
                    group: group.into(),
                    label: label.into(),
                    description,
                },
                command,
                icon,
                dot: None,
                keys: Vec::new(),
                unavailable: None,
            };
        let [actions, pages, in_worktrees, in_sessions] = [
            "app-palette-actions",
            "app-palette-pages",
            "app-palette-worktrees",
            "app-palette-sessions",
        ]
        .map(i18n::text);
        // Those whose name is the text `id`.
        let operation = |id: &str, icon: &'static str, command: Command| {
            entry(&actions, &i18n::text(id), String::new(), icon, command)
        };
        let page = |id: &str, icon: &'static str, route: Route| {
            entry(&pages, &i18n::text(id), String::new(), icon, Command::Go(route))
        };
        let sidebar = if self.sidebar.narrow || self.sidebar.collapsed {
            "app-palette-open-sidebar"
        } else {
            "app-palette-fold-sidebar"
        };
        let several = live.machines.list.len() > 1;
        let unread = session_tabs::Unread::of(&live.machines);
        // The rows of the sidebar's list: the worktrees, or the sessions of a plugin's categories.
        let from = |step| trial::session_from(self, live, step, cx);
        let of_sessions = from(1).is_some();
        let goes = |step| from(step).map_or_else(|| lists.worktree_from(step).is_some(), |next| next.is_some());
        let mut items = vec![
            PaletteEntry {
                keys: palette::shortcut_keys(false, "B"),
                ..operation(sidebar, "panel-left", Command::Sidebar)
            },
            PaletteEntry {
                keys: palette::shortcut_keys(true, "↓"),
                unavailable: (!goes(1)).then(|| {
                    i18n::text(if of_sessions {
                        "app-palette-no-next-session"
                    } else {
                        "app-palette-no-next"
                    })
                    .into()
                }),
                ..operation(
                    if of_sessions {
                        "app-palette-next-session"
                    } else {
                        "app-palette-next"
                    },
                    "arrow-down",
                    Command::Next,
                )
            },
            PaletteEntry {
                keys: palette::shortcut_keys(true, "↑"),
                unavailable: (!goes(-1)).then(|| {
                    i18n::text(if of_sessions {
                        "app-palette-no-previous-session"
                    } else {
                        "app-palette-no-previous"
                    })
                    .into()
                }),
                ..operation(
                    if of_sessions {
                        "app-palette-previous-session"
                    } else {
                        "app-palette-previous"
                    },
                    "arrow-up",
                    Command::Previous,
                )
            },
            PaletteEntry {
                keys: palette::shortcut_keys(true, "W"),
                unavailable: live.remove_unavailable(),
                ..operation("app-palette-delete-session", "trash-2", Command::RemoveSession)
            },
            operation("app-palette-new-session", "plus", Command::Launch),
            operation("app-palette-repos", "folder-git-2", Command::Repos),
            operation("app-palette-clone", "book-open", Command::CloneRepo),
        ];
        // The sidebar's pages, in its order, those hidden in 「その他のツール」 too; its 「Reactions」 while they show; and
        // 「アカウント」, which a narrow window's sidebar has in place of the button at its foot.
        items.extend(
            sidebar::items::ordered(live)
                .into_iter()
                .map(|item| entry(&pages, &item.label, String::new(), item.icon, item.open)),
        );
        if reactions::shown(live) {
            items.push(entry(&pages, "Reactions", String::new(), "smile", Command::Reactions));
        }
        items.push(page("app-palette-settings", "settings", Route::Settings));
        if self.sidebar.narrow {
            items.push(page("app-palette-accounts", "circle-user-round", Route::Accounts));
        }

        let all = live.machines.list.shared_worktrees();
        fn key<'a>(entry: &'a &WorktreeEntry) -> &'a str {
            &entry.key
        }
        let held = self
            .sidebar_view
            .read(cx)
            .held
            .as_ref()
            .map_or(&[][..], |h| h.order.as_slice());
        let worktrees = worktree::arrange_by(
            worktree::arrange_by(all.iter().collect(), held, key),
            &self.sidebar_view.read(cx).order,
            key,
        );
        let sessions: HashMap<(&str, &str), (&MachineInfo, &SessionInfo)> = live
            .machines
            .list
            .iter()
            .flat_map(|m| {
                m.sessions
                    .iter()
                    .map(move |s| ((m.id.as_str(), s.session_id.as_str()), (m, s)))
            })
            .collect();
        items.reserve(worktrees.len() + sessions.len());
        for w in worktrees {
            // What the name given to it stands in for (gasho-web's `worktreeOrigin`).
            let origin = w.name.as_ref().map(|_| match &w.branch {
                Some(branch) => i18n::text_with("app-palette-branch", [("branch", branch.as_str().into())]),
                None => i18n::text_with("app-palette-folder", [("folder", w.label.as_str().into())]),
            });
            let description = i18n::in_a_row(
                [
                    w.repo.as_deref(),
                    several.then_some(w.machine_name.as_str()),
                    origin.as_deref(),
                ]
                .into_iter()
                .flatten(),
            );
            items.push(PaletteEntry {
                dot: Some((format!("worktree-{}", w.key).into(), sidebar::worktree_dot(w, &unread))),
                ..entry(
                    &in_worktrees,
                    w.title(),
                    description,
                    "folder-git-2",
                    Command::Worktree(w.key.clone()),
                )
            });
        }
        for w in all.iter() {
            let mut shown: Vec<_> = w
                .sessions
                .iter()
                .filter_map(|s| sessions.get(&(w.machine_id.as_str(), s.session_id.as_str())))
                .collect();
            shown.sort_by(|(_, a), (_, b)| {
                a.started_at
                    .unwrap_or(0.)
                    .total_cmp(&b.started_at.unwrap_or(0.))
                    .then_with(|| a.session_id.cmp(&b.session_id))
            });
            let description = if several {
                i18n::in_a_row([w.title(), &w.machine_name])
            } else {
                w.title().to_owned()
            };
            for &&(machine, s) in &shown {
                items.push(PaletteEntry {
                    dot: Some((
                        format!("session-{}-{}", machine.id, s.session_id).into(),
                        session_tabs::session_status_dot(machine, s, &unread),
                    )),
                    ..entry(
                        &in_sessions,
                        &display_name(s),
                        description.clone(),
                        "terminal",
                        Command::Session(machine.id.clone(), s.session_id.clone()),
                    )
                });
            }
        }
        items
    }
}
