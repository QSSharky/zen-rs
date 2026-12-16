// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO welcome: per-branch tests for the clean-room
// `initializeZenWelcome` port (queue Q3140, original
// `ZenWelcome.mjs:81-109`). The port replaced the println mock that
// previously backed this DONE row (user decision 2026-12-16, spaces
// precedent). Baseline categories (unit/contract/edge/behavioral/
// security) plus one test per guard branch.

use rewritten_rust::zen::welcome::{
    initialize_zen_welcome, InitializeInput, FTL_PATHS, ZEN_WELCOME_XUL,
};

fn base_input() -> InitializeInput {
    InitializeInput {
        browser_present: true,
        video_present: true,
        video_play_rejects: false,
    }
}

fn ftl() -> Vec<String> {
    FTL_PATHS.iter().map(|path| (*path).to_string()).collect()
}

#[test]
fn unit_full_success_sequence() {
    // The happy path: every observable seam call, in JS order.
    let result = initialize_zen_welcome(&base_input());
    assert!(result.stage_attribute_set);
    assert!(!result.errored_missing_browser);
    assert!(result.fragment_parsed);
    assert!(result.fragment_appended);
    assert!(!result.errored_missing_video);
    assert!(result.video_play_called);
    assert!(!result.play_rejection_swallowed);
    assert_eq!(result.ftl_inserted, ftl());
}

#[test]
fn contract_xul_template_verbatim() {
    // The fragment handed to parseXUL is the verbatim JS template
    // (`:83-101`): every id, attribute and the video src.
    for needle in [
        "<html:video id=\"zen-welcome-video\" autoplay=\"\" loop=\"\" muted=\"\"",
        "disablepictureinpicture=\"\" tabindex=\"-1\"",
        "src=\"chrome://browser/content/zen-videos/welcome-background.mp4\"></html:video>",
        "<html:div id=\"zen-welcome\">",
        "<html:div id=\"zen-welcome-start\">",
        "<html:h1 id=\"zen-welcome-title\"></html:h1>",
        "<button class=\"footer-button primary\" id=\"zen-welcome-start-button\">",
        "<html:div id=\"zen-welcome-pages\">",
        "<html:div id=\"zen-welcome-page-sidebar\">",
        "<html:button id=\"zen-welcome-back\" data-l10n-id=\"zen-welcome-back\"></html:button>",
        "<html:div id=\"zen-welcome-page-sidebar-content\"></html:div>",
        "<html:div id=\"zen-welcome-page-sidebar-buttons\"></html:div>",
        "<html:div id=\"zen-welcome-page-content\"></html:div>",
    ] {
        assert!(
            ZEN_WELCOME_XUL.contains(needle),
            "XUL template must contain {needle}"
        );
    }
}

#[test]
fn contract_ftl_paths_and_order() {
    // The three insertFTLIfNeeded paths verbatim and in source order
    // (`:105-107`).
    assert_eq!(
        FTL_PATHS,
        [
            "browser/zen-welcome.ftl",
            "browser/migrationWizard.ftl",
            "browser/zen-migration.ftl",
        ]
    );
    let result = initialize_zen_welcome(&base_input());
    assert_eq!(result.ftl_inserted, ftl());
}

#[test]
fn edge_play_rejection_swallowed_by_empty_catch() {
    // `video.play().catch(() => {})` (`:105`): the rejection is absorbed
    // by the empty catch; the FTL insertions still run.
    let mut input = base_input();
    input.video_play_rejects = true;
    let result = initialize_zen_welcome(&input);
    assert!(result.video_play_called);
    assert!(result.play_rejection_swallowed);
    assert_eq!(result.ftl_inserted, ftl());
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference over the full 2x2x2 input domain, written
    // in a different style (match over the input tuple, local outcome
    // struct); every observable compared against the port.
    #[derive(Debug, PartialEq)]
    struct ReferenceOutcome {
        attribute: bool,
        browser_error: bool,
        parsed: bool,
        appended: bool,
        video_error: bool,
        played: bool,
        swallowed: bool,
        ftl: Vec<String>,
    }

    fn reference(browser: bool, video: bool, rejects: bool) -> ReferenceOutcome {
        match (browser, video, rejects) {
            // Receiver-before-argument: no parse, no append, no FTL.
            (false, _, _) => ReferenceOutcome {
                attribute: true,
                browser_error: true,
                parsed: false,
                appended: false,
                video_error: false,
                played: false,
                swallowed: false,
                ftl: Vec::new(),
            },
            // Play error: append done, no FTL.
            (true, false, _) => ReferenceOutcome {
                attribute: true,
                browser_error: false,
                parsed: true,
                appended: true,
                video_error: true,
                played: false,
                swallowed: false,
                ftl: Vec::new(),
            },
            // Happy path; the reject flag rides the empty catch.
            (true, true, rejects) => ReferenceOutcome {
                attribute: true,
                browser_error: false,
                parsed: true,
                appended: true,
                video_error: false,
                played: true,
                swallowed: rejects,
                ftl: vec![
                    "browser/zen-welcome.ftl".to_string(),
                    "browser/migrationWizard.ftl".to_string(),
                    "browser/zen-migration.ftl".to_string(),
                ],
            },
        }
    }

    for browser in [false, true] {
        for video in [false, true] {
            for rejects in [false, true] {
                let input = InitializeInput {
                    browser_present: browser,
                    video_present: video,
                    video_play_rejects: rejects,
                };
                let result = initialize_zen_welcome(&input);
                let expected = reference(browser, video, rejects);
                assert_eq!(result.stage_attribute_set, expected.attribute);
                assert_eq!(result.errored_missing_browser, expected.browser_error);
                assert_eq!(result.fragment_parsed, expected.parsed);
                assert_eq!(result.fragment_appended, expected.appended);
                assert_eq!(result.errored_missing_video, expected.video_error);
                assert_eq!(result.video_play_called, expected.played);
                assert_eq!(result.play_rejection_swallowed, expected.swallowed);
                assert_eq!(
                    result.ftl_inserted, expected.ftl,
                    "mismatch for ({browser}, {video}, {rejects})"
                );
            }
        }
    }
}

#[test]
fn security_no_panic_and_invariants_over_matrix() {
    // No input combination panics; structural invariants hold.
    for browser in [false, true] {
        for video in [false, true] {
            for rejects in [false, true] {
                let input = InitializeInput {
                    browser_present: browser,
                    video_present: video,
                    video_play_rejects: rejects,
                };
                let result = initialize_zen_welcome(&input);
                // The first statement always executes.
                assert!(result.stage_attribute_set);
                // FTL insertions run only when neither guard threw.
                let errored = result.errored_missing_browser || result.errored_missing_video;
                assert_eq!(result.ftl_inserted.is_empty(), errored);
                // The swallow flag implies the play call.
                assert!(!result.play_rejection_swallowed || result.video_play_called);
                // Parse/append stay in lockstep.
                assert_eq!(result.fragment_parsed, result.fragment_appended);
            }
        }
    }
}

// Branch: the browser guard true arm — parse + append happen.
#[test]
fn branch_browser_present_parses_and_appends() {
    let result = initialize_zen_welcome(&base_input());
    assert!(result.fragment_parsed, "parseXUL ran");
    assert!(result.fragment_appended, "appendChild ran");
    assert!(!result.errored_missing_browser);
}

// Branch: the browser guard false arm — the TypeError lands on the
// `.appendChild` property access BEFORE the `parseXUL(XUL)` argument is
// evaluated (JS receiver-before-argument order); the first statement
// (stage attribute) still ran.
#[test]
fn branch_browser_missing_stops_before_parse() {
    let mut input = base_input();
    input.browser_present = false;
    let result = initialize_zen_welcome(&input);
    assert!(result.stage_attribute_set, "first statement always runs");
    assert!(result.errored_missing_browser);
    assert!(
        !result.fragment_parsed,
        "parseXUL never runs — receiver evaluated first"
    );
    assert!(!result.fragment_appended);
    assert!(!result.video_play_called);
    assert!(result.ftl_inserted.is_empty(), "FTL calls never run");
}

// Branch: the video guard false arm — the append already happened; the
// TypeError lands on `.play()`; the FTL calls never run.
#[test]
fn branch_video_missing_errors_after_append() {
    let mut input = base_input();
    input.video_present = false;
    let result = initialize_zen_welcome(&input);
    assert!(result.fragment_parsed);
    assert!(result.fragment_appended, "append happened before the error");
    assert!(result.errored_missing_video);
    assert!(!result.video_play_called);
    assert!(result.ftl_inserted.is_empty(), "FTL calls never run");
}

// Branch: the video guard true arm, resolving promise — play called, no
// swallow, execution continues into the FTL calls.
#[test]
fn branch_video_present_play_resolves() {
    let result = initialize_zen_welcome(&base_input());
    assert!(result.video_play_called);
    assert!(!result.play_rejection_swallowed);
    assert_eq!(result.ftl_inserted.len(), 3);
}

// Branch: the rejecting-promise arm — the empty catch absorbs the
// rejection; the FTL calls still run (the catch does not rethrow).
#[test]
fn branch_play_rejection_catch_swallows_and_continues() {
    let mut input = base_input();
    input.video_play_rejects = true;
    let result = initialize_zen_welcome(&input);
    assert!(result.video_play_called);
    assert!(result.play_rejection_swallowed);
    assert_eq!(result.ftl_inserted, ftl(), "FTL calls still run");
}
