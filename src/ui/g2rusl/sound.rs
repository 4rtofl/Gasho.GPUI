// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A card's sounds: in words, until 4rtofl/Gasho.GPUI#787 plays them. What plays them is to be apart from the parts
//! drawn here: a sound goes on by the card's values (`Card::tree`), not by the drawing of its button.

use g2rusl::tree::NodeId;
use gpui::AnyElement;

use super::parts::Ui;

pub(super) fn sound(ui: &Ui, id: NodeId) -> AnyElement {
    ui.in_words(id)
}
