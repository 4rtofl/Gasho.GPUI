// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::borrow::Cow;

use gasho_gpui_just_chat::JustChat;

use crate::i18n;
use crate::plugin::{PluginDaemonState, PluginInfo, installed_builtin};
use crate::state::{MachineInfo, SessionProfile};

/// Whether this working server can serve Just Chat, with a reason to show when it cannot.
pub fn chat_availability<'a>(plugins: &'a [PluginInfo], machine: &MachineInfo) -> Result<(), Cow<'a, str>> {
    let plugin = installed_builtin(plugins, JustChat::ID, JustChat::API)?;
    if !machine.connected {
        return Err(i18n::text("common-working-server-offline"));
    }
    if !machine.profiles.contains(&SessionProfile::Chat) {
        return Err(i18n::text("chat-daemon-cannot"));
    }
    let daemon = plugin.daemon.get(&machine.id);
    if daemon.is_some_and(|daemon| daemon.state == PluginDaemonState::Running) {
        return Ok(());
    }
    let error = daemon.and_then(|daemon| daemon.error.as_deref());
    Err(error.map_or_else(|| i18n::text("chat-part-stopped"), Cow::Borrowed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{DaemonState, PluginManifest};

    fn machine() -> MachineInfo {
        MachineInfo {
            id: "server".into(),
            connected: true,
            profiles: vec![SessionProfile::Chat],
            ..MachineInfo::default()
        }
    }

    fn just_chat(state: PluginDaemonState) -> PluginInfo {
        PluginInfo {
            id: "just-chat".into(),
            enabled: true,
            manifest: PluginManifest {
                api: "1.30".into(),
                ..PluginManifest::default()
            },
            daemon: [(
                machine().id,
                DaemonState {
                    state,
                    error: None,
                    wasm: false,
                },
            )]
            .into(),
            ..PluginInfo::default()
        }
    }

    #[test]
    fn another_plugin_does_not_make_just_chat_available() {
        let mut plugin = just_chat(PluginDaemonState::Running);
        plugin.id = "another-plugin".into();
        assert_eq!(
            chat_availability(&[plugin], &machine()),
            Err("プラグインがインストールされていません。".into())
        );
    }

    #[test]
    fn disabled_just_chat_is_unavailable() {
        let mut plugin = just_chat(PluginDaemonState::Running);
        plugin.enabled = false;
        assert_eq!(
            chat_availability(&[plugin], &machine()),
            Err("プラグインが無効です。".into())
        );
    }

    #[test]
    fn unsupported_api_makes_just_chat_unavailable() {
        let mut plugin = just_chat(PluginDaemonState::Running);
        plugin.manifest.api = "1.24".into();
        assert_eq!(
            chat_availability(&[plugin], &machine()),
            Err("このバージョンのプラグイン API に対応していません。".into())
        );
    }

    #[test]
    fn just_chat_requires_its_daemon_part_to_be_running_on_this_server() {
        for state in [
            PluginDaemonState::Stopped,
            PluginDaemonState::Off,
            PluginDaemonState::Old,
            PluginDaemonState::Failed,
            PluginDaemonState::Offline,
            PluginDaemonState::Unknown,
        ] {
            assert_eq!(
                chat_availability(&[just_chat(state)], &machine()),
                Err("Just Chat の daemon の部分が動いていません。".into())
            );
        }
        let mut other = machine();
        other.id = "another-server".into();
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &other),
            Err("Just Chat の daemon の部分が動いていません。".into())
        );
    }

    #[test]
    fn offline_server_is_unavailable_even_if_its_last_daemon_state_was_running() {
        let mut machine = machine();
        machine.connected = false;
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &machine),
            Err("working server がオフラインです。".into())
        );
    }

    #[test]
    fn server_must_advertise_the_chat_profile() {
        let mut machine = machine();
        machine.profiles.clear();
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &machine),
            Err("この gasho-daemon はチャットを起動できません。".into())
        );
    }

    #[test]
    fn enabled_just_chat_with_supported_api_and_running_daemon_is_available() {
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &machine()),
            Ok(())
        );
    }
}
