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

/// Whether this crate is built with Just Chat (the feature `just-chat`).
pub const JUST_CHAT: bool = cfg!(feature = "just-chat");

pub mod api_account;
#[cfg(not(target_family = "wasm"))]
pub mod app_icon;
// The app parts of plugins of plugin API 2, run with wasmtime: Gasho Canary's alone (the trial feature wasm-plugins,
// docs/canary.md), and not on the web, which has no wasmtime.
#[cfg(all(feature = "canary", not(target_family = "wasm")))]
pub mod app_part;
pub mod attachment;
pub mod automation;
pub mod base64;
// The IntegratedBrowser: Gasho Canary's alone (docs/canary.md).
#[cfg(feature = "canary")]
pub mod browser;
pub mod bulk_update;
pub mod calendar;
#[cfg(feature = "just-chat")]
pub mod chat_availability;
pub mod cloneable;
pub mod config;
pub mod dashboard;
pub mod devices_cards;
pub mod digits;
pub mod edition;
pub mod emoji;
pub mod file_text;
pub mod folders;
pub mod github_refs;
pub mod graph_layout;
// The HTML in a reply: Gasho Canary's alone (docs/canary.md).
#[cfg(feature = "canary")]
pub mod html;
pub mod http;
pub mod hub;
pub mod i18n;
pub mod image_view;
pub mod launch;
pub mod local_time;
pub mod markdown;
pub mod md_looks;
pub mod model;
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
pub mod schedule;
#[cfg(not(target_family = "wasm"))]
pub mod self_update;
pub mod senju;
pub mod session;
#[cfg(feature = "canary")]
pub mod session_list;
pub mod sidebar_items;
pub mod slash;
pub mod state;
pub mod terminal;
pub mod transcript_group;
pub mod trial;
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
