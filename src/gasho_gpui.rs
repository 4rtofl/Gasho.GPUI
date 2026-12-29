// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The library the screens (`ui`, src/main.rs) and the tests use: what the app does apart from its screens, which is
//! gasho-gpui-core's (crates/core/src/lib.rs), and the modules that need GPUI.

// A build without --workspace (the release's) takes gasho-gpui-core's features from the root's alone (Cargo.toml): one not
// passed on would make a Gasho Canary with Gasho's core, which no check with --workspace sees.
const _: () = assert!(
    gasho_gpui_core::CANARY == cfg!(feature = "canary"),
    "gasho-gpui and gasho-gpui-core differ in the feature canary: pass it on in Cargo.toml"
);
const _: () = assert!(
    gasho_gpui_core::JUST_CHAT == cfg!(feature = "just-chat"),
    "gasho-gpui and gasho-gpui-core differ in the feature just-chat: pass it on in Cargo.toml"
);

pub use gasho_gpui_core::*;

pub mod app_badge;
pub mod motion;
pub mod text_edit;
