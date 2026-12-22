// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「リポジトリを追加」 at the right of the worktrees' title (the trial feature add-repo, 4rtofl/Gasho.Epic#1225, Gasho
//! Canary's).

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// The panel's state.
#[derive(Default)]
pub struct AddRepo;

#[cfg(all(test, target_os = "linux"))]
impl AddRepo {
    fn refusal(&self) -> Option<&str> {
        None
    }

    fn focused(&self, _: &gpui::Window, _: &gpui::App) -> bool {
        false
    }
}
