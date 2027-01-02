// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where this app's releases are told of, and what is told: `manifest.json` of the newest release (scripts/pack.ts),
//! which infra/install answers. It comes from outside, so what has not its form is no release at all; but of the archives,
//! only this app's own is looked at: a later release may have others, of kinds this version does not know
//! (docs/self-update.md).

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;
use serde_json::Value;

use crate::edition;

/// The Worker of infra/install, which has the releases of both apps.
pub const OFFICIAL: &str = "https://gasho.4rtofl.org/gpui";

/// The most an archive may weigh: some ten times what one does.
const MAX_ARCHIVE: u64 = 1 << 30;

/// A version `x.y.z` of plain numbers, as scripts/release.ts makes them. Nothing else is one, unlike what
/// [`crate::bulk_update::version_key`] reads as zeros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

impl Version {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let mut number = || {
            let part = parts.next()?;
            let plain = (1..=9).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
            (plain && (part == "0" || !part.starts_with('0'))).then(|| part.parse().ok())?
        };
        let version = Self([number()?, number()?, number()?]);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [x, y, z] = self.0;
        write!(f, "{x}.{y}.{z}")
    }
}

/// An archive of a release, as `manifest.json` says it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Archive {
    pub file: String,
    pub sha256: String,
    pub size: u64,
}

impl Archive {
    /// Whether it can be one: a plain name of an archive, a SHA-256 and a size within reason.
    fn well_formed(&self) -> bool {
        let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_');
        self.file.bytes().all(plain)
            && !self.file.starts_with('.')
            && [".zip", ".tar.gz", ".AppImage", ".msi"]
                .iter()
                .any(|kind| self.file.ends_with(kind))
            && self.sha256.len() == 64
            && self.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            && (1..=MAX_ARCHIVE).contains(&self.size)
    }
}

/// A release told of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    /// As they came: only the one asked for is read ([`Self::archive`]).
    archives: BTreeMap<String, Value>,
}

/// What a release says of an archive has not its form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed;

impl Release {
    /// What `manifest.json` says. `None` when it has not its form, whatever its archives are.
    pub fn read(text: &str) -> Option<Self> {
        #[derive(Deserialize)]
        struct Manifest {
            version: String,
            platforms: BTreeMap<String, Value>,
        }
        let manifest: Manifest = serde_json::from_str(text).ok()?;
        Some(Self {
            version: Version::parse(&manifest.version)?,
            archives: manifest.platforms,
        })
    }

    /// The archive for `platform`, as `manifest.json` names them (`linux-x64`, `darwin-arm64-app`), if the release has
    /// one.
    pub fn archive(&self, platform: &str) -> Result<Option<Archive>, Malformed> {
        let Some(told) = self.archives.get(platform) else {
            return Ok(None);
        };
        Archive::deserialize(told)
            .ok()
            .filter(Archive::well_formed)
            // Windows Installer's are for what it installed, and nothing else is.
            .filter(|archive| archive.file.ends_with(".msi") == platform.ends_with("-msi"))
            .map(Some)
            .ok_or(Malformed)
    }
}

/// Where the releases of this app, Gasho or Gasho Canary, are told of. It never asks for the other's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feed {
    base: String,
}

impl Feed {
    /// This build's. `GASHO_GPUI_UPDATES`, as the app is built, says it: `release` for one that is released
    /// (scripts/native.ts), or a URL in place of [`OFFICIAL`], to try the updates (build.yml). Without it, as `cargo run`
    /// builds the app, there is none: its version says nothing, being older than every release.
    pub fn of_this_build() -> Option<Self> {
        Self::named(option_env!("GASHO_GPUI_UPDATES"))
    }

    /// The feed `GASHO_GPUI_UPDATES` names.
    pub fn named(updates: Option<&str>) -> Option<Self> {
        match updates.map(str::trim) {
            None | Some("") => None,
            Some("release") => Some(Self::at(OFFICIAL)),
            Some(base) => Some(Self::at(base)),
        }
    }

    pub fn at(base: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_owned(),
        }
    }

    /// Whether everything is asked for over HTTPS alone, redirects too: always, but for a server of a trial.
    pub fn https_only(&self) -> bool {
        !self.base.starts_with("http://127.0.0.1:")
    }

    /// The newest release's `manifest.json`: Gasho's or Gasho Canary's ([`edition::LATEST`]).
    pub fn latest(&self) -> String {
        format!("{}/{}", self.base, edition::LATEST)
    }

    /// The version the repositories of the package managers have, in the form of a `manifest.json` (scripts/repository.ts):
    /// a release is in them up to a day later.
    pub fn packaged(&self) -> String {
        format!("{}/packages/{}.json", self.base, edition::PACKAGE)
    }

    pub fn archive(&self, version: Version, archive: &Archive) -> String {
        format!("{}/{version}/{}", self.base, archive.file)
    }
}

/// The page of a release of this app, where a person gets it by hand.
pub fn page(version: Version) -> String {
    format!(
        "https://github.com/4rtofl/Gasho.GPUI/releases/tag/{}{version}",
        edition::RELEASE_TAG
    )
}
