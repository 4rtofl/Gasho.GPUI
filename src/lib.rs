//! Gasho's native app. It is to talk to gasho-hub as the screens do (`/api/`, `/ws/client`, a device's token from pairing),
//! never to gasho-daemon (4rtofl/Gasho.GPUI#1).

pub mod attachment;
pub mod bulk_update;
#[cfg(feature = "just-chat")]
pub mod chat_availability;
pub mod config;
pub mod dashboard;
pub mod emoji;
pub mod file_text;
pub mod folders;
pub mod graph_layout;
pub mod hub;
pub mod image_view;
pub mod launch;
pub mod markdown;
pub mod model;
pub mod notification_stack;
pub mod notify;
pub mod outside;
pub mod palette;
pub mod pending;
pub mod plugin;
pub mod plugin_call;
pub mod prompt_history;
pub mod question;
pub mod release_channel;
pub mod session;
pub mod slash;
pub mod state;
pub mod text_edit;
pub mod transcript_group;
pub mod turns;
pub mod usage;
pub mod working;
pub mod worktree;
pub mod ws;
