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

/// Opens a file of the conversation as its chip is pressed.
pub(super) type OpenFile = Box<dyn Fn(&mut super::Root, &mut gpui::Context<super::Root>)>;

#[cfg(all(test, target_os = "linux"))]
mod tests;
