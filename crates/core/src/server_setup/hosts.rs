// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The machines this one has connected to over SSH: the Hosts of `~/.ssh/config` (and of the files it includes) whose key
//! is in a known_hosts, then the names in the person's known_hosts that no Host stands for. As Gasho.Installer lists
//! them (its `hosts.rs`).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ssh::{Ssh, Target};

/// Git's services, which are in many a known_hosts and run nothing of Gasho.
const GIT_HOSTS: [&str; 8] = [
    "github.com",
    "ssh.github.com",
    "gitlab.com",
    "bitbucket.org",
    "altssh.bitbucket.org",
    "codeberg.org",
    "ssh.dev.azure.com",
    "vs-ssh.visualstudio.com",
];

/// A name no Host is likely to match, to read what `Host *` gives every machine (the person's known_hosts).
const ANY_HOST: &str = "gasho-any-host";

/// How deep `Include`s are followed: ssh itself stops at 16.
const INCLUDE_DEPTH: usize = 8;

/// The port of SSH where none is told.
pub const PORT: u16 = 22;

/// What ssh connects to for a machine, and what it is called.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    /// What the person calls it, or its Host in the config: none, and it is called by its address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What ssh is given: a Host of the config, which may say more of how to reach it, or the address.
    pub ssh: String,
    pub user: String,
    pub host: String,
    pub port: u16,
    /// What it runs, as it told when it was connected to: "Ubuntu 24.04". Empty before.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub os: String,
    /// What gasho-hub knows its gasho-daemon as, where this app installed it: its page offers what ssh can do there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
}

impl Place {
    pub fn shown(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.host)
    }

    /// `user@host`, with the port where it is not 22.
    pub fn address(&self) -> String {
        let user = if self.user.is_empty() {
            String::new()
        } else {
            format!("{}@", self.user)
        };
        match (self.port, self.host.contains(':')) {
            (PORT, _) => format!("{user}{}", self.host),
            (port, true) => format!("{user}[{}]:{port}", self.host),
            (port, false) => format!("{user}{}:{port}", self.host),
        }
    }

    pub fn target(&self) -> Target {
        Target {
            name: self.ssh.clone(),
            user: Some(self.user.clone()).filter(|user| !user.is_empty()),
            port: Some(self.port),
        }
    }

    /// Whether both are the same machine's SSH server.
    pub fn is_at(&self, host: &str, port: u16) -> bool {
        self.host.eq_ignore_ascii_case(host) && self.port == port
    }

    fn of(name: &str, resolved: Resolved) -> Self {
        Self {
            name: (!resolved.host.eq_ignore_ascii_case(name)).then(|| name.to_owned()),
            ssh: name.to_owned(),
            user: resolved.user,
            host: resolved.host,
            port: resolved.port,
            os: String::new(),
            device: None,
        }
    }
}

/// What `ssh -G` says ssh would connect to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    pub user: String,
    pub host: String,
    pub port: u16,
    key_alias: Option<String>,
    user_known_hosts: Vec<PathBuf>,
    global_known_hosts: Vec<PathBuf>,
}

impl Resolved {
    /// The text of `ssh -G`: a key in lower case and its value on each line, the files with `~` already expanded.
    pub fn parse(text: &str) -> Self {
        let mut resolved = Self {
            port: PORT,
            ..Self::default()
        };
        let files = |value: &str| -> Vec<PathBuf> {
            (value.split_whitespace())
                .filter(|file| *file != "none")
                .map(PathBuf::from)
                .collect()
        };
        for (key, value) in text.lines().filter_map(|line| line.trim().split_once(' ')) {
            let value = value.trim();
            match key {
                "user" => value.clone_into(&mut resolved.user),
                "hostname" => value.clone_into(&mut resolved.host),
                "port" => resolved.port = value.parse().unwrap_or(PORT),
                "hostkeyalias" if value != "none" => resolved.key_alias = Some(value.to_owned()),
                "userknownhostsfile" => resolved.user_known_hosts = files(value),
                "globalknownhostsfile" => resolved.global_known_hosts = files(value),
                _ => {}
            }
        }
        resolved
    }

    /// The name its key is looked up by in a known_hosts: `[name]:port` for a port other than 22.
    fn known_name(&self) -> String {
        let name = self.key_alias.as_deref().unwrap_or(&self.host);
        match self.port {
            PORT => name.to_owned(),
            port => format!("[{name}]:{port}"),
        }
    }

    fn is_known(&self, ssh: &Ssh) -> bool {
        let name = self.known_name();
        (self.user_known_hosts.iter())
            .chain(&self.global_known_hosts)
            .any(|file| ssh.is_known(&name, file))
    }
}

/// The keyword (in lower case) and the arguments of a line of ssh's config: `Key value` or `Key=value`.
fn config_line(line: &str) -> Option<(String, Vec<&str>)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (key, rest) = line.split_at(line.find(|c: char| c.is_whitespace() || c == '=').unwrap_or(line.len()));
    let rest = rest.trim_start();
    let words = (rest.strip_prefix('=').unwrap_or(rest).split_whitespace())
        .map(|word| word.trim_matches('"'))
        .filter(|word| !word.is_empty())
        .collect();
    Some((key.to_ascii_lowercase(), words))
}

/// Whether `name` matches `pattern`, with `*` and `?` as ssh's `Include` takes them.
fn matches(pattern: &[char], name: &[char]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some((&'*', rest)) => (0..=name.len()).any(|at| matches(rest, &name[at..])),
        Some((&'?', rest)) => !name.is_empty() && matches(rest, &name[1..]),
        Some((c, rest)) => name.first() == Some(c) && matches(rest, &name[1..]),
    }
}

/// The files an `Include` of the person's config names: a relative path is in `~/.ssh`, and `*` and `?` in the last part
/// of the path match the files of its folder.
fn included(pattern: &str, home: &Path) -> Vec<PathBuf> {
    let path = match pattern.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => home.join(".ssh").join(pattern),
    };
    let (Some(last), Some(dir)) = (path.file_name().and_then(|name| name.to_str()), path.parent()) else {
        return Vec::new();
    };
    if !last.contains(['*', '?']) {
        return vec![path];
    }
    let last: Vec<char> = last.chars().collect();
    let mut files: Vec<PathBuf> = (fs::read_dir(dir).into_iter().flatten().flatten())
        .filter(|entry| {
            let name: Vec<char> = entry.file_name().to_string_lossy().chars().collect();
            matches(&last, &name)
        })
        .map(|entry| entry.path())
        .collect();
    files.sort();
    files
}

/// The Hosts of `config` that each name one machine: patterns and negations are left out.
fn config_hosts(config: &Path, home: &Path, depth: usize, hosts: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string(config) else {
        return;
    };
    for (key, words) in text.lines().filter_map(config_line) {
        match key.as_str() {
            "host" => {
                for name in words {
                    if !name.contains(['*', '?', '!']) && !hosts.iter().any(|host| host == name) {
                        hosts.push(name.to_owned());
                    }
                }
            }
            "include" if depth < INCLUDE_DEPTH => {
                for file in words.into_iter().flat_map(|pattern| included(pattern, home)) {
                    config_hosts(&file, home, depth + 1, hosts);
                }
            }
            _ => {}
        }
    }
}

/// The hosts of a known_hosts' text, each with its port: the first name of each line (ssh writes a host's name before its
/// address). Hashed names, patterns, negations, and the lines of `@cert-authority` and `@revoked` are left out.
fn known_hosts(text: &str) -> Vec<(String, u16)> {
    let mut hosts = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with(['#', '@', '|']) {
            continue;
        }
        let first = (line.split_whitespace().next()).and_then(|names| names.split(',').next());
        let Some(first) = first.filter(|name| !name.contains(['*', '?', '!'])) else {
            continue;
        };
        let host = match first.strip_prefix('[').and_then(|rest| rest.split_once("]:")) {
            Some((host, port)) => (host.to_owned(), port.parse().unwrap_or(PORT)),
            None => (first.to_owned(), PORT),
        };
        if !hosts.contains(&host) {
            hosts.push(host);
        }
    }
    hosts
}

/// Adds `place` unless one listed is the same machine, or it is one of Git's services.
fn push_new(found: &mut Vec<Place>, place: Place) {
    let git = |host: &str| GIT_HOSTS.iter().any(|git| git.eq_ignore_ascii_case(host));
    if !git(&place.ssh) && !git(&place.host) && !found.iter().any(|p| p.is_at(&place.host, place.port)) {
        found.push(place);
    }
}

/// The machines ssh has connected to, with `home` the person's home folder. It runs `ssh -G` (which connects to nothing)
/// for each.
pub fn known(ssh: &Ssh, home: &Path) -> Vec<Place> {
    let config = (ssh.config.clone()).unwrap_or_else(|| home.join(".ssh").join("config"));
    let mut names = Vec::new();
    config_hosts(&config, home, 0, &mut names);
    let mut found = Vec::new();
    let target = |name: &str, port: Option<u16>| Target {
        name: name.to_owned(),
        user: None,
        port,
    };
    for name in &names {
        if let Some(resolved) = ssh.resolve(&target(name, None)).filter(|r| r.is_known(ssh)) {
            push_new(&mut found, Place::of(name, resolved));
        }
    }
    let files = (ssh.resolve(&target(ANY_HOST, None))).map_or_else(Vec::new, |any| any.user_known_hosts);
    for (host, port) in files
        .iter()
        .flat_map(|file| known_hosts(&fs::read_to_string(file).unwrap_or_default()))
    {
        // Told apart from a Host of that name, whose port it may not be.
        if found.iter().any(|place| place.is_at(&host, port)) {
            continue;
        }
        if let Some(resolved) = ssh.resolve(&target(&host, (port != PORT).then_some(port))) {
            push_new(&mut found, Place::of(&host, resolved));
        }
    }
    found
}

/// The machine written in 「マシンを追加」, with what ssh's config says of it where the person did not.
pub fn written(ssh: &Ssh, new: &super::machines::Written) -> Place {
    let target = Target {
        name: new.host.clone(),
        user: new.user.clone(),
        port: new.port,
    };
    let resolved = ssh.resolve(&target).unwrap_or_default();
    let or = |said: &str, other: &str| {
        if said.is_empty() {
            other.to_owned()
        } else {
            said.to_owned()
        }
    };
    Place {
        name: Some(new.name.clone()),
        ssh: new.host.clone(),
        user: new.user.clone().unwrap_or(resolved.user),
        host: or(&resolved.host, &new.host),
        port: new
            .port
            .unwrap_or(if resolved.port == 0 { PORT } else { resolved.port }),
        os: String::new(),
        device: None,
    }
}

/// The person's home folder.
pub fn home() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    var("HOME").or_else(|| var("USERPROFILE")).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hosts_of_a_config_that_each_name_one_machine_are_read() {
        let line = config_line("  Host build *.lan !old \"mac studio\"").unwrap();
        assert_eq!(
            line,
            ("host".to_owned(), vec!["build", "*.lan", "!old", "mac", "studio"])
        );
        assert_eq!(config_line("Port=2222"), Some(("port".to_owned(), vec!["2222"])));
        assert_eq!(config_line("# Host no"), None);
    }

    #[test]
    fn the_names_of_a_known_hosts_are_read_but_for_hashed_ones_and_patterns() {
        let text = "build,192.168.1.20 ssh-ed25519 AAAA\n[nas]:2222 ssh-ed25519 AAAA\n|1|x|y ssh-ed25519 AAAA\n\
                    @revoked old ssh-rsa AAAA\n*.lan ssh-rsa AAAA\nbuild ssh-rsa AAAA\n";
        assert_eq!(known_hosts(text), [("build".to_owned(), 22), ("nas".to_owned(), 2222)]);
    }
}
