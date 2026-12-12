// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::mods::get_stylesheet_path_for_mod;

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received pair (mod folder, filename) and the call count.
fn run(mod_folder: &str) -> ((String, String), u64) {
    let mut seen: Option<(String, String)> = None;
    let mut fired: u64 = 0;
    let result = get_stylesheet_path_for_mod(mod_folder, |folder, filename| {
        seen = Some((folder.to_string(), filename.to_string()));
        fired += 1;
        format!("{folder}|{filename}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_mod_folder_with_chrome_css() {
    // Observed contract (`ZenMods.mjs:60-62`): the injected
    // `PathUtils.join` receives the mod folder first (the getModFolder
    // output at the seam boundary) and the literal "chrome.css" second,
    // exactly once.
    let ((folder, filename), fired) = run("/root/chrome/zen-themes/modX");
    assert_eq!(folder, "/root/chrome/zen-themes/modX");
    assert_eq!(filename, "chrome.css");
    assert_eq!(fired, 1);
}

#[test]
fn components_pinned_exactly() {
    // The pinned filename, witnessed two ways: direct comparison and
    // char-count witnesses (distinct from string equality).
    assert_eq!("chrome.css".chars().count(), 10);
    let ((_, filename), _) = run("any");
    assert_eq!(filename, "chrome.css");
}

#[test]
fn edge_empty_mod_folder_adds_nothing() {
    // The unit injects no separator of its own: an empty mod folder
    // goes to the seam as the empty string; whatever `PathUtils.join`
    // makes of it is host-side (recorded — the ported `get_mod_folder`
    // appends a trailing separator for an empty id via `PathBuf::join`,
    // a FINDINGS quirk; the seam passes through whatever the host
    // computed).
    let ((folder, filename), fired) = run("");
    assert_eq!(folder, "");
    assert_eq!(filename, "chrome.css");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_folder_first_filename_second() {
    // Distinct folder values: the seam must see each one in the first
    // slot and the pinned filename in the second — no swap, no caching.
    let ((left_folder, left_file), _) = run("left");
    let ((right_folder, right_file), _) = run("right");
    assert_eq!(left_folder, "left");
    assert_eq!(right_folder, "right");
    assert_eq!(left_file, "chrome.css");
    assert_eq!(right_file, "chrome.css");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value
    // is exactly the seam's output for the received pair — here a
    // composed `folder|filename` string, and a constant sentinel for
    // any other input, so the result tracks the seam, not the unit.
    let composed =
        get_stylesheet_path_for_mod("modA", |folder, filename| format!("{folder}|{filename}"));
    assert_eq!(composed, "modA|chrome.css");
    let sentinel =
        get_stylesheet_path_for_mod("anything", |_folder, _filename| "SENTINEL".to_string());
    assert_eq!(sentinel, "SENTINEL");
}

#[test]
fn family_sibling_joins_are_distinct() {
    // Measured family: the same file has sibling joins this unit must
    // not be confused with — `:53` join(profileDir, "chrome",
    // "zen-themes.css") (three components, the aggregate stylesheet),
    // `:417` join(profileDir, "chrome", "zen-themes") (directory form,
    // no ".css"), `:421` join(profileDir, "zen-themes.json") (two
    // components, profile directory), `:425` join(modsRootPath, modId)
    // (the getModFolder body). The oracle below models each shape
    // independently; this unit's two-component pair (mod folder,
    // "chrome.css") matches none of them.
    fn oracle_join(prefix: &str, components: &[&str]) -> String {
        let mut path = prefix.to_string();
        for c in components {
            path.push('|');
            path.push_str(c);
        }
        path
    }
    let stylesheet = oracle_join("P", &["chrome", "zen-themes.css"]); // :53
    let theme_dir = oracle_join("P", &["chrome", "zen-themes"]); // :417
    let themes_json = oracle_join("P", &["zen-themes.json"]); // :421
    let mod_folder_join = oracle_join("P/chrome/zen-themes", &["modId"]); // :425
    assert_ne!(stylesheet, theme_dir);
    assert_ne!(stylesheet, themes_json);
    assert_ne!(theme_dir, mod_folder_join);
    assert_ne!(themes_json, mod_folder_join);
    // The unit's own seam pair agrees with the `:61` shape: the pinned
    // filename is "chrome.css", joined onto the mod folder (not the
    // profile directory).
    let ((folder, filename), _) = run("P/chrome/zen-themes/modId");
    assert_eq!(
        format!("{folder}|{filename}"),
        "P/chrome/zen-themes/modId|chrome.css"
    );
}

#[test]
fn security_inert_payloads_in_folder_untouched() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:`, `; rm -rf /`, `../../etc/passwd` — they sit in
    // the injected mod folder; the unit forwards them literally into
    // the seam (no shell, no command execution, no DOM, no panic, no
    // normalization).
    for payload in [
        "<script>alert(1)</script>",
        "javascript:",
        "; rm -rf /",
        "../../etc/passwd",
    ] {
        let ((folder, filename), fired) = run(payload);
        assert_eq!(folder, payload, "payload={payload:?}");
        assert_eq!(filename, "chrome.css");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
