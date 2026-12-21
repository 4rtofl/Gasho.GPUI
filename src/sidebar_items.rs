// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The order of the sidebar's items and those hidden in 「その他のツール」 (the trial feature
//! [`crate::trial::SIDEBAR_ITEMS`], 4rtofl/Gasho.Epic#768), as gasho-web arranges them: what gasho-hub keeps
//! ([`SidebarItems`]) read against the items this app shows, and what is sent back as they are moved or hidden.
//!
//! The items are named by gasho-web's ids: `home`, `devices`, `plugins`, `automations`, `beta`, and a plugin's
//! `plugin:<plugin>:<item>`. 「設定」 and 「その他のツール」 are none of them: they stay last.

use crate::state::SidebarItems;

/// What a plugin's item's id starts with: only those can be hidden.
pub const PLUGIN: &str = "plugin:";

/// Whether the item `id` is a plugin's, which can be hidden.
pub fn is_plugin(id: &str) -> bool {
    id.starts_with(PLUGIN)
}

/// The whole order to keep: `order` as kept, without the same id twice, with each item of `present` (in the order the
/// items are in at first) that it does not have put right after the one before it in that first order, or first. The
/// ids in `order` that are not present stay where they are.
pub fn full_order(present: &[&str], order: &[String]) -> Vec<String> {
    let mut full: Vec<String> = Vec::with_capacity(order.len() + present.len());
    for id in order {
        if !full.contains(id) {
            full.push(id.clone());
        }
    }
    for (i, id) in present.iter().enumerate() {
        if full.iter().any(|kept| kept == id) {
            continue;
        }
        let after = present[..i]
            .iter()
            .rev()
            .find_map(|before| full.iter().position(|kept| kept == before));
        full.insert(after.map_or(0, |at| at + 1), (*id).to_owned());
    }
    full
}

/// The items of `present` in the order they show in.
pub fn arranged(present: &[&str], order: &[String]) -> Vec<String> {
    full_order(present, order)
        .into_iter()
        .filter(|id| present.contains(&id.as_str()))
        .collect()
}

/// The order to keep once the item `id` is moved to the place `to` among those of `present` (as [`arranged`] shows
/// them): right before the item there when it goes up, right after it when it goes down. The others stay where they
/// are, those not present too. `None` when it does not move.
pub fn moved(present: &[&str], order: &[String], id: &str, to: usize) -> Option<Vec<String>> {
    let shown = arranged(present, order);
    let from = shown.iter().position(|shown| shown == id)?;
    let to = to.min(shown.len() - 1);
    if from == to {
        return None;
    }
    let target = shown[to].clone();
    let mut full = full_order(present, order);
    full.retain(|kept| kept != id);
    let at = full.iter().position(|kept| *kept == target)?;
    full.insert(if to > from { at + 1 } else { at }, id.to_owned());
    Some(full)
}

/// The ids to keep hidden once the item `id` is hidden, or shown when `hidden` is false. Those not shown here stay.
pub fn toggled(kept: &[String], id: &str, hidden: bool) -> Vec<String> {
    let mut ids: Vec<String> = kept.iter().filter(|kept| *kept != id).cloned().collect();
    if hidden && is_plugin(id) {
        ids.push(id.to_owned());
    }
    ids
}

/// Whether the items of `present` show otherwise than they are at first: in another order, or some hidden. Ids kept
/// that are not present change nothing that shows.
pub fn changed(present: &[&str], items: &SidebarItems) -> bool {
    arranged(present, &items.order) != present
        || items
            .hidden
            .iter()
            .any(|id| is_plugin(id) && present.contains(&id.as_str()))
}

/// Whether the item `id` is hidden in 「その他のツール」.
pub fn hidden(items: &SidebarItems, id: &str) -> bool {
    is_plugin(id) && items.hidden.iter().any(|hidden| hidden == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAT: &str = "plugin:just-chat:chat";
    const PRESENT: [&str; 6] = ["home", CHAT, "devices", "plugins", "automations", "beta"];

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn nothing_kept_is_the_first_order() {
        assert_eq!(arranged(&PRESENT, &[]), ids(&PRESENT));
        assert_eq!(full_order(&PRESENT, &[]), ids(&PRESENT));
    }

    #[test]
    fn the_order_kept_comes_first_and_the_others_go_after_the_one_before_them_at_first() {
        // Chat, put in afterwards, goes after ホーム; the last after 自動処理, wherever that is.
        let order = ids(&["automations", "home", "devices", "plugins"]);
        assert_eq!(
            arranged(&PRESENT, &order),
            ids(&["automations", "beta", "home", CHAT, "devices", "plugins"])
        );
        // ホーム not kept, with none before it, goes first.
        let order = ids(&["devices", CHAT]);
        assert_eq!(
            arranged(&PRESENT, &order),
            ids(&["home", "devices", "plugins", "automations", "beta", CHAT])
        );
    }

    #[test]
    fn ids_this_app_does_not_show_are_skipped_but_kept_where_they_are() {
        let order = ids(&["plugin:kanban:board", "devices", "home", "plugin:review:list", CHAT]);
        let present = ["home", CHAT, "devices", "plugins"];
        // プラグイン, not kept, goes after 端末, the one before it at first.
        assert_eq!(arranged(&present, &order), ids(&["devices", "plugins", "home", CHAT]));
        assert_eq!(
            full_order(&present, &order),
            ids(&[
                "plugin:kanban:board",
                "devices",
                "plugins",
                "home",
                "plugin:review:list",
                CHAT
            ])
        );
        // The same id twice counts once.
        assert_eq!(
            arranged(&present, &ids(&["devices", "devices"])),
            ids(&["home", CHAT, "devices", "plugins"])
        );
    }

    #[test]
    fn moving_an_item_keeps_the_ids_not_shown_where_they_are() {
        let order = ids(&["home", "plugin:kanban:board", CHAT, "devices"]);
        let present = ["home", CHAT, "devices"];
        // Up: before the one it goes in place of.
        assert_eq!(
            moved(&present, &order, "devices", 0),
            Some(ids(&["devices", "home", "plugin:kanban:board", CHAT]))
        );
        // Down: after it.
        assert_eq!(
            moved(&present, &order, "home", 1),
            Some(ids(&["plugin:kanban:board", CHAT, "home", "devices"]))
        );
        assert_eq!(
            moved(&present, &order, "home", 9),
            Some(ids(&["plugin:kanban:board", CHAT, "devices", "home"]))
        );
        assert_eq!(moved(&present, &order, "home", 0), None);
        assert_eq!(moved(&present, &order, "beta", 0), None);
        // From nothing kept, the whole order is sent.
        assert_eq!(
            moved(&PRESENT, &[], CHAT, 3),
            Some(ids(&["home", "devices", "plugins", CHAT, "automations", "beta"]))
        );
    }

    #[test]
    fn only_plugins_items_are_hidden_and_the_others_hidden_stay() {
        let kept = ids(&["plugin:kanban:board"]);
        assert_eq!(toggled(&kept, CHAT, true), ids(&["plugin:kanban:board", CHAT]));
        assert_eq!(toggled(&ids(&[CHAT, "plugin:kanban:board"]), CHAT, false), kept);
        assert_eq!(toggled(&kept, "home", true), kept);
        let items = SidebarItems {
            order: vec![],
            hidden: ids(&["home", CHAT]),
        };
        assert!(hidden(&items, CHAT));
        assert!(!hidden(&items, "home"));
    }

    #[test]
    fn it_changed_only_as_what_shows_changed() {
        let none = SidebarItems::default();
        assert!(!changed(&PRESENT, &none));
        let elsewhere = SidebarItems {
            order: ids(&["plugin:kanban:board"]),
            hidden: ids(&["plugin:kanban:board"]),
        };
        assert!(!changed(&PRESENT, &elsewhere));
        let same = SidebarItems {
            order: ids(&PRESENT),
            hidden: vec![],
        };
        assert!(!changed(&PRESENT, &same));
        // 端末 alone kept first is still after ホーム and Chat, put in after nothing and ホーム.
        let first = SidebarItems {
            order: ids(&["devices"]),
            hidden: vec![],
        };
        assert!(!changed(&PRESENT, &first));
        let moved = SidebarItems {
            order: ids(&["devices", "home"]),
            hidden: vec![],
        };
        assert!(changed(&PRESENT, &moved));
        let hidden = SidebarItems {
            order: vec![],
            hidden: ids(&[CHAT]),
        };
        assert!(changed(&PRESENT, &hidden));
    }
}
