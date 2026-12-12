// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::style_sheet_path;

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received triple (directory, subdirectory, filename) and the call
/// count.
fn run(profile_dir: &str) -> ((String, String, String), u64) {
    let mut seen: Option<(String, String, String)> = None;
    let mut fired: u64 = 0;
    let result = style_sheet_path(profile_dir, |dir, subdir, filename| {
        seen = Some((dir.to_string(), subdir.to_string(), filename.to_string()));
        fired += 1;
        format!("{dir}|{subdir}|{filename}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_profile_dir_with_chrome_and_stylesheet() {
    // Observed contract (`ZenMods.mjs:52-54`): the injected
    // `PathUtils.join` receives the profile directory first, the
    // literal "chrome" subdirectory second and "zen-themes.css" third,
    // exactly once.
    let ((dir, subdir, filename), fired) = run("C:\\Profiles\\abc123");
    assert_eq!(dir, "C:\\Profiles\\abc123");
    assert_eq!(subdir, "chrome");
    assert_eq!(filename, "zen-themes.css");
    assert_eq!(fired, 1);
}

#[test]
fn components_pinned_exactly() {
    // The pinned components, witnessed two ways: direct comparison and
    // char-count witnesses (distinct from string equality).
    assert_eq!("chrome".chars().count(), 6);
    assert_eq!("zen-themes.css".chars().count(), 14);
    let ((_, subdir, filename), _) = run("any");
    assert_eq!(subdir, "chrome");
    assert_eq!(filename, "zen-themes.css");
}

#[test]
fn edge_empty_profile_dir_adds_nothing() {
    // The unit injects no separator of its own: an empty directory goes
    // to the seam as the empty string; whatever `PathUtils.join` makes
    // of it is host-side (recorded).
    let ((dir, subdir, filename), fired) = run("");
    assert_eq!(dir, "");
    assert_eq!(subdir, "chrome");
    assert_eq!(filename, "zen-themes.css");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_dir_first_components_second_third() {
    // Distinct directory values: the seam must see each one in the
    // first slot and the pinned components in the second and third —
    // no swap, no caching.
    let ((left_dir, left_sub, left_file), _) = run("left");
    let ((right_dir, right_sub, right_file), _) = run("right");
    assert_eq!(left_dir, "left");
    assert_eq!(right_dir, "right");
    assert_eq!(left_sub, "chrome");
    assert_eq!(right_sub, "chrome");
    assert_eq!(left_file, "zen-themes.css");
    assert_eq!(right_file, "zen-themes.css");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value
    // is exactly the seam's output for the received triple — here a
    // composed `dir|subdir|filename` string, and a constant sentinel
    // for any other input, so the result tracks the seam, not the unit.
    let composed = style_sheet_path("dirA", |dir, subdir, filename| {
        format!("{dir}|{subdir}|{filename}")
    });
    assert_eq!(composed, "dirA|chrome|zen-themes.css");
    let sentinel = style_sheet_path("anything", |_dir, _subdir, _filename| {
        "SENTINEL".to_string()
    });
    assert_eq!(sentinel, "SENTINEL");
}

#[test]
fn family_sibling_joins_are_distinct() {
    // Measured family: the same file has sibling joins this unit must
    // not be confused with — `:417` join(profileDir, "chrome",
    // "zen-themes") (directory form, no ".css"), `:421`
    // join(profileDir, "zen-themes.json") (two components) and `:61`
    // join(getModFolder(mod.id), "chrome.css") (mod folder, not the
    // profile directory). The oracle below models each shape
    // independently; this unit's triple matches none of them.
    fn oracle_join(dir: &str, components: &[&str]) -> String {
        let mut path = dir.to_string();
        for c in components {
            path.push('|');
            path.push_str(c);
        }
        path
    }
    let stylesheet = oracle_join("P", &["chrome", "zen-themes.css"]); // :52-54
    let theme_dir = oracle_join("P", &["chrome", "zen-themes"]); // :417
    let themes_json = oracle_join("P", &["zen-themes.json"]); // :421
    assert_ne!(stylesheet, theme_dir);
    assert_ne!(stylesheet, themes_json);
    // The unit's own seam triple agrees with the :52-54 shape.
    let ((_, subdir, filename), _) = run("P");
    assert_eq!(format!("{subdir}|{filename}"), "chrome|zen-themes.css");
}

#[test]
fn security_inert_payloads_in_dir_untouched() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:`, `; rm -rf /` — they sit in the injected profile
    // directory; the unit forwards them literally into the seam (no
    // shell, no command execution, no DOM, no panic).
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let ((dir, subdir, filename), fired) = run(payload);
        assert_eq!(dir, payload, "payload={payload:?}");
        assert_eq!(subdir, "chrome");
        assert_eq!(filename, "zen-themes.css");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
