// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The places the screen went through, which back and forward go over again, as the browser's history of gasho-web's
//! hash (`lib/route.ts`'s `go`): a move to another place adds the one left to the trail, and lets go of those gone back
//! from; a move that replaces the place, as gasho-web's `go(…, { replace: true })`, adds nothing.

use gpui::{Context, Keystroke};

use super::{Root, Route, Screen, SidePanel, reading};

/// Where the screen is, as gasho-web's hash holds it: the page, and the panel beside a session's conversation.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Place {
    route: Route,
    panel: SidePanel,
}

/// The places left, and those gone back from.
#[derive(Debug, Default)]
pub(super) struct Trail {
    back: Vec<Place>,
    forward: Vec<Place>,
}

impl Place {
    #[cfg_attr(not(feature = "canary"), allow(dead_code))]
    pub(super) fn new(route: Route, panel: SidePanel) -> Self {
        Self { route, panel }
    }
}

impl Trail {
    /// Whether `place` is the one left last.
    #[cfg_attr(not(feature = "canary"), allow(dead_code))]
    fn left_last(&self, place: &Place) -> bool {
        self.back.last() == Some(place)
    }

    fn towards(&mut self, way: Way) -> &mut Vec<Place> {
        match way {
            Way::Back => &mut self.back,
            Way::Forward => &mut self.forward,
        }
    }
}

/// Which way over the trail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Back,
    Forward,
}

impl Way {
    fn other(self) -> Self {
        match self {
            Self::Back => Self::Forward,
            Self::Forward => Self::Back,
        }
    }

    /// A browser's keys for it: Alt+←/→ (the other way round where the screens are read from right to left), or ⌘[ / ⌘]
    /// on macOS, whose Option+←/→ move by words in a field.
    pub(super) fn of_key(keystroke: &Keystroke) -> Option<Self> {
        let m = keystroke.modifiers;
        let (held, back, forward) = if cfg!(target_os = "macos") {
            (m.platform, "[", "]")
        } else {
            (m.alt, "left", "right")
        };
        if !held || m.number_of_modifiers() != 1 {
            return None;
        }
        match reading::along(&keystroke.key) {
            key if key == back => Some(Self::Back),
            key if key == forward => Some(Self::Forward),
            _ => None,
        }
    }
}

impl Root {
    pub(super) fn place(&self) -> Option<Place> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        Some(Place {
            route: live.route.clone(),
            panel: self.panel.clone(),
        })
    }

    /// After a move from `from`: the place left goes on the trail, unless the move replaced it.
    pub(super) fn passed(&mut self, from: Option<Place>) {
        if self.replace_moves {
            return;
        }
        let now = self.place();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if let Some(from) = from.filter(|from| now.as_ref() != Some(from)) {
            live.trail.back.push(from);
            live.trail.forward.clear();
        }
    }

    /// Makes the moves of `step` replace the place, as gasho-web's `go(…, { replace: true })`.
    pub(super) fn replacing(&mut self, cx: &mut Context<Self>, step: impl FnOnce(&mut Self, &mut Context<Self>)) {
        let was = std::mem::replace(&mut self.replace_moves, true);
        step(self, cx);
        self.replace_moves = was;
    }

    /// Back or forward by a key or a button of the mouse, as a browser's, unless what is open over the screen, or the
    /// viewer of the files sent, holds the keys.
    pub(super) fn travel_shortcut(&mut self, way: Way, cx: &mut Context<Self>) {
        if !self.keys_owned(cx) && !self.detail_ref().is_some_and(|d| d.viewing()) {
            self.travel(way, cx);
        }
    }

    /// Back over the trail to `place`, if it is the one left last: whether it was.
    #[cfg_attr(not(feature = "canary"), allow(dead_code))]
    pub(super) fn return_to(&mut self, place: &Place, cx: &mut Context<Self>) -> bool {
        let last = matches!(&self.screen, Screen::Connected(live) if live.trail.left_last(place));
        if last {
            self.travel(Way::Back, cx);
        }
        last
    }

    /// Back to the place left last, or forward to the one gone back from last.
    pub(super) fn travel(&mut self, way: Way, cx: &mut Context<Self>) {
        let Some(from) = self.place() else {
            return;
        };
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(to) = live.trail.towards(way).pop() else {
            return;
        };
        live.trail.towards(way.other()).push(from);
        self.replacing(cx, |this, cx| {
            this.go(to.route, cx);
            match to.panel {
                SidePanel::None => this.close_panel(cx),
                panel => this.open_panel(panel, cx),
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use gasho_gpui::i18n::{ARABIC, use_language_on_this_thread};

    use super::*;

    #[test]
    fn what_was_left_last_is_told_from_the_rest() {
        let at = |route: Route| Place {
            route,
            panel: SidePanel::None,
        };
        let trail = Trail {
            back: vec![at(Route::Home), at(Route::Plugins)],
            forward: vec![at(Route::Settings)],
        };
        assert!(trail.left_last(&at(Route::Plugins)));
        assert!(!trail.left_last(&at(Route::Home)) && !trail.left_last(&at(Route::Settings)));
        assert!(!Trail::default().left_last(&at(Route::Home)));
    }

    #[test]
    fn a_browser_s_keys_go_back_and_forward() {
        let key = |key: &'static str| Way::of_key(&Keystroke::parse(key).unwrap());
        if cfg!(target_os = "macos") {
            assert_eq!(key("cmd-["), Some(Way::Back));
            assert_eq!(key("cmd-]"), Some(Way::Forward));
            assert_eq!(key("alt-left"), None, "a word back in a field");
        } else {
            assert_eq!(key("alt-left"), Some(Way::Back));
            assert_eq!(key("alt-right"), Some(Way::Forward));
            assert_eq!(key("ctrl-["), None);
        }
        for other in ["left", "ctrl-alt-left", "alt-shift-left", "alt-up", "ctrl-left"] {
            assert_eq!(key(other), None, "{other}");
        }
        // As the arrows of the buttons point there; the brackets are where they were on the keyboard
        // (4rtofl/Gasho.Epic#1310).
        use_language_on_this_thread(&ARABIC);
        let back = if cfg!(target_os = "macos") {
            "cmd-["
        } else {
            "alt-right"
        };
        assert_eq!(key(back), Some(Way::Back));
    }
}
