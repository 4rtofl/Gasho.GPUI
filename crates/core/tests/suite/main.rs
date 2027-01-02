// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tests of gasho-gpui-core, in one program: each program of its own is linked with all the crate brings
//! (4rtofl/Gasho.Epic#1730). A test that writes the environment is a program of its own beside this one, as
//! `../app_part.rs` is.

mod api_account;
mod app_icon;
mod attachment;
mod auth_session;
mod browser;
mod bulk_update;
mod cloneable;
mod config;
mod connection_controller;
mod dashboard;
mod devices_cards;
#[cfg(all(feature = "canary", any(unix, windows)))]
mod direct;
mod edition;
mod emoji;
mod file_editor;
mod file_router;
mod folders;
mod gassho_mode;
mod github_refs;
mod graph_layout;
mod home_ui_state;
mod http;
mod hub;
mod i18n;
mod just_chat;
mod launch;
mod machines;
mod markdown;
mod media_controller;
mod model;
mod model_catalog;
mod monitor;
mod notice_queue;
mod orchestration;
mod orchestration_handoff;
mod orchestration_settings;
mod orchestration_trust;
mod outside;
mod palette;
mod pending;
mod plugin;
mod plugin_call;
mod plugin_drafts;
mod plugin_host;
mod plugin_picker;
mod plugin_tree;
mod plugin_tree_2;
mod plugin_views;
mod prompt_history;
mod protocol_orchestration;
mod protocol_plugin;
mod protocol_state;
mod question;
mod reply_visual;
mod reply_visual_cards;
mod reply_visual_check;
mod reply_visual_pace;
mod reply_visual_scene;
mod reply_visual_sound;
mod run_log;
mod same_answers;
mod selectable_list;
mod session;
mod session_list;
mod session_ui_state;
mod sidebar_ui_state;
mod slash;
mod state;
mod store;
mod store_conversation;
mod store_machines;
mod terminal_controller;
#[cfg(all(feature = "canary", unix))]
mod this_machine;
#[cfg(all(feature = "canary", windows))]
mod this_machine_windows;
mod transcript_group;
mod unified_diff;
mod usage;
mod worktree;
mod ws;
