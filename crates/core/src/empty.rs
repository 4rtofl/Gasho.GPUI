// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What Gasho's native app does apart from its screens: it knows nothing of GPUI (4rtofl/Gasho.Epic#1729).

/// Whether this crate is built as Gasho Canary's (the feature `canary`).
pub const CANARY: bool = cfg!(feature = "canary");

/// Whether this crate is built with Just Chat (the feature `just-chat`).
pub const JUST_CHAT: bool = cfg!(feature = "just-chat");

#[allow(unused_imports)]
use gpui::App;
