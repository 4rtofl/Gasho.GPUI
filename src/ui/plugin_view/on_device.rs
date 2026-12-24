// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What this device keeps of the views once they are closed (gasho_gpui::plugin_drafts), shared by those open: read from
//! the app's settings as the first of them opens, and written there a moment after it changed.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::config;
use gasho_gpui::plugin_drafts::{self, Owner};
use gpui::Context;

use super::super::Root;

/// How long after a change it is written: what is typed meanwhile goes with it.
const SAVE_AFTER: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(super) struct OnDevice {
    kept: RefCell<plugin_drafts::OnDevice>,
    /// It is to be written soon.
    saving: Cell<bool>,
}

impl OnDevice {
    pub(super) fn draft(&self, owner: &Owner, key: &str) -> Option<String> {
        self.kept.borrow().drafts.text(owner, key).map(str::to_owned)
    }

    /// Keeps `text` as the draft of the field `key`, or forgets it with an empty one: whether that changes anything.
    pub(super) fn write_draft(&self, owner: &Owner, key: &str, text: &str) -> bool {
        let now = gasho_gpui::usage::now_ms();
        self.kept.borrow_mut().drafts.write(owner, key, text, now)
    }
}

impl Root {
    pub(super) fn plugin_on_device(&mut self) -> Rc<OnDevice> {
        let path = self.path.as_ref().ok().cloned();
        let Some(live) = self.live_mut() else {
            return Rc::default();
        };
        let kept = live.plugin_views.on_device.get_or_insert_with(|| {
            let kept = path.and_then(|path| config::load(&path).ok().flatten());
            Rc::new(OnDevice {
                kept: RefCell::new(kept.map(|kept| kept.plugin_views).unwrap_or_default()),
                saving: Cell::default(),
            })
        });
        kept.clone()
    }

    /// What this device keeps of the views changed: it is written soon.
    pub(super) fn keep_plugin_views(&mut self, cx: &mut Context<Self>) {
        let on_device = self.plugin_on_device();
        if on_device.saving.replace(true) {
            return;
        }
        cx.spawn(async move |root, cx| {
            cx.background_executor().timer(SAVE_AFTER).await;
            on_device.saving.set(false);
            root.update(cx, |root, _| {
                let kept = on_device.kept.borrow().clone();
                // Not kept, it stays for as long as the app is open, as with gasho-web's blocked localStorage.
                if let Err(e) = root.save_config(|saved| saved.plugin_views = kept) {
                    eprintln!("プラグインの画面の書きかけを保存できませんでした: {e}");
                }
            })
            .ok();
        })
        .detach();
    }

    /// The plugin took `sent`, the drafts of `owner` by their keys, from the view `from`: what was written after them
    /// stays. Another view open with one of them has it no more either.
    pub(super) fn plugin_drafts_sent(
        &mut self,
        owner: &Owner,
        from: &str,
        sent: &[(String, String)],
        cx: &mut Context<Self>,
    ) {
        let on_device = self.plugin_on_device();
        let now = gasho_gpui::usage::now_ms();
        let mut changed = false;
        for (key, text) in sent {
            changed |= on_device.kept.borrow_mut().drafts.sent(owner, key, text, now);
        }
        if changed {
            self.keep_plugin_views(cx);
        }
        let Some(live) = self.live_mut() else { return };
        let others: Vec<_> = (live.plugin_views.all())
            .filter(|view| {
                let view = view.read(cx);
                view.instance != from && view.owner() == *owner
            })
            .cloned()
            .collect();
        for view in others {
            view.update(cx, |view, cx| view.drafts_sent(sent, cx));
        }
    }

    /// The keys of the fields the views of `owner` have a draft of, the newest first (`view.drafts`).
    // Told with 4rtofl/Gasho.GPUI#861, as what follows is.
    #[allow(dead_code)]
    pub(in crate::ui) fn plugin_draft_keys(&mut self, owner: &Owner) -> Vec<String> {
        self.plugin_on_device().kept.borrow().drafts.keys(owner)
    }

    /// The session `from` of `machine` goes on as `to` (`/clear`): so do the drafts of its views.
    #[allow(dead_code)]
    pub(in crate::ui) fn plugin_session_changed(
        &mut self,
        machine: &str,
        from: &str,
        to: &str,
        cx: &mut Context<Self>,
    ) {
        let on_device = self.plugin_on_device();
        let changed = (on_device.kept.borrow_mut().drafts).session_changed(machine, from, to);
        if changed {
            self.keep_plugin_views(cx);
        }
    }
}
