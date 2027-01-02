// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the screens meet the trial features that are Gasho Canary's alone (4rtofl/Gasho.Epic#1016, docs/canary.md):
//! Canary's in `trial/canary.rs`, which also has the modules of those features (built with the cargo feature
//! `canary` only), and Gasho's, which has none of them, in `trial/stable.rs`. The screens ask these, never which app
//! they are drawn by.

#[cfg(feature = "canary")]
mod canary;
#[cfg(not(feature = "canary"))]
mod stable;

#[cfg(feature = "canary")]
pub(super) use canary::*;
#[cfg(not(feature = "canary"))]
pub(super) use stable::*;

#[cfg(feature = "canary")]
mod logs;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_logs.rs"]
mod logs;

pub(super) use logs::*;

#[cfg(feature = "canary")]
mod monitor;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_monitor.rs"]
mod monitor;

pub(super) use monitor::*;

#[cfg(feature = "canary")]
mod plugin_views;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_plugin_views.rs"]
mod plugin_views;

pub(super) use plugin_views::*;

#[cfg(feature = "canary")]
mod subtasks;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_subtasks.rs"]
mod subtasks;

pub(super) use subtasks::*;

#[cfg(feature = "canary")]
mod update_together;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_update_together.rs"]
mod update_together;

pub(super) use update_together::*;

#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
mod file_viewer;
#[cfg(not(all(feature = "canary", not(any(target_family = "wasm", target_os = "android")))))]
#[path = "trial/no_file_viewer.rs"]
mod file_viewer;

pub(super) use file_viewer::*;

#[cfg(all(feature = "canary", any(unix, windows), not(target_os = "android")))]
mod direct;
#[cfg(not(all(feature = "canary", any(unix, windows), not(target_os = "android"))))]
#[path = "trial/no_direct.rs"]
mod direct;

pub(super) use direct::*;

#[cfg(feature = "canary")]
mod server_setup;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_server_setup.rs"]
mod server_setup;

pub(super) use server_setup::*;

/// Opens a file of the conversation as its chip is pressed.
pub(super) type OpenFile = Box<dyn Fn(&mut super::Root, &mut gpui::Context<super::Root>)>;

/// What the page of a worktree without a session says to do, as its tabs are, by its id.
const NO_SESSION: &str = "app-worktree-empty";

#[cfg(all(test, target_os = "linux"))]
mod agent_tools_tests;
#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod direct_tests;
#[cfg(all(test, target_os = "linux"))]
mod slash_command_tests;
#[cfg(all(test, target_os = "linux"))]
mod subtask_tests;
#[cfg(all(test, target_os = "linux"))]
mod tests;
