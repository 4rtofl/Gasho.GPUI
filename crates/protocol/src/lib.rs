// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-hub and this app say to each other on `/ws/client`, written by hand as gasho-web's `packages/protocol` has
//! it, until a shared crate takes its place (4rtofl/Gasho.GPUI#2). Only the types and how their JSON is read and written
//! are here: what the app makes of them is gasho-gpui-core's, which re-exports them under the names they had there
//! (4rtofl/Gasho.Epic#2028).

/// Whether this crate is built as Gasho Canary's (the feature `canary`).
pub const CANARY: bool = cfg!(feature = "canary");

pub mod automation;
#[cfg(feature = "canary")]
pub mod browser;
pub mod messages;
#[cfg(feature = "canary")]
pub mod monitor;
#[cfg(feature = "canary")]
pub mod orchestration;
pub mod plugin;
pub mod read;
