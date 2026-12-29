// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::slash::{complete, matches, query};
use gasho_gpui_core::state::SkillInfo;

fn skills(names: &[&str]) -> Vec<SkillInfo> {
    names
        .iter()
        .map(|n| SkillInfo {
            name: (*n).into(),
            description: None,
        })
        .collect()
}

fn names(skills: &[SkillInfo], q: &str) -> Vec<String> {
    matches(skills, q).iter().map(|m| m.skill.name.clone()).collect()
}

#[test]
fn the_query_is_the_name_after_the_slash_until_a_space_or_a_line_break() {
    assert_eq!(query("/"), Some(""));
    assert_eq!(query("/rev"), Some("rev"));
    assert_eq!(query("/anthropic-skills:pdf"), Some("anthropic-skills:pdf"));
    assert_eq!(query("/review "), None);
    assert_eq!(query("/review\nmore"), None);
    assert_eq!(query("review"), None);
    assert_eq!(query(" /review"), None);
    assert_eq!(query(""), None);
}

// gasho-web's `matchSlash`: a name that has it only in the middle of a word ("preview") is not listed.
#[test]
fn names_that_start_with_it_come_before_parts_that_do_and_no_other_is_listed() {
    let all = skills(&[
        "impl-review",
        "review-pr",
        "preview",
        "anthropic-skills:review",
        "deploy",
    ]);
    assert_eq!(
        names(&all, "review"),
        ["review-pr", "impl-review", "anthropic-skills:review"]
    );
    let m = matches(&all, "review");
    assert_eq!(m[0].at, 0);
    assert_eq!(m[1].at, "impl-".len());
    assert_eq!(m[2].at, "anthropic-skills:".len());
    assert!(names(&skills(&["review"]), "view").is_empty());
}

#[test]
fn a_separator_may_be_an_underscore() {
    assert_eq!(
        names(&skills(&["git_commit", "commitizen"]), "commit"),
        ["commitizen", "git_commit"]
    );
}

#[test]
fn case_is_ignored() {
    assert_eq!(
        names(&skills(&["Deploy", "auto-DEPLOY"]), "dep"),
        ["Deploy", "auto-DEPLOY"]
    );
}

#[test]
fn an_empty_query_lists_all_by_the_name_after_the_last_colon() {
    assert_eq!(
        names(&skills(&["zeta", "plugin:alpha", "beta"]), ""),
        ["plugin:alpha", "beta", "zeta"]
    );
}

#[test]
fn nothing_matches_what_no_name_has() {
    assert!(matches(&skills(&["deploy"]), "xyz").is_empty());
}

#[test]
fn picking_one_writes_its_name_and_a_space() {
    assert_eq!(complete(&skills(&["impl-review"])[0]), "/impl-review ");
}
