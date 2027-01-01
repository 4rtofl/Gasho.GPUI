// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use super::*;

// gasho-web's `Composer`: `unapplied`'s "fast" drops only the Fast picked, and what the session runs with is no
// longer picked.
#[test]
fn fast_that_was_not_switched_or_that_the_session_uses_is_no_longer_picked() {
    let sent = Picks {
        ultracode: Some(true),
        fast: Some(true),
        ..Picks::default()
    };
    let mut picks = sent.clone();
    picks.unapplied(&sent, &["fast".into()]);
    assert_eq!((picks.ultracode, picks.fast), (Some(true), None));
    let mut picks = sent.clone();
    picks.unapplied(&sent, &["ultracode".into()]);
    assert_eq!((picks.ultracode, picks.fast), (None, Some(true)));
    // Picked again since: it stays.
    let mut picks = Picks {
        fast: Some(false),
        ..sent.clone()
    };
    picks.unapplied(&sent, &["fast".into()]);
    assert_eq!(picks.fast, Some(false));

    let machine = MachineInfo::default();
    let session = SessionInfo {
        fast: true,
        ..SessionInfo::default()
    };
    let mut picks = sent.clone();
    picks.settle(&machine, &session, None);
    assert_eq!((picks.ultracode, picks.fast), (Some(true), None));
}

// 4rtofl/Gasho.GPUI#769's 2: the model picked is no longer picked once the session runs on its default, which
// stands for that model.
#[test]
fn the_model_the_default_stands_for_is_no_longer_picked_once_the_session_runs_on_its_default() {
    let machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m1", "name": "box", "connected": true,
        "models": [{"id": "default", "name": "Opus 5.5"}, {"id": "opus", "name": "Opus 5.5"},
                   {"id": "sonnet", "name": "Sonnet 5.5"}]
    }))
    .expect("a machine");
    let session = SessionInfo {
        model: Some("Opus 5.5 (default)".into()),
        ..SessionInfo::default()
    };
    for (picked, stays) in [("opus", false), ("default", false), ("sonnet", true)] {
        let mut picks = Picks {
            model: Some(picked.into()),
            ..Picks::default()
        };
        picks.settle(&machine, &session, None);
        assert_eq!(picks.model.is_some(), stays, "{picked}");
    }
}
