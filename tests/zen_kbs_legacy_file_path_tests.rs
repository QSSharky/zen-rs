// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::kbs::{legacy_file_path, LEGACY_FILE};

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received pair (directory, file) and the call count.
fn run(profile_dir: &str) -> ((String, String), u64) {
    let mut seen: Option<(String, String)> = None;
    let mut fired: u64 = 0;
    let result = legacy_file_path(profile_dir, |dir, file| {
        seen = Some((dir.to_string(), file.to_string()));
        fired += 1;
        format!("{dir}|{file}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_profile_dir_with_legacy_constant() {
    // Observed contract (`ZenKeyboardShortcuts.sys.mjs:268-270`): the
    // injected `PathUtils.join` receives the profile directory first and
    // the `LEGACY_FILE` constant second, exactly once.
    let ((dir, file), fired) = run("C:\\Profiles\\abc123");
    assert_eq!(dir, "C:\\Profiles\\abc123");
    assert_eq!(file, "zen-keyboard-shortcuts.json");
    assert_eq!(fired, 1);
}

#[test]
fn constant_pinned_exactly() {
    // The pinned constant, witnessed two ways: direct comparison and a
    // char-count witness (distinct from string equality).
    assert_eq!(LEGACY_FILE, "zen-keyboard-shortcuts.json");
    assert_eq!(LEGACY_FILE.chars().count(), 27);
    let ((_, file), _) = run("any");
    assert_eq!(file, LEGACY_FILE);
}

#[test]
fn edge_empty_profile_dir_adds_nothing() {
    // The unit injects no separator of its own: an empty directory goes
    // to the seam as the empty string; whatever `PathUtils.join` makes of
    // it is host-side (recorded).
    let ((dir, file), fired) = run("");
    assert_eq!(dir, "");
    assert_eq!(file, "zen-keyboard-shortcuts.json");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_dir_first_file_second() {
    // Distinct directory values: the seam must see each one in the first
    // slot and the constant in the second — no swap, no caching.
    let ((left_dir, left_file), _) = run("left");
    let ((right_dir, right_file), _) = run("right");
    assert_eq!(left_dir, "left");
    assert_eq!(right_dir, "right");
    assert_eq!(left_file, "zen-keyboard-shortcuts.json");
    assert_eq!(right_file, "zen-keyboard-shortcuts.json");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value is
    // exactly the seam's output for the received pair — here a composed
    // `dir|file` string, and a constant sentinel for any other input, so
    // the result tracks the seam, not the unit.
    let composed = legacy_file_path("dirA", |dir, file| format!("{dir}|{file}"));
    assert_eq!(composed, "dirA|zen-keyboard-shortcuts.json");
    let sentinel = legacy_file_path("anything", |_dir, _file| "SENTINEL".to_string());
    assert_eq!(sentinel, "SENTINEL");
}

#[test]
fn security_inert_payloads_in_dir_untouched() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — they sit in the injected profile directory; the unit
    // forwards them literally into the seam (no shell, no command
    // execution, no DOM, no panic).
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let ((dir, file), fired) = run(payload);
        assert_eq!(dir, payload, "payload={payload:?}");
        assert_eq!(file, "zen-keyboard-shortcuts.json");
        assert_eq!(fired, 1, "payload={payload:?}");
    }
}
