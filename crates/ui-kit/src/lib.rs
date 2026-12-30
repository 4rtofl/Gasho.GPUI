// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What every screen looks like and moves with: gasho-web's colors, sizes and shadows, its fonts and icons, and its
//! moving parts, over gasho-gpui-primitives. It knows nothing of gasho-hub nor of gasho-gpui-core, and is given what it
//! needs of them as values (4rtofl/Gasho.Epic#1876). gasho-gpui's screens re-export its modules (src/ui/mod.rs).

pub mod anim;
pub mod fonts;
pub mod icons;
pub mod reading;
pub mod theme;
