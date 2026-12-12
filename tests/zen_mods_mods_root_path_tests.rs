// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::{mods_root_path, style_sheet_path};

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received triple (profile dir, subdir, component) and the call count.
fn run(profile_dir: &str) -> ((String, String, String), u64) {
    let mut seen: Option<(String, String, String)> = None;
    let mut fired: u64 = 0;
    let result = mods_root_path(profile_dir, |dir, subdir, component| {
        seen = Some((dir.to_string(), subdir.to_string(), component.to_string()));
        fired += 1;
        format!("{dir}/{subdir}/{component}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_profile_dir_with_chrome_zen_themes() {
    // Observed contract (`ZenMods.mjs:416-418`): the injected
    // `PathUtils.join` receives the profile directory first, the
    // literal "chrome" second, and "zen-themes" third, exactly once.
    let ((dir, subdir, component), fired) = run("/profile");
    assert_eq!(dir, "/profile");
    assert_eq!(subdir, "chrome");
    assert_eq!(component, "zen-themes");
    assert_eq!(fired, 1);
}

#[test]
fn components_pinned_exactly() {
    // The pinned components, witnessed two ways: direct comparison and
    // char-count witnesses (distinct from string equality). The third
    // component has NO ".css" suffix — the distinction from the
    // sibling getter `style_sheet_path` ("zen-themes.css").
    assert_eq!("chrome".chars().count(), 6);
    assert_eq!("zen-themes".chars().count(), 10);
    assert!(!"zen-themes".ends_with(".css"));
    let ((_, subdir, component), _) = run("any");
    assert_eq!(subdir, "chrome");
    assert_eq!(component, "zen-themes");
}

#[test]
fn edge_empty_profile_dir_adds_nothing() {
    // The unit injects no separator of its own: an empty profile dir
    // goes to the seam as the empty string; whatever `PathUtils.join`
    // makes of it is host-side (recorded — the ported `get_mod_folder`
    // quirk: `PathBuf::join` appends a trailing separator for an empty
    // component, a FINDINGS note).
    let ((dir, subdir, component), fired) = run("");
    assert_eq!(dir, "");
    assert_eq!(subdir, "chrome");
    assert_eq!(component, "zen-themes");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_dir_first_components_after() {
    // Distinct dir values: the seam must see each one in the first
    // slot and the pinned components after — no swap, no caching.
    let ((left_dir, left_sub, left_comp), _) = run("/left");
    let ((right_dir, right_sub, right_comp), _) = run("/right");
    assert_eq!(left_dir, "/left");
    assert_eq!(right_dir, "/right");
    assert_eq!(left_sub, "chrome");
    assert_eq!(left_comp, "zen-themes");
    assert_eq!(right_sub, "chrome");
    assert_eq!(right_comp, "zen-themes");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value
    // is exactly the seam's output — here a composed
    // `dir/subdir/component` string, not the components themselves.
    let result = mods_root_path("/profile", |dir, subdir, component| {
        format!("{dir}/{subdir}/{component}")
    });
    assert_eq!(result, "/profile/chrome/zen-themes");
}

#[test]
fn family_pin_style_sheet_path_sibling() {
    // Family pin (same carrier, sibling getter `styleSheetPath`,
    // `ZenMods.mjs:52-54`): both joins take the profile dir first and
    // "chrome" second; the third components differ — "zen-themes"
    // (root directory) vs "zen-themes.css" (generated stylesheet).
    let ((dir_a, sub_a, comp_a), _) = run("/profile");
    let mut seen_b: Option<(String, String, String)> = None;
    let result_b = style_sheet_path("/profile", |dir, subdir, component| {
        seen_b = Some((dir.to_string(), subdir.to_string(), component.to_string()));
        format!("{dir}/{subdir}/{component}")
    });
    let (dir_b, sub_b, comp_b) = seen_b.unwrap();
    assert_eq!(dir_a, dir_b);
    assert_eq!(sub_a, sub_b);
    assert_eq!(comp_a, "zen-themes");
    assert_eq!(comp_b, "zen-themes.css");
    assert_eq!(comp_b.len(), comp_a.len() + 4);
    assert_eq!(result_b, "/profile/chrome/zen-themes.css");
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
        let ((dir, _, _), fired) = run(case);
        assert_eq!(dir, case);
        assert_eq!(fired, 1);
    }
}
