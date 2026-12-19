// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! On Windows, links assets/windows/gasho.rc into gasho-gpui.exe: the app icon (ID 1, which GPUI gives the window and
//! the taskbar) and the version Explorer shows, Cargo.toml's (scripts/release.ts apply writes the release's there).
//! Nothing on the other platforms.

use std::{env, fs, path::Path};

fn main() {
    // Run again only for these, not for every file of the package (cargo's default).
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let rc = root.join("assets/windows/gasho.rc");
    let icons = root.join("assets/icon");
    for changed in [&rc, &icons.join("gasho.ico")] {
        println!("cargo:rerun-if-changed={}", changed.display());
    }

    // FILEVERSION takes four numbers; the strings say the version as it is, with a pre-release if there is one.
    let version = |part: &str| env::var(format!("CARGO_PKG_VERSION{part}")).expect("cargo sets the version");
    let header = format!(
        "#define GASHO_VERSION_NUMBERS {},{},{},0\n#define GASHO_VERSION \"{}\"\n",
        version("_MAJOR"),
        version("_MINOR"),
        version("_PATCH"),
        version(""),
    );
    let out = env::var_os("OUT_DIR").expect("cargo sets OUT_DIR");
    let out = Path::new(&out);
    fs::write(out.join("gasho-version.h"), header).expect("write gasho-version.h");

    embed_resource::compile(
        &rc,
        embed_resource::ParamsIncludeDirs([icons.as_os_str(), out.as_os_str()]),
    )
    .manifest_required()
    .expect("link assets/windows/gasho.rc");
}
