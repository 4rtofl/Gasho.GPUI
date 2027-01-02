// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a plugin does by a session since plugin API 2.2 (4rtofl/Gasho.GPUI#861): ends the shell of a terminal its views
//! show (`end-terminal`), and sends a message (`send-input`). The person is told by a notice when it fails; the plugin
//! does not hear of it.

use std::collections::HashSet;

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::SessionRef;
use gasho_gpui::plugin_views::Tone;
use gasho_gpui::state::{ClientToHub, HubToClient, not_connected, result_lost};
use gpui::Context;

use super::super::plugin_tree_view::{may_not_send, talkable};
use super::super::{Link, Root};

/// The messages sent, by their requests, that are not answered yet.
#[derive(Default)]
pub(super) struct Sent(HashSet<String>);

impl Root {
    /// Ends the shell in the folder of the session `of` that a terminal of `plugin`'s views shows.
    pub(super) fn end_plugin_terminal(&mut self, plugin: &str, of: &SessionRef, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let open = (live.plugin_views.all())
            .map(|view| view.read(cx))
            .filter(|view| view.key.plugin == plugin)
            .find_map(|view| {
                let shells = view.kept.shells.borrow();
                let shell = shells.values().find(|shell| shell.session == *of)?;
                shell.panel.read(cx).id(cx).map(str::to_owned)
            });
        let Some(terminal) = open else {
            self.plugin_notice_of(i18n::text("plugins-view-no-terminal").into(), Tone::Error, cx);
            return;
        };
        if self.send_terminal(&ClientToHub::TerminalEnd { terminal }).is_err() {
            self.plugin_notice_of(not_connected().into(), Tone::Error, cx);
        }
    }

    /// Sends `text` to the session `of` for `plugin`, where it may.
    pub(super) fn send_plugin_input(&mut self, plugin: &str, of: SessionRef, text: String, cx: &mut Context<Self>) {
        let request_id = format!("plugin-{}", self.request_id());
        let gassho = crate::ui::trial::gassho_mode(self);
        let Some(live) = self.live_mut() else { return };
        let gassho_mode = live.gassho_mode_for(&of.machine, &of.session_id, gassho);
        let refused = match (may_not_send(live, plugin), talkable(live, &of)) {
            (Some(why), _) | (None, Err(why)) => Some(why),
            (None, Ok((machine, _))) if !machine.connected => Some(i18n::text("common-working-server-offline").into()),
            _ if !matches!(live.link, Link::Online) => Some(not_connected().into()),
            _ => None,
        };
        let refused = refused.or_else(|| {
            let message = ClientToHub::SessionInput {
                request_id: request_id.clone(),
                machine: of.machine,
                session_id: of.session_id,
                text,
                model: None,
                effort: None,
                ultracode: None,
                fast: None,
                plan: None,
                goal: None,
                orchestration: None,
                simplify: None,
                gassho_mode,
                agent_model: None,
                agent_effort: None,
                files: None,
                via: Some(plugin.to_owned()),
            };
            live.send(&message).err().map(|error| error.to_string())
        });
        match refused {
            Some(why) => self.plugin_notice_of(why, Tone::Error, cx),
            None => {
                live.plugin_views.sent.0.insert(request_id);
            }
        }
    }

    /// Takes the answer to a message a plugin sent: whether it was one.
    pub(super) fn plugin_input_said(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        let HubToClient::CommandResult { request_id, result, .. } = message else {
            return false;
        };
        let Some(live) = self.live_mut() else { return false };
        if !live.plugin_views.sent.0.remove(request_id) {
            return false;
        }
        if !result.ok {
            let why = result
                .error
                .clone()
                .unwrap_or_else(|| i18n::text("app-not-sent").into());
            self.plugin_notice_of(why, Tone::Error, cx);
        } else if let Some(warning) = &result.warning {
            self.plugin_notice_of(warning.clone(), Tone::Warning, cx);
        }
        true
    }

    /// The connection to gasho-hub ended: no answer comes to what was sent, which may have reached the session.
    pub(super) fn plugin_inputs_lost(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        for _ in std::mem::take(&mut live.plugin_views.sent.0) {
            self.plugin_notice_of(result_lost().into(), Tone::Error, cx);
        }
    }
}
