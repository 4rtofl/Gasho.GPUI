// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's items above 「設定」, in the order set on gasho-hub and with those of plugins hidden in 「その他のツール」
//! (the trial feature [`SIDEBAR_ITEMS`](gasho_gpui::trial::SIDEBAR_ITEMS), 4rtofl/Gasho.Epic#768), as gasho-web shows them. Off, they are in their first
//! order and none is hidden.

use gasho_gpui::i18n;
use gasho_gpui::sidebar_items;
use gasho_gpui::state::SidebarItems;
use gpui::SharedString;

use super::super::{Command, Live, Route};

/// gasho-web's id of Just Chat's 「Chat」.
pub(in crate::ui) const CHAT: &str = "plugin:just-chat:chat";

/// An item of the sidebar above 「設定」.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::ui) struct Item {
    /// gasho-web's id, which the order is kept by.
    pub id: &'static str,
    /// The page it is ([`super::route_page`]), which names its row (`nav-<page>`).
    pub page: &'static str,
    pub label: SharedString,
    pub icon: &'static str,
    /// What picking it does.
    pub open: Command,
    pub badge: Option<String>,
    /// The name of the plugin it is of: it can be hidden.
    pub plugin: Option<String>,
}

/// The items, as the sidebar shows them: those in it, and those in 「その他のツール」, each in the order set.
#[derive(Debug, Default)]
pub(in crate::ui) struct Items {
    pub shown: Vec<Item>,
    pub hidden: Vec<Item>,
}

impl Items {
    /// The sum of the hidden items' badges, which 「その他のツール」 shows; only those that are counts.
    pub fn hidden_badge(&self) -> usize {
        self.hidden
            .iter()
            .filter_map(|item| item.badge.as_deref()?.parse::<usize>().ok())
            .sum()
    }

    /// Whether the page `page` open is a hidden item's: 「その他のツール」 shows as picked.
    pub fn hides(&self, page: Option<&str>) -> bool {
        page.is_some_and(|page| self.hidden.iter().any(|item| item.page == page))
    }
}

/// All the items in the order set, the hidden ones too, as the palette and the settings list them.
pub(in crate::ui) fn ordered(live: &Live) -> Vec<Item> {
    ordered_with(live, kept(live))
}

/// All the items in the order of `kept`, or in their first order without it.
pub(in crate::ui) fn ordered_with(live: &Live, kept: Option<&SidebarItems>) -> Vec<Item> {
    let first = first(live);
    match kept {
        Some(kept) => {
            let ids: Vec<&str> = first.iter().map(|item| item.id).collect();
            let order = sidebar_items::arranged(&ids, &kept.order);
            in_order(first, &order)
        }
        None => first,
    }
}

/// What gasho-hub keeps of the items, while the trial feature is on: `None` off, and the sidebar is as it was.
///
/// In Gasho Canary, gasho-hub keeps them: only a gasho-hub that keeps them (4rtofl/Gasho.Hub#199) knows
/// `sidebar-items`. It sends none until they are first set, and none again once they are
/// put back as they were at first (its `docs/sidebar-items.md`): they are the first order, none hidden, then
/// (4rtofl/Gasho.GPUI#464).
pub(in crate::ui) fn kept(live: &Live) -> Option<&SidebarItems> {
    /// The first order, none hidden: what gasho-hub keeps while it sends none.
    static FIRST: SidebarItems = SidebarItems {
        order: Vec::new(),
        hidden: Vec::new(),
    };
    gasho_gpui::trial::SIDEBAR_ITEMS.then_some(())?;
    Some(
        live.machines
            .server
            .as_ref()
            .and_then(|server| server.sidebar_items.as_ref())
            .unwrap_or(&FIRST),
    )
}

/// The items this app shows, in their first order (gasho-web's: ホーム, the plugins' items, 端末, プラグイン,
/// 自動処理).
pub(in crate::ui) fn first(live: &Live) -> Vec<Item> {
    let unread = live.machines.unread();
    // `label`: the id of its text.
    let page = |id: &'static str, label: &str, icon: &'static str, route: Route, badge: Option<String>| Item {
        id,
        page: id,
        label: i18n::text(label).into(),
        icon,
        open: Command::Go(route),
        badge,
        plugin: None,
    };
    let mut items = vec![page(
        "home",
        "sidebar-home",
        "home",
        Route::Home,
        (unread > 0).then(|| unread.to_string()),
    )];
    let mut of_plugins = super::super::trial::plugin_page_items(live);
    if live.has_chat() {
        let name = live
            .machines
            .plugins
            .iter()
            .find(|info| info.id == gasho_gpui::just_chat::JustChat::ID)
            .map_or("Just Chat", |info| info.name());
        of_plugins.push(Item {
            id: CHAT,
            page: "chat",
            label: "Chat".into(),
            icon: "message-circle",
            open: Command::Chat,
            badge: None,
            plugin: Some(name.to_owned()),
        });
    }
    // In the plugins' order, by name.
    let name = |item: &Item| item.plugin.clone().unwrap_or_default();
    of_plugins.sort_by(|a, b| gasho_gpui::worktree::by_name(&name(a), &name(b)));
    items.extend(of_plugins);
    // In Gasho Canary it is in the settings (4rtofl/Gasho.Epic#2165), and the order kept keeps its place.
    if !super::super::trial::DEVICES_IN_SETTINGS {
        items.push(page(
            "devices",
            "sidebar-devices",
            "key-round",
            Route::Devices,
            super::devices_badge(live),
        ));
    }
    items.push(page(
        "plugins",
        "sidebar-plugins",
        "puzzle",
        Route::Plugins,
        super::plugins_badge(live),
    ));
    // 4rtofl/Gasho.Epic#251. While the Reactions are shown, they have their own heading in its place (4rtofl/Gasho.Epic#823):
    // the item is not among those shown nor among those ordered in the settings, and the order kept keeps it where it
    // was ([`sidebar_items::full_order`]), for when they are not.
    if !super::super::reactions::shown(live) {
        items.push(page(
            "automations",
            "sidebar-automations",
            "bot",
            Route::Automations,
            None,
        ));
    }
    items
}

/// `items` in the order of `ids`.
fn in_order(mut items: Vec<Item>, ids: &[String]) -> Vec<Item> {
    let mut ordered = Vec::with_capacity(items.len());
    for id in ids {
        if let Some(at) = items.iter().position(|item| item.id == id) {
            ordered.push(items.remove(at));
        }
    }
    ordered.extend(items);
    ordered
}

/// The items as the sidebar shows them.
pub(in crate::ui) fn items(live: &Live) -> Items {
    let all = ordered(live);
    match kept(live) {
        Some(kept) => {
            let (hidden, shown) = all.into_iter().partition(|item| sidebar_items::hidden(kept, item.id));
            Items { shown, hidden }
        }
        None => Items {
            shown: all,
            hidden: Vec::new(),
        },
    }
}
