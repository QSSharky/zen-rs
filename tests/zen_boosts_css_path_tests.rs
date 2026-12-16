// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the private `#cssPath` getter —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:543` (Q0554); the pinned
// folder literal is the observed inline `PathUtils.join` argument at
// `ZenBoostsManager.sys.mjs:545` ("zen-boosts").
use rewritten_rust::zen::boosts::manager_ops::{css_path, store_path};
use rewritten_rust::zen::sessionstore::store_file_path;

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received pair (profile dir, folder literal) and the call count.
fn run(profile_dir: &str) -> ((String, String), u64) {
    let mut seen: Option<(String, String)> = None;
    let mut fired: u64 = 0;
    let result = css_path(profile_dir, |dir, folder| {
        seen = Some((dir.to_string(), folder.to_string()));
        fired += 1;
        format!("{dir}/{folder}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_profile_dir_with_css_dir_literal() {
    // Observed contract (`ZenBoostsManager.sys.mjs:543-546`): the
    // injected `PathUtils.join` receives the profile directory first
    // and the userCSS folder literal second, exactly once.
    let ((dir, folder), fired) = run("/profile");
    assert_eq!(dir, "/profile");
    assert_eq!(folder, "zen-boosts");
    assert_eq!(fired, 1);
}

#[test]
fn literal_pinned_exactly() {
    // The pinned literal, witnessed two ways: direct comparison and
    // char-count/prefix witnesses (distinct from string equality). 10
    // chars; it starts with the shared "zen-" prefix and carries NO
    // compression extension (the store-file sibling does).
    assert_eq!("zen-boosts".chars().count(), 10);
    assert!("zen-boosts".starts_with("zen-"));
    assert!(!"zen-boosts".contains(".jsonlz4"));
    let ((_, folder), _) = run("any");
    assert_eq!(folder, "zen-boosts");
}

#[test]
fn edge_empty_profile_dir_adds_nothing() {
    // The unit injects no separator of its own: an empty profile dir
    // goes to the seam as the empty string; whatever `PathUtils.join`
    // makes of it is host-side (recorded).
    let ((dir, folder), fired) = run("");
    assert_eq!(dir, "");
    assert_eq!(folder, "zen-boosts");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_dir_first_folder_second() {
    // Distinct dir values: the seam must see each one in the first
    // slot and the pinned literal in the second — no swap, no caching.
    let ((left_dir, left_folder), _) = run("/left");
    let ((right_dir, right_folder), _) = run("/right");
    assert_eq!(left_dir, "/left");
    assert_eq!(right_dir, "/right");
    assert_eq!(left_folder, "zen-boosts");
    assert_eq!(right_folder, "zen-boosts");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value
    // is exactly the seam's output — here a composed `dir/folder`
    // string, not the components themselves.
    let result = css_path("/profile", |dir, folder| format!("{dir}/{folder}"));
    assert_eq!(result, "/profile/zen-boosts");
}

#[test]
fn family_pin_css_dir_vs_store_file_and_sessionstore() {
    // Family pin (Zen profile paths): the store-file literal EXTENDS
    // the css-folder literal ("zen-boosts" + ".jsonlz4"); the
    // session-store stem differs. Same join shape all three (two
    // components, dir first).
    let css = css_path("/p", |a: &str, b: &str| format!("{a}/{b}"));
    let store = store_path("/p", |a: &str, b: &str| format!("{a}/{b}"));
    let sessions = store_file_path("/p", |a: &str, b: &str| format!("{a}/{b}"));
    assert_eq!(css, "/p/zen-boosts");
    assert_eq!(store, "/p/zen-boosts.jsonlz4");
    assert_eq!(sessions, "/p/zen-sessions.jsonlz4");
    assert!(store.starts_with(&css));
    assert!(!sessions.starts_with(&css));
    assert_eq!("zen-boosts".len(), 10);
    assert_eq!("zen-boosts.jsonlz4".len(), 18);
    assert_eq!("zen-sessions.jsonlz4".len(), 20);
}

#[test]
fn adversarial_profile_dirs_no_panic_passthrough() {
    // Security: adversarial dir values pass through to the seam
    // unchanged — NUL byte, traversal segments, slash runs, unicode,
    // very long string — and the unit performs no interpretation, no
    // I/O, no panic.
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "профиль", long.as_str()];
    for case in cases {
        let ((dir, _), fired) = run(case);
        assert_eq!(dir, case);
        assert_eq!(fired, 1);
    }
}
