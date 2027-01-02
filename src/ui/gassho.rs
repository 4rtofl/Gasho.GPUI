// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 合掌モード (gassho-mode, 4rtofl/Gasho.Epic#2263), Gasho Canary's alone: the agents that take it are told to put no emoji
//! in their replies but one 🙏 where they ask for something ([`gasho_gpui::trial::gassho_mode`]). What switches it is an
//! easter egg, gasho-web's: the 🙏 of 「Gasho App」 in the settings, tapped three times (`egg.rs`), comes to the middle of the
//! window (`overlay.rs`), and its hands, held apart and let go, clap (`clap.rs`). While it is on, the card says so, with a
//! button that switches it off.

use std::cell::Cell;
use std::rc::Rc;

use gasho_gpui::config::Config;
use gasho_gpui::i18n;
use gasho_gpui::plugin_views::Tone;
use gpui::{AnyElement, Bounds, Context, Entity, FocusHandle, Pixels, Task, Window, deferred, div, prelude::*};

use super::sound_output::Output;
use super::{Root, window_controls};

#[cfg(not(any(target_family = "wasm", target_os = "android")))]
mod clap;
#[cfg(any(target_family = "wasm", target_os = "android"))]
#[path = "gassho/no_clap.rs"]
mod clap;
mod egg;
mod overlay;

/// Over all of the window: its own buttons, and the bubble of a question.
const PRIORITY: usize = window_controls::PRIORITY + 2;

#[derive(Default)]
pub(in crate::ui) struct Gassho {
    /// Whether the mode is on.
    on: bool,
    taps: Option<egg::Taps>,
    /// Where the 🙏 of the card was drawn last.
    pub(in crate::ui) logo: Rc<Cell<Bounds<Pixels>>>,
    open: Option<Entity<overlay::Overlay>>,
    /// The clap heard now, until it ends.
    clap: Option<(Output, Task<()>)>,
}

impl Gassho {
    /// As the settings kept it.
    pub(in crate::ui) fn new(saved: Option<&Config>) -> Self {
        Self {
            on: saved.is_some_and(|saved| saved.gassho_mode),
            ..Self::default()
        }
    }

    pub(in crate::ui) fn on(&self) -> bool {
        self.on
    }

    /// Whether the easter egg is over the window, which has the keys then.
    pub(in crate::ui) fn open(&self) -> bool {
        self.open.is_some()
    }

    pub(in crate::ui) fn layer(&self) -> Option<AnyElement> {
        let open = self.open.clone()?;
        Some(
            deferred(div().absolute().inset_0().child(open))
                .with_priority(PRIORITY)
                .into_any_element(),
        )
    }
}

impl Root {
    /// A tap on the 🙏 of the card: the third in time has it come.
    pub(in crate::ui) fn tap_gassho(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let taps = egg::count_tap(self.gassho.taps, cx.background_executor().now());
        self.gassho.taps = Some(taps);
        if taps.count == egg::TAPS && !self.gassho.open() {
            let (root, from) = (cx.weak_entity(), self.gassho.logo.get());
            self.gassho.open = Some(cx.new(|cx| overlay::Overlay::new(root, from, window, cx)));
            cx.notify();
        }
    }

    /// Before each drawing: it is gone with the card it came from.
    pub(in crate::ui) fn sync_gassho(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.gassho.open() && !self.machines_shown(cx) {
            self.gassho.open = None;
            window.focus(&self.focus, cx);
        }
    }

    /// The hands met: the clap is heard, where it can be, and the mode is switched.
    fn gassho_clapped(&mut self, clap: Option<clap::Clap>, cx: &mut Context<Self>) {
        self.gassho.clap = clap.map(|clap| {
            // The device may still hold some of it.
            let ends = cx.background_executor().timer(clap.length() * 2);
            let ended = cx.spawn(async move |this, cx| {
                ends.await;
                this.update(cx, |root, _| root.gassho.clap = None).ok();
            });
            (clap.play(), ended)
        });
        let on = !self.gassho.on;
        self.set_gassho_mode(on, cx);
        let said = if on {
            "machines-gassho-switched-on"
        } else {
            "machines-gassho-switched-off"
        };
        self.plugin_toast(i18n::text(said).into(), cx);
    }

    /// It faded away: `opener` has the focus again.
    fn gassho_gone(&mut self, opener: Option<FocusHandle>, window: &mut Window, cx: &mut Context<Self>) {
        self.gassho.open = None;
        window.focus(&self.focus, cx);
        if let Some(opener) = opener {
            self.focus_back(&opener, window, cx);
        }
        cx.notify();
    }

    /// Switches the mode at once, and keeps it for the next run.
    pub(in crate::ui) fn set_gassho_mode(&mut self, on: bool, cx: &mut Context<Self>) {
        self.gassho.on = on;
        if let Err(e) = self.save_config(|saved| saved.gassho_mode = on) {
            let why = i18n::text_with("machines-gassho-not-saved", [("error", e.into())]);
            self.plugin_notice_of(why, Tone::Error, cx);
        }
        cx.notify();
    }
}
