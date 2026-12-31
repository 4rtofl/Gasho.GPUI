// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What Gasho Canary's update-together (4rtofl/Gasho.Epic#1979, `src/ui/trial/update_together.rs`) asks of this
//! app's own update: whether a version can be put in, where its download stands, and to open it again once the
//! rest are updated.

use gasho_gpui::self_update::{How, Offer, Step};
use gasho_gpui::trial::update_together::AppStand;
use gpui::{App, Context};

use super::State;
use crate::ui::Root;

impl Root {
    /// The version of this app that can be downloaded and put in now: none while it is the latest, is put in by
    /// hand, or is under way already.
    pub(in crate::ui) fn app_update_offered(&self) -> Option<String> {
        match &self.updates.state {
            State::Offered(Offer {
                version,
                how: How::Replace(_),
            }) => Some(version.to_string()),
            _ => None,
        }
    }

    /// Where this app's update stands, once it is started.
    pub(in crate::ui) fn app_stand(&self) -> Option<AppStand> {
        Some(match &self.updates.state {
            State::Quiet | State::Back(_) | State::Offered(_) => return None,
            State::Working(_, Step::Downloading { done, total }) => AppStand::Downloading(if *total == 0 {
                0.
            } else {
                (*done as f64 / *total as f64).min(1.)
            }),
            State::Working(_, Step::Checking) => AppStand::Checking,
            State::Waiting(..) => AppStand::Ready,
            State::Leaving(_) => AppStand::Leaving,
            failed @ State::Failed(..) => {
                AppStand::Failed(failed.card(false).note.map(|note| note.text).unwrap_or_default())
            }
        })
    }

    /// Opens the new version, downloaded and checked.
    pub(in crate::ui) fn reopen_for_update(&mut self, cx: &mut Context<Self>) {
        self.leave_for_update(cx);
    }

    /// Whether something is written that opening the new version would lose.
    pub(in crate::ui) fn written_and_not_kept(&self, cx: &App) -> bool {
        self.something_written(cx)
    }
}
