// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which of the two apps this build is (4rtofl/Gasho.Epic#1016, docs/canary.md): Gasho, the Stable app, by default, or
//! Gasho Canary, which has the trial features ([`crate::trial`]), with the cargo feature `canary`. Each has its own
//! name, ids, icon and settings, so that both can be installed side by side on one machine and run at once, connected
//! to the same gasho-hub.

#[cfg(not(feature = "canary"))]
mod this {
    /// The name the windows, the notifications and the desktop show.
    pub const NAME: &str = "Gasho";
    /// The windows' `app_id` on Linux (Wayland's, X11's `WM_CLASS`), and the name of the desktop entry and its icon.
    pub const APP_ID: &str = "gasho-gpui";
    /// The name of the package it comes in on Linux, for apt, dnf, pacman and Homebrew (scripts/app.ts).
    pub const PACKAGE: &str = "gasho";
    /// The bundle id on macOS, for the app bundle the release is to make (4rtofl/Gasho.Epic#1017), and the id Windows
    /// knows the app's notifications by (its AppUserModelID).
    pub const BUNDLE_ID: &str = "org.4rtofl.gasho-gpui";
    /// The id of the class Windows asks COM for as a notification is pressed in its notification center
    /// ([`crate::notify`]).
    pub const TOAST_ACTIVATOR: u128 = 0x939e9d7a_4ed2_4587_a0cd_b6ca23f1317a;
    /// The settings' file in `gasho` under the platform's folder of settings ([`crate::config::resolve_path`]).
    pub const CONFIG_FILE: &str = "gpui.json";
    /// The file of another app this one starts from, copied once, when it has none of its own: none.
    pub const INHERITS: Option<&str> = None;
    /// The app id of another app this one replaces where it is installed in its place: none.
    pub const REPLACES_APP_ID: Option<&str> = None;
    /// The newest release's `manifest.json` among those infra/install tells of ([`crate::self_update::feed`]): the
    /// Stable one, cut from Gasho Canary's (4rtofl/Gasho.Epic#1017).
    pub const LATEST: &str = "stable/latest.json";
    /// What the tag of a release has before its version.
    pub const RELEASE_TAG: &str = "gpui-stable-v";
    /// The page of this app's releases, where a newer one is got while its version is not known. The one GitHub marks
    /// as the latest is Gasho Canary's, so these are found by their tag: with the major version, since GitHub finds
    /// none by [`RELEASE_TAG`] alone.
    pub const RELEASES: &str = concat!(
        "https://github.com/4rtofl/Gasho.GPUI/releases?q=tag%3Agpui-stable-v",
        env!("CARGO_PKG_VERSION_MAJOR")
    );
    /// The picture for Linux, and for Windows' notifications: Noto Emoji's 🙏 cut to the hands, at 256 px (REUSE.toml
    /// says how).
    pub const LINUX_ICON: &[u8] = include_bytes!("../../../assets/icon/icon-256.png");
    /// The picture for the Dock: the same hands at about 80% of the side, in the margin Apple's icons keep.
    pub const MAC_ICON: &[u8] = include_bytes!("../../../assets/icon/icon-mac-256.png");
}

#[cfg(feature = "canary")]
mod this {
    pub const NAME: &str = "Gasho Canary";
    pub const APP_ID: &str = "gasho-gpui-canary";
    pub const PACKAGE: &str = "gasho-canary";
    pub const BUNDLE_ID: &str = "org.4rtofl.gasho-gpui-canary";
    pub const TOAST_ACTIVATOR: u128 = 0x9c3fc8ae_ebc6_4aca_b800_00956b71a743;
    pub const CONFIG_FILE: &str = "gpui-canary.json";
    /// Gasho's: someone who used Gasho goes on in Canary paired with the same gasho-hub, and with the same settings.
    pub const INHERITS: Option<&str> = Some("gpui.json");
    /// Gasho's: until 4rtofl/Gasho.Epic#1017 releases the two apps apart, the release is Canary, which comes in place of
    /// Gasho's executable ([`crate::app_icon::remove_replaced`]).
    pub const REPLACES_APP_ID: Option<&str> = Some("gasho-gpui");
    pub const LATEST: &str = "latest.json";
    pub const RELEASE_TAG: &str = "gpui-v";
    pub const RELEASES: &str = "https://github.com/4rtofl/Gasho.GPUI/releases/latest";
    /// Gasho's pictures with the hue turned half round, until Canary's own is drawn (REUSE.toml says how).
    pub const LINUX_ICON: &[u8] = include_bytes!("../../../assets/icon-canary/icon-256.png");
    pub const MAC_ICON: &[u8] = include_bytes!("../../../assets/icon-canary/icon-mac-256.png");
}

pub use this::*;
