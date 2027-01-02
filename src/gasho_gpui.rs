// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The library the program (src/main.rs), the app of Android (docs/android-host.md) and the tests use: what the app does
//! apart from its screens, which is gasho-gpui-core's (crates/core/src/lib.rs), what the screens' parts are built on, which
//! is gasho-gpui-primitives' (crates/primitives/src/lib.rs), and the other modules that need GPUI, with the screens (`ui`)
//! and what starts them (`app`).

// A build without --workspace (the release's) takes gasho-gpui-core's features from the root's alone (Cargo.toml): one not
// passed on would make a Gasho Canary with Gasho's core, which no check with --workspace sees.
const _: () = assert!(
    gasho_gpui_core::CANARY == cfg!(feature = "canary"),
    "gasho-gpui and gasho-gpui-core differ in the feature canary: pass it on in Cargo.toml"
);

pub use gasho_gpui_core::*;
pub use gasho_gpui_primitives::{md_looks, motion, text_edit};

// The screens name the rest of the library as another crate does.
extern crate self as gasho_gpui;

pub mod app;
pub mod app_badge;
mod ui;
