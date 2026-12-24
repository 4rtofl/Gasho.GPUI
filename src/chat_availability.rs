// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_just_chat::JustChat;

use crate::plugin::{PluginDaemonState, PluginInfo, installed_builtin};
use crate::state::{MachineInfo, SessionProfile};

/// Whether this working server can serve Just Chat, with a reason to show when it cannot.
pub fn chat_availability<'a>(plugins: &'a [PluginInfo], machine: &MachineInfo) -> Result<(), &'a str> {
    let plugin = installed_builtin(plugins, JustChat::ID, JustChat::API)?;
    if !machine.connected {
        return Err("working server がオフラインです。");
    }
    if !machine.profiles.contains(&SessionProfile::Chat) {
        return Err("この gasho-daemon はチャットを起動できません。");
    }
    const DAEMON_NOT_RUNNING: &str = "Just Chat の daemon の部分が動いていません。";
    match plugin.daemon.get(&machine.id) {
        Some(daemon) if daemon.state == PluginDaemonState::Running => Ok(()),
        Some(daemon) => Err(daemon.error.as_deref().unwrap_or(DAEMON_NOT_RUNNING)),
        None => Err(DAEMON_NOT_RUNNING),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{DaemonState, OLD_MAKE_NOTE, PluginManifest};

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
            Err("プラグインがインストールされていません。")
        );
    }

    #[test]
    fn disabled_just_chat_is_unavailable() {
        let mut plugin = just_chat(PluginDaemonState::Running);
        plugin.enabled = false;
        assert_eq!(chat_availability(&[plugin], &machine()), Err("プラグインが無効です。"));
    }

    #[test]
    fn unsupported_api_makes_just_chat_unavailable() {
        let mut plugin = just_chat(PluginDaemonState::Running);
        plugin.manifest.api = "1.24".into();
        assert_eq!(
            chat_availability(&[plugin], &machine()),
            Err("このバージョンのプラグイン API に対応していません。")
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
                Err("Just Chat の daemon の部分が動いていません。")
            );
        }
        let mut other = machine();
        other.id = "another-server".into();
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &other),
            Err("Just Chat の daemon の部分が動いていません。")
        );
    }

    #[test]
    fn offline_server_is_unavailable_even_if_its_last_daemon_state_was_running() {
        let mut machine = machine();
        machine.connected = false;
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &machine),
            Err("working server がオフラインです。")
        );
    }

    #[test]
    fn server_must_advertise_the_chat_profile() {
        let mut machine = machine();
        machine.profiles.clear();
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &machine),
            Err("この gasho-daemon はチャットを起動できません。")
        );
    }

    #[test]
    fn enabled_just_chat_with_supported_api_and_running_daemon_is_available() {
        assert_eq!(
            chat_availability(&[just_chat(PluginDaemonState::Running)], &machine()),
            Ok(())
        );
    }

    /// 4rtofl/Gasho.GPUI#866 (4): Just Chat works by its component, for either plugin API.
    #[test]
    fn just_chat_of_a_component_is_available_for_either_plugin_api() {
        for api in ["1.30", "2.2"] {
            let mut plugin = just_chat(PluginDaemonState::Running);
            plugin.manifest = serde_json::from_value(serde_json::json!({"version": "1.4.0", "api": api,
                "wasm": {"api": "2.2", "daemon": "daemon.wasm", "hub": "hub.wasm",
                    "contributes": {"page": [{"id": "chat", "label": "Chat"}]}}}))
            .unwrap();
            assert_eq!(chat_availability(&[plugin], &machine()), Ok(()), "{api}");
        }
    }

    /// 4rtofl/Gasho.GPUI#866 (6): Just Chat of the old make goes on with a gasho-hub that runs it still, by its plugin
    /// API as before; (1) where gasho-hub stopped it, it is to be updated, which is no matter of its plugin API.
    #[test]
    fn just_chat_of_the_old_make_goes_on_until_gasho_hub_stops_it() {
        let old = |api: &str| {
            let mut plugin = just_chat(PluginDaemonState::Running);
            plugin.manifest = serde_json::from_value(serde_json::json!({"version": "1.3.0", "api": api,
                "web": {"js": "web.js"}, "daemon": {"js": "daemon.js"},
                "wasm": {"api": "2.0", "daemon": "daemon.wasm"}}))
            .unwrap();
            plugin
        };
        assert_eq!(chat_availability(&[old("1.30")], &machine()), Ok(()));
        assert_eq!(
            chat_availability(&[old("1.24")], &machine()),
            Err("このバージョンのプラグイン API に対応していません。")
        );
        for api in ["1.24", "1.30"] {
            let mut plugin = just_chat(PluginDaemonState::Running);
            plugin.manifest = PluginManifest {
                api: api.into(),
                ..PluginManifest::default()
            };
            plugin.daemon.clear();
            plugin.error = Some(OLD_MAKE_NOTE.into());
            assert_eq!(chat_availability(&[plugin], &machine()), Err(OLD_MAKE_NOTE), "{api}");
        }
    }
}
