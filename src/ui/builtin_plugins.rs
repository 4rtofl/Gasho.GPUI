use gasho_gpui::plugin::PluginInfo;

use super::Route;

pub(super) trait Plugin {
    fn id(&self) -> &'static str;
    fn api(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn route(&self) -> Route;
}

impl dyn Plugin {
    pub(super) fn installed<'a>(&self, infos: &'a [PluginInfo]) -> Option<&'a PluginInfo> {
        infos.iter().find(|info| {
            info.id == self.id() && info.manifest.api == self.api() && info.enabled && info.error.is_none()
        })
    }
}

#[cfg(feature = "just-chat")]
impl Plugin for gasho_gpui_just_chat::JustChat {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn api(&self) -> &'static str {
        Self::API
    }

    fn title(&self) -> &'static str {
        "Just Chat"
    }

    fn route(&self) -> Route {
        Route::JustChat
    }
}

#[cfg(feature = "just-chat")]
pub(super) const JUST_CHAT: &dyn Plugin = &gasho_gpui_just_chat::JustChat;

pub(super) const REGISTERED: &[&dyn Plugin] = &[
    #[cfg(feature = "just-chat")]
    JUST_CHAT,
];
