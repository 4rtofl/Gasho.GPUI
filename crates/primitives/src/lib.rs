// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the parts of the screens are built on, below everything else of the app: it knows nothing of gasho-hub nor of
//! gasho-gpui-core (4rtofl/Gasho.Epic#1867). gasho-gpui re-exports its modules (src/gasho_gpui.rs).

pub mod md_looks;
pub mod motion;
pub mod text_edit;
