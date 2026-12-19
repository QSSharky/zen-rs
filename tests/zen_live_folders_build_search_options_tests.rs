// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `build_search_options` —
// `src/zen/live-folders/providers/GithubLiveFolder.sys.mjs:261`
// (Q1880 — size 56): the GitHub search-query builder (the state
// carrier host-extract — PURE logic). Citation:
// GithubLiveFolder.sys.mjs:261 — the queue row Q1880 (own line,
// exact, no range). Pins from probe b394_probe.js P1-P13 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::live_folders::build_search_options;

// The call helper (the &[String] carrier from &str literals).
fn build(
    folder_type: &str,
    is_json_api: bool,
    include_drafts: Option<bool>,
    author_me: Option<bool>,
    assigned_me: Option<bool>,
    review_requested: Option<bool>,
    repo_excludes: &[&str],
) -> Vec<String> {
    let excludes: Vec<String> = repo_excludes.iter().map(|s| s.to_string()).collect();
    build_search_options(
        folder_type,
        is_json_api,
        include_drafts,
        author_me,
        assigned_me,
        review_requested,
        &excludes,
    )
}

const BASE_ISSUES: &str = "is:issue is:open archived:false sort:updated-desc";
const BASE_PR: &str = "is:pr is:open archived:false sort:updated-desc";

// P1 — the issues + defaults leg: assignedMe ?? true -> the single
// string with (assignee:@me).
#[test]
fn unit_issues_defaults() {
    let result = build("issues", false, None, None, None, None, &[]);
    assert_eq!(result, vec![format!("{BASE_ISSUES} (assignee:@me)")]);
}

// P2 — the PR + !isJsonApi leg: ONE searchParam per enabled query.
#[test]
fn behavioral_pr_one_param_per_query() {
    let result = build(
        "pull-requests",
        false,
        None,
        None,
        Some(true),
        Some(true),
        &[],
    );
    assert_eq!(
        result,
        vec![
            format!("{BASE_PR} assignee:@me"),
            format!("{BASE_PR} user-review-requested:@me"),
        ]
    );
}

// P3 — the PR + isJsonApi leg: the single string with (OR join).
#[test]
fn behavioral_pr_json_api_or_join() {
    let result = build(
        "pull-requests",
        true,
        None,
        None,
        Some(true),
        Some(true),
        &[],
    );
    assert_eq!(
        result,
        vec![format!(
            "{BASE_PR} (assignee:@me OR user-review-requested:@me)"
        )]
    );
}

// P4/P4b/P5 — the draft leg: PR + includeDrafts=false -> «draft:false»
// (the push order: AFTER sort:updated-desc); the NOT-taken legs
// (includeDrafts=true/undefined; the issues type).
#[test]
fn unit_draft_leg() {
    let pr_param = build("pull-requests", false, Some(false), None, None, None, &[]);
    assert_eq!(
        pr_param,
        vec![format!("{BASE_PR} draft:false assignee:@me")]
    );
    let pr_single = build("pull-requests", true, Some(false), None, None, None, &[]);
    assert_eq!(
        pr_single,
        vec![format!("{BASE_PR} draft:false (assignee:@me)")]
    );
    let explicit_true = build("pull-requests", true, Some(true), None, None, None, &[]);
    assert_eq!(explicit_true.len(), 1);
    let undefined = build("pull-requests", true, None, None, None, None, &[]);
    assert_eq!(undefined.len(), 1);
    let issues = build("issues", false, Some(false), None, None, None, &[]);
    assert!(!issues[0].contains("draft:false"));
}

// P6/P12 — the repo excludes: the filter (empty/whitespace-only
// skipped) + the TRIM inside the token; the insertion order; the
// whitespace-only excludes -> ALL skipped.
#[test]
fn unit_repo_excludes() {
    let result = build(
        "issues",
        false,
        None,
        None,
        Some(true),
        None,
        &[" zen-rs ", "", "   ", "firefox"],
    );
    assert_eq!(
        result,
        vec![format!(
            "{BASE_ISSUES} -repo:zen-rs -repo:firefox (assignee:@me)"
        )]
    );
    let whitespace = build(
        "issues",
        false,
        None,
        None,
        Some(true),
        None,
        &[" ", "\t", ""],
    );
    assert!(!whitespace[0].contains("-repo"));
}

// P7/P8 — the EMPTY-OR-JOIN quirk: the non-PR leg with zero enabled
// options -> «base ()»; the PR+!isJsonApi leg -> the EMPTY ARRAY.
#[test]
fn edge_empty_or_join() {
    let issues = build(
        "issues",
        false,
        None,
        Some(false),
        Some(false),
        Some(false),
        &[],
    );
    assert_eq!(issues, vec![format!("{BASE_ISSUES} ()")]);
    let pr = build(
        "pull-requests",
        false,
        None,
        Some(false),
        Some(false),
        Some(false),
        &[],
    );
    assert_eq!(pr, Vec::<String>::new());
}

// P9 — the enabled order: author, assignee, review-requested (the
// array order decides).
#[test]
fn unit_enabled_order() {
    let result = build(
        "issues",
        false,
        None,
        Some(true),
        Some(true),
        Some(true),
        &[],
    );
    assert_eq!(
        result,
        vec![format!(
            "{BASE_ISSUES} (author:@me OR assignee:@me OR user-review-requested:@me)"
        )]
    );
}

// P10/P11 — the type TERNARY (everything except «pull-requests» ->
// «is:issue»); the push order (draft:false BEFORE the -repo: legs).
#[test]
fn edge_type_ternary_and_push_order() {
    let custom = build("custom", false, None, None, None, None, &[]);
    assert!(custom[0].contains("is:issue"));
    let order = build(
        "pull-requests",
        true,
        Some(false),
        None,
        None,
        None,
        &["zen"],
    );
    assert_eq!(
        order,
        vec![format!("{BASE_PR} draft:false -repo:zen (assignee:@me)")]
    );
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let first = build("issues", false, None, Some(true), None, None, &[" zen "]);
    for _ in 0..1000 {
        assert_eq!(
            build("issues", false, None, Some(true), None, None, &[" zen "]),
            first
        );
    }
}
