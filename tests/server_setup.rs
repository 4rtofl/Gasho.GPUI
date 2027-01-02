// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's own app, started by `ssh` to ask what it asks (4rtofl/Gasho.GPUI#1236): it answers on its standard
//! output with what the app that runs `ssh` says, and opens no window. The `ssh` is made up here.

#![cfg(all(feature = "canary", unix))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use gasho_gpui::server_setup::ssh::{Answer, Ask, Password, Ssh, Target};
use gasho_gpui_test_support::temp_dir;

const SECRET: &str = "made-up-for-the-test";

const SSH: &str = r#"#!/usr/bin/env bash
while [ "$1" != -- ]; do shift; done
shift 2
answer=$("$SSH_ASKPASS" "dev@build's password: ") || answer=
if [ "$answer" != made-up-for-the-test ]; then
  echo "dev@build: Permission denied (publickey,password)." >&2; exit 255
fi
exec "$@"
"#;

#[test]
fn the_app_gives_ssh_the_password_the_person_wrote() {
    let dir = temp_dir("askpass");
    let program = dir.join("ssh");
    fs::write(&program, SSH).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let mut ssh = Ssh::new(PathBuf::from(env!("CARGO_BIN_EXE_gasho-gpui")));
    ssh.program = program;
    let build = Target {
        name: "build".into(),
        user: None,
        port: None,
    };
    let mut asked = 0;
    let os = ssh.connect(&build, |ask| {
        asked += 1;
        assert!(matches!(ask, Ask::Password { again: false }), "{ask:?}");
        Answer::Password(Password::new(SECRET))
    });
    assert!(os.is_ok(), "{os:?}");
    assert_eq!(asked, 1);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_app_started_so_with_nobody_to_ask_gives_no_answer() {
    let out = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"))
        .arg("dev@build's password: ")
        .env("GASHO_SSH_ASKPASS", "1 none")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
}
