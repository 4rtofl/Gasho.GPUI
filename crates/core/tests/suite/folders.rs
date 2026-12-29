// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::folders::{
    PickedRepo, PlaceChoice, PlaceWhy, child_path, clone_path, clone_problem, daemon_at_least, folder_choices,
    folder_name_problem, place_choices, repo_folder_name, repo_problem, typed_repo,
};

#[test]
fn a_new_folder_takes_one_plain_name() {
    assert_eq!(folder_name_problem("my-work"), None);
    assert!(folder_name_problem("").is_some());
    assert!(folder_name_problem(" a").is_some());
    assert!(folder_name_problem("..").is_some());
    assert!(folder_name_problem("a/b").is_some());
    assert!(folder_name_problem("a\nb").is_some());
    assert!(folder_name_problem("-rf").is_some());
    assert!(folder_name_problem(&"あ".repeat(86)).is_some());
}

#[test]
fn a_clone_takes_owner_and_name_or_a_url() {
    for ok in [
        "web",
        "owner/web",
        "github.com/owner/web",
        "https://github.com/owner/web",
        "https://github.com/owner/web/",
        "git@github.com:owner/web.git",
        "ssh://git@github.com/owner/web",
    ] {
        assert_eq!(repo_problem(ok), None, "{ok}");
    }
    for wrong in [
        "",
        "-x",
        "a/b/c/d",
        "owner/../web",
        "http://github.com/owner/web",
        "owner web",
    ] {
        assert!(repo_problem(wrong).is_some(), "{wrong}");
    }
}

#[test]
fn a_clone_goes_into_the_repository_name_unless_named() {
    assert_eq!(repo_folder_name("owner/web.git").as_deref(), Some("web"));
    assert_eq!(
        repo_folder_name("https://github.com/owner/web/").as_deref(),
        Some("web")
    );
    assert_eq!(
        repo_folder_name("git@github.com:owner/site.GIT").as_deref(),
        Some("site")
    );
    assert_eq!(child_path("/home/a/", "web"), "/home/a/web");
    assert_eq!(clone_path("/home/a", "owner/web", "").as_deref(), Some("/home/a/web"));
    assert_eq!(
        clone_path("/home/a", "owner/web", "site").as_deref(),
        Some("/home/a/site")
    );
    assert_eq!(clone_path("home/a", "owner/web", ""), None);
    assert_eq!(clone_problem("/home/a", "owner/web", ""), None);
    assert!(clone_problem("home/a", "owner/web", "").is_some());
    assert!(clone_problem("", "owner/web", "").is_some());
    assert!(clone_problem("/home/a", "owner/web", "a/b").is_some());
}

#[test]
fn offers_the_trusted_folders_their_holders_and_those_made() {
    let trusted = ["/home/a/repos/web".to_owned(), "/home/a/notes".to_owned()];
    assert_eq!(
        folder_choices(&trusted, &["/tmp/new".to_owned()], true),
        ["/home/a/notes", "/home/a/repos", "/home/a/repos/web", "/tmp/new"]
    );
    assert_eq!(
        folder_choices(&trusted, &[], false),
        ["/home/a/notes", "/home/a/repos/web"]
    );
}

#[test]
fn reads_the_daemon_version() {
    assert!(daemon_at_least(Some("0.10.0"), 0, 10));
    assert!(daemon_at_least(Some("1.0.0-beta"), 0, 10));
    assert!(!daemon_at_least(Some("0.9.9"), 0, 10));
    assert!(!daemon_at_least(None, 0, 10));
}

// gasho-web's `typedRepo`: "owner/name" or a URL, named "owner/name" when it is a GitHub one; a bare name narrows the
// list instead.
#[test]
fn a_repository_typed_in_the_palette_is_named_as_gasho_web_names_it() {
    let picked = |spec: &str, label: &str, folder: &str| {
        Some(PickedRepo {
            spec: spec.into(),
            label: label.into(),
            folder: Some(folder.into()),
        })
    };
    assert_eq!(typed_repo(" owner/web "), picked("owner/web", "owner/web", "web"));
    assert_eq!(
        typed_repo("https://github.com/owner/web.git"),
        picked("https://github.com/owner/web.git", "owner/web", "web")
    );
    assert_eq!(
        typed_repo("git@github.com:owner/web.git"),
        picked("git@github.com:owner/web.git", "owner/web", "web")
    );
    assert_eq!(
        typed_repo("ssh://git@github.com/owner/web"),
        picked("ssh://git@github.com/owner/web", "owner/web", "web")
    );
    assert_eq!(
        typed_repo("github.com/owner/web"),
        picked("github.com/owner/web", "owner/web", "web")
    );
    // Another host's keeps what was typed.
    assert_eq!(
        typed_repo("gitlab.com/owner/web"),
        picked("gitlab.com/owner/web", "gitlab.com/owner/web", "web")
    );
    for none in [
        "web",
        "",
        "owner/",
        "-x/y",
        "a/b/c/d",
        "owner/we b",
        "github.com/owner/web/",
    ] {
        assert_eq!(typed_repo(none), None, "{none}");
    }
}

// gasho-web's `placeChoices`: those holding the registered repositories, the most first; then the trusted folders and
// those holding them, by name, a hidden one last.
#[test]
fn the_places_to_clone_into_come_in_gasho_web_s_order() {
    let trusted = ["/home/me/repos/a", "/home/me/repos/b", "/home/me/.cache/x", "/srv/work"].map(String::from);
    let repos = ["/home/me/repos/a", "/home/me/code/c", "/home/me/code/d"];
    let choice = |path: &str, why, count| PlaceChoice {
        path: path.into(),
        why,
        count,
    };
    assert_eq!(
        place_choices(&trusted, &repos),
        [
            choice("/home/me/code", PlaceWhy::Repos, 2),
            choice("/home/me/repos", PlaceWhy::Repos, 1),
            choice("/home/me/repos/a", PlaceWhy::Trusted, 0),
            choice("/home/me/repos/b", PlaceWhy::Trusted, 0),
            choice("/srv/work", PlaceWhy::Trusted, 0),
            choice("/home/me/.cache", PlaceWhy::Holder, 1),
            choice("/home/me/.cache/x", PlaceWhy::Trusted, 0),
        ]
    );
    assert!(place_choices(&[], &[]).is_empty());
}
