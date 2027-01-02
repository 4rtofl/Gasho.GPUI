// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What Gasho's native app does apart from its screens: it knows nothing of GPUI (4rtofl/Gasho.Epic#1729).
//!
//! Gasho's native app. It is to talk to gasho-hub as the screens do (`/api/`, `/ws/client`, a device's token from pairing),
//! never to gasho-daemon (4rtofl/Gasho.GPUI#1). On a computer it reads its own releases as well, to update itself
//! (`self_update`).

/// Whether this crate is built as Gasho Canary's (the feature `canary`).
pub const CANARY: bool = cfg!(feature = "canary");

// gasho-gpui-protocol takes its features from this crate's (Cargo.toml).
const _: () = assert!(
    gasho_gpui_protocol::CANARY == CANARY,
    "gasho-gpui-core and gasho-gpui-protocol differ in the feature canary: pass it on in Cargo.toml"
);

#[cfg(any(target_os = "android", test))]
pub mod android_host;
pub mod api_account;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub mod app_icon;
// The app parts of plugins of plugin API 2, run with wasmtime: Gasho Canary's alone (the trial feature wasm-plugins,
// docs/canary.md), and neither on the web, which has no wasmtime, nor on Android, where it is not run yet.
#[cfg(all(feature = "canary", not(any(target_family = "wasm", target_os = "android"))))]
pub mod app_part;
pub mod attachment;
pub mod auth_session;
pub mod automation;
pub mod base64;
// The IntegratedBrowser: Gasho Canary's alone (docs/canary.md).
#[cfg(feature = "canary")]
pub mod browser;
pub mod bulk_update;
pub mod calendar;
pub mod chat_availability;
pub mod cloneable;
pub mod config;
pub mod connection_controller;
pub mod dashboard;
pub mod devices_cards;
pub mod digits;
// gasho-daemon's direct way (4rtofl/Gasho.Epic#2164): Gasho Canary's alone, and not on Android, where no gasho-daemon runs.
#[cfg(all(feature = "canary", any(unix, windows), not(target_os = "android")))]
mod daemon_socket;
#[cfg(all(feature = "canary", any(unix, windows), not(target_os = "android")))]
pub mod direct;
#[cfg(not(all(feature = "canary", any(unix, windows), not(target_os = "android"))))]
#[path = "no_direct.rs"]
pub mod direct;
pub mod edition;
pub mod emoji;
pub mod file_editor;
pub mod file_router;
pub mod file_text;
pub mod folders;
pub mod github_refs;
pub mod graph_layout;
pub mod home_ui_state;
pub mod http;
pub mod hub;
pub mod i18n;
pub mod image_view;
pub mod just_chat;
pub mod launch;
pub mod local_time;
pub mod markdown;
pub mod media_controller;
pub mod model;
pub mod notice_queue;
pub mod notify;
pub mod outside;
pub mod palette;
pub mod pending;
pub mod plugin;
pub mod plugin_call;
// The trial feature wasm-plugins' (docs/canary.md): the trees of plugins' views, and the places and parts they are
// drawn by. Gasho Canary's alone, as the app parts are.
#[cfg(feature = "canary")]
pub mod plugin_drafts;
#[cfg(feature = "canary")]
pub mod plugin_host;
#[cfg(feature = "canary")]
pub mod plugin_tree;
#[cfg(feature = "canary")]
pub mod plugin_views;
pub mod prompt_history;
pub mod question;
#[cfg(feature = "canary")]
pub mod question_bubbles;
pub mod reduced_motion;
pub mod reply_image;
pub mod reply_turns;
pub mod reply_visual;
// The log of what happens as the app runs (docs/run-log.md): Gasho Canary's alone, and Gasho's writes nothing.
#[cfg(feature = "canary")]
pub mod runlog;
#[cfg(not(feature = "canary"))]
#[path = "runlog/none.rs"]
pub mod runlog;
pub mod schedule;
pub mod selectable_list;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub mod self_update;
pub mod senju;
// The trial feature server-setup's (docs/canary.md): Gasho Canary's alone. On the web and on Android, which have no ssh,
// what is not of ssh is used: the software beside Gasho.
#[cfg(feature = "canary")]
pub mod server_setup;
pub mod session;
#[cfg(feature = "canary")]
pub mod session_list;
pub mod session_ui_state;
pub mod sidebar_items;
pub mod sidebar_ui_state;
pub mod slash;
pub mod state;
pub mod store;
pub mod terminal;
pub mod terminal_controller;
pub mod transcript_group;
pub mod trial;
// What the solids of a reply's card and the 3D models of the Viewer are drawn by: Gasho Canary's alone, as they are.
#[cfg(feature = "canary")]
pub mod triangles;
pub mod turns;
// The diffs plugins' views show (the trial feature wasm-plugins).
#[cfg(feature = "canary")]
pub mod unified_diff;
pub mod usage;
pub mod version;
#[cfg(target_family = "wasm")]
pub mod web_host;
pub mod work_steps;
pub mod working;
pub mod worktree;
pub mod ws;
