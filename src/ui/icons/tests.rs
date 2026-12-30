// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use super::*;

#[test]
fn every_operation_has_its_icon_here() {
    use gasho_gpui::dashboard::{OPERATION_ICONS, SCREEN_OPERATION_ICONS, SCREEN_OPERATIONS_ICON};
    let missing: Vec<_> = OPERATION_ICONS
        .iter()
        .chain(SCREEN_OPERATION_ICONS)
        .map(|(_, icon)| *icon)
        .chain([SCREEN_OPERATIONS_ICON, "chevron-right", "chevron-down"])
        .filter(|name| !ICONS.iter().any(|(n, _)| n == name))
        .collect();
    assert!(missing.is_empty(), "icons of operations missing here: {missing:?}");
}
