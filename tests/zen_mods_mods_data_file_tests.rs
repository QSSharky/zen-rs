// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{mods_data_file, mods_root_path, style_sheet_path};

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received pair (profile dir, filename) and the call count.
fn run(profile_dir: &str) -> ((String, String), u64) {
    let mut seen: Option<(String, String)> = None;
    let mut fired: u64 = 0;
    let result = mods_data_file(profile_dir, |dir, filename| {
        seen = Some((dir.to_string(), filename.to_string()));
        fired += 1;
        format!("{dir}/{filename}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_profile_dir_with_zen_themes_json() {
    // Observed contract (`ZenMods.mjs:420-422`): the injected
    // `PathUtils.join` receives the profile directory first and the
    // literal "zen-themes.json" second, exactly once.
    let ((dir, filename), fired) = run("/profile");
    assert_eq!(dir, "/profile");
    assert_eq!(filename, "zen-themes.json");
    assert_eq!(fired, 1);
}

#[test]
fn components_pinned_exactly() {
    // The pinned filename, witnessed two ways: direct comparison and
    // char-count witnesses (distinct from string equality). The
    // ".json" extension distinguishes it from the theme-root and
    // stylesheet literals (family pin below).
    assert_eq!("zen-themes.json".chars().count(), 15);
    assert!("zen-themes.json".ends_with(".json"));
    let ((_, filename), _) = run("any");
    assert_eq!(filename, "zen-themes.json");
}

#[test]
fn edge_empty_profile_dir_adds_nothing() {
    // The unit injects no separator of its own: an empty profile dir
    // goes to the seam as the empty string; whatever `PathUtils.join`
    // makes of it is host-side (recorded).
    let ((dir, filename), fired) = run("");
    assert_eq!(dir, "");
    assert_eq!(filename, "zen-themes.json");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_dir_first_filename_second() {
    // Distinct dir values: the seam must see each one in the first
    // slot and the pinned filename in the second — no swap, no
    // caching.
    let ((left_dir, left_file), _) = run("/left");
    let ((right_dir, right_file), _) = run("/right");
    assert_eq!(left_dir, "/left");
    assert_eq!(right_dir, "/right");
    assert_eq!(left_file, "zen-themes.json");
    assert_eq!(right_file, "zen-themes.json");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value
    // is exactly the seam's output — here a composed `dir/filename`
    // string, not the components themselves.
    let result = mods_data_file("/profile", |dir, filename| format!("{dir}/{filename}"));
    assert_eq!(result, "/profile/zen-themes.json");
}

#[test]
fn family_pin_literal_and_arity_distinct() {
    // Family pin (same carrier): the data-file literal is distinct
    // from the theme-root and stylesheet literals, and the join arity
    // differs — two components here, three in the siblings. Arity is
    // witnessed at compile time via explicit seam parameter types;
    // literals end-to-end through each unit's seam.
    let two = mods_data_file("/p", |a: &str, b: &str| format!("{a}/{b}"));
    let three_root = mods_root_path("/p", |a: &str, b: &str, c: &str| format!("{a}/{b}/{c}"));
    let three_css = style_sheet_path("/p", |a: &str, b: &str, c: &str| format!("{a}/{b}/{c}"));
    assert_eq!(two, "/p/zen-themes.json");
    assert_eq!(three_root, "/p/chrome/zen-themes");
    assert_eq!(three_css, "/p/chrome/zen-themes.css");
    assert_eq!("zen-themes.json".len(), 15);
    assert_eq!("zen-themes".len(), 10);
    assert_eq!("zen-themes.css".len(), 14);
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
