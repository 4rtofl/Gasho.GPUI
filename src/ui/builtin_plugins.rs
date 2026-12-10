use gasho_gpui::plugin::{PluginInfo, installed_builtin};

use super::Route;

pub(super) trait Plugin {
    fn id(&self) -> &'static str;
    fn api(&self) -> &'static str;
    fn route(&self) -> Route;
}

impl dyn Plugin {
    pub(super) fn installed<'a>(&self, infos: &'a [PluginInfo]) -> Option<&'a PluginInfo> {
        installed_builtin(infos, self.id(), self.api()).ok()
    }
}

impl Plugin for gasho_gpui_just_chat::JustChat {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn api(&self) -> &'static str {
        Self::API
    }

    fn route(&self) -> Route {
        Route::JustChat
    }
}

pub(super) const JUST_CHAT: &dyn Plugin = &gasho_gpui_just_chat::JustChat;

pub(super) const REGISTERED: &[&dyn Plugin] = &[JUST_CHAT];
