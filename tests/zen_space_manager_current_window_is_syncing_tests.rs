// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get currentWindowIsSyncing()` —
// `src/zen/spaces/ZenSpaceManager.mjs:778` (Q2675): the sync-state
// triple conjunction. Pins from probe b122_probe.js P5/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{current_window_is_syncing, private_window_or_disabled};

#[test]
fn unit_all_good_true() {
    // P5a: no attribute, flag not "unsynced", not private — syncing.
    assert!(current_window_is_syncing(|_| false, Some("synced"), false));
}

#[test]
fn unit_attr_blocks() {
    // P5b: the "zen-unsynced-window" attribute present — blocks.
    assert!(!current_window_is_syncing(|_| true, Some("synced"), false));
}

#[test]
fn unit_flag_blocks() {
    // P5c: the startup-sync flag EXACTLY "unsynced" — blocks.
    assert!(!current_window_is_syncing(
        |_| false,
        Some("unsynced"),
        false
    ));
}

#[test]
fn unit_private_blocks() {
    // P5d: private window — blocks.
    assert!(!current_window_is_syncing(|_| false, Some("synced"), true));
}

#[test]
fn edge_undefined_flag_passes() {
    // P5e: `undefined !== "unsynced"` — an ABSENT flag (None)
    // passes the leg (the strict !== compares against the string).
    assert!(current_window_is_syncing(|_| false, None, false));
}

#[test]
fn edge_case_strict() {
    // P5f: `===` STRICT — "Unsynced" (different case) does NOT
    // equal "unsynced" — the leg passes.
    assert!(current_window_is_syncing(
        |_| false,
        Some("Unsynced"),
        false
    ));
    assert!(current_window_is_syncing(
        |_| false,
        Some("UNSYNCED"),
        false
    ));
    assert!(current_window_is_syncing(
        |_| false,
        Some(" unsynced"),
        false
    ));
}

#[test]
fn unit_all_bad_false() {
    // P5g: every leg blocked — false.
    assert!(!current_window_is_syncing(|_| true, Some("unsynced"), true));
}

#[test]
fn unit_attribute_literal_verbatim() {
    // The attribute name the seam receives is the VERBATIM
    // "zen-unsynced-window" (the value witness).
    let mut received = String::new();
    current_window_is_syncing(
        |attr| {
            received = attr.to_string();
            false
        },
        Some("synced"),
        false,
    );
    assert_eq!(received, "zen-unsynced-window");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference for the triple conjunction
    // (ZenSpaceManager.mjs:779-783): explicit nested branches.
    let reference = |attr: bool, flag: Option<&str>, private: bool| -> bool {
        if attr {
            return false;
        }
        if flag == Some("unsynced") {
            return false;
        }
        !private
    };
    for attr in [false, true] {
        for flag in [None, Some("synced"), Some("unsynced"), Some("Unsynced")] {
            for private in [false, true] {
                assert_eq!(
                    current_window_is_syncing(|_| attr, flag, private),
                    reference(attr, flag, private),
                    "attr={attr} flag={flag:?} private={private}"
                );
            }
        }
    }
}

#[test]
fn family_syncing_fact_feeds_private_gate() {
    // P7a/P7b: the syncing fact feeds private_window_or_disabled
    // (Q2676, B119): !shouldHaveWorkspaces || !syncing. End-to-end:
    // a syncing window with workspaces is NOT disabled; the
    // blocked-syncing window IS.
    let syncing = current_window_is_syncing(|_| false, Some("synced"), false);
    assert!(!private_window_or_disabled(true, syncing));
    let blocked = current_window_is_syncing(|_| true, Some("synced"), false);
    assert!(private_window_or_disabled(true, blocked));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results for fixed legs.
    for _ in 0..1000 {
        assert!(current_window_is_syncing(|_| false, Some("s"), false));
        assert!(!current_window_is_syncing(
            |_| false,
            Some("unsynced"),
            false
        ));
    }
}

#[test]
fn security_no_surface() {
    // The domain is &str-seam + Option<&str> + bool: hostile flag
    // strings are inert data (compared, never interpreted) — a
    // hostile flag that is NOT "unsynced" passes the leg (the
    // strict comparison only blocks the exact value); the
    // attribute literal is fixed by the port.
    let mut seen = String::new();
    current_window_is_syncing(
        |attr| {
            seen = attr.to_string();
            true
        },
        Some("<script>alert(1)</script>"),
        false,
    );
    assert_eq!(seen, "zen-unsynced-window");
    assert!(current_window_is_syncing(
        |_| false,
        Some("<script>alert(1)</script>"),
        false
    ));
}
