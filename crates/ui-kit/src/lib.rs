// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What every screen looks like and moves with: gasho-web's colors, sizes and shadows, its fonts and icons, its moving
//! parts, its text field, its Markdown with the texts picked out with the mouse, the controls the keys come to and the
//! scrollbars it is drawn with, its dialogs, its lists picked from with the keys, its notices, and what a device used by
//! touch asks of them, over gasho-gpui-primitives. It knows nothing of gasho-hub nor of gasho-gpui-core, and is given
//! what it needs of them as values (4rtofl/Gasho.Epic#1876). gasho-gpui's screens re-export its modules
//! (src/ui/mod.rs).

pub mod anim;
pub mod confirm;
pub mod enter;
pub mod focus_ring;
pub mod fonts;
pub mod icons;
pub mod inline_notice;
pub mod input;
pub mod markdown_view;
pub mod md_input;
pub mod modal;
pub mod reading;
pub mod rich_text;
pub mod scrollbar;
pub mod selectable_list;
pub mod tab_stops;
pub mod text_picks;
pub mod texts;
pub mod theme;
pub mod toast;
pub mod tooltip;
pub mod touch;
#[cfg(all(target_os = "linux", any(test, feature = "test-support")))]
pub mod written;
