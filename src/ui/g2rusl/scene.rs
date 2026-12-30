// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A card's solids: in words, until 4rtofl/Gasho.GPUI#788 draws them here.

use g2rusl::tree::NodeId;
use gpui::AnyElement;

use super::parts::Ui;

pub(super) fn scene(ui: &Ui, id: NodeId) -> AnyElement {
    ui.in_words(id)
}
