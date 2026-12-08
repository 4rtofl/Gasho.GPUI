use gasho_gpui::folders::{
    child_path, clone_path, clone_problem, daemon_at_least, folder_choices, folder_name_problem, repo_folder_name,
    repo_problem,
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
