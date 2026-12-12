// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::landing_supported;

/// Independent reference: an explicit branch pair — a distinct mechanism
/// from the `&&` chain.
fn reference_landing_supported(platform: &str, reduce_motion: bool) -> bool {
    if platform == "macosx" {
        if reduce_motion {
            false
        } else {
            true
        }
    } else {
        false
    }
}

#[test]
fn unit_macos_without_reduce_motion() {
    // `AppConstants.platform === "macosx" && !gReduceMotion` (`:207`).
    assert!(landing_supported("macosx", false));
}

#[test]
fn unit_macos_with_reduce_motion() {
    // The motion operand flips the answer (`:207` — `!gReduceMotion`).
    assert!(!landing_supported("macosx", true));
}

#[test]
fn edge_other_platforms() {
    // The observed domain beyond "macosx" includes "win"
    // (`ZenKeyboardShortcuts.sys.mjs:178`); anything else reads false.
    assert!(!landing_supported("win", false));
    assert!(!landing_supported("linux", false));
    assert!(!landing_supported("", false));
    assert!(!landing_supported("macosx ", false));
}

#[test]
fn edge_platform_comparison_is_exact() {
    // `===` is exact string equality: case and padding matter.
    assert!(!landing_supported("Macosx", false));
    assert!(!landing_supported("MACOSX", false));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for platform in ["macosx", "win", "linux", "", "macosx ", "Macosx", "MACOSX"] {
        for reduce in [false, true] {
            assert_eq!(
                landing_supported(platform, reduce),
                reference_landing_supported(platform, reduce)
            );
        }
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the platform operand is a compared string, never
    // interpreted (no URL, no DOM); the motion operand is a boolean
    // carrier. No DOM, no FFI, no command execution, no panic. The
    // consumer `#land` (`:215-218` — the early-return guard) is a
    // separate position.
    assert!(!landing_supported("<script>alert(1)</script>", false));
    assert!(!landing_supported("javascript:void(0)", false));
    assert!(!landing_supported("; rm -rf /", false));
    assert!(!landing_supported("macosx", true));
}
