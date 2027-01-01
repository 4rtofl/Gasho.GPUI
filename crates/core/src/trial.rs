// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The trial features outside the screens (4rtofl/Gasho.Epic#1016, docs/canary.md): Gasho Canary's are in
//! `trial/canary.rs`, and Gasho's, which has none of them, in `trial/stable.rs`. Only one of the two is built, by the
//! cargo feature `canary`; the rest of the app asks them, and never which app it is. The screens' are in
//! `ui/trial.rs`.

#[cfg(feature = "canary")]
mod canary;
#[cfg(feature = "canary")]
pub mod orchestration;
#[cfg(not(feature = "canary"))]
mod stable;
#[cfg(feature = "canary")]
pub mod update_together;

#[cfg(feature = "canary")]
pub use canary::*;
#[cfg(not(feature = "canary"))]
pub use stable::*;

#[cfg(all(feature = "canary", not(target_family = "wasm")))]
mod app_parts;
#[cfg(not(all(feature = "canary", not(target_family = "wasm"))))]
#[path = "trial/no_app_parts.rs"]
mod app_parts;

pub use app_parts::*;

#[cfg(feature = "canary")]
mod plugin_views;
#[cfg(not(feature = "canary"))]
#[path = "trial/no_plugin_views.rs"]
mod plugin_views;

pub use plugin_views::*;

/// direct-connect: gasho-daemon's direct way (4rtofl/Gasho.Epic#2164), in Gasho Canary where there are Unix sockets.
#[cfg(all(feature = "canary", unix))]
pub use crate::direct;
#[cfg(not(all(feature = "canary", unix)))]
#[path = "trial/no_direct.rs"]
pub mod direct;
