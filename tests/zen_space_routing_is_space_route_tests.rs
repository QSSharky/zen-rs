// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#isSpaceRoute()` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:476-479`
// (Q2363): the route classifier over the TWO VERBATIM constants
// (:16-17). Pins from probe b315_probe.js (24/24 — Node v24
// host-language reimplementation; pairs with
// `is_displaying_workspace`). The leading-`#` drops in the Rust
// name (the B171 / Q2757 precedent).
use rewritten_rust::zen::space_routing::is_space_route;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_normal_route_true() {
    // R1: every string that is NOT a special constant answers
    // TRUE — including the empty one.
    assert!(is_space_route("zen-workspace-abc"));
    assert!(is_space_route(""));
    assert!(is_space_route("any-route"));
}

#[test]
fn unit_special_constants_false() {
    // R2: the two VERBATIM constants answer FALSE.
    assert!(!is_space_route("most-recent-space"));
    assert!(!is_space_route("little-window"));
}

#[test]
fn unit_case_sensitive() {
    // R3: the comparison is CASE-SENSITIVE JS string equality.
    assert!(is_space_route("Most-Recent-Space"));
    assert!(is_space_route("LITTLE-WINDOW"));
    assert!(is_space_route("most-recent-space "));
}

#[test]
fn unit_prefix_suffix_not_special() {
    // R2 blend: strings CONTAINING the constants are NOT the
    // constants — strict inequality keeps them TRUE.
    assert!(is_space_route("x-most-recent-space"));
    assert!(is_space_route("little-window-y"));
    assert!(is_space_route("most-recent"));
}

#[test]
fn unit_constants_verbatim_shape() {
    // The literal contract: the constants are the EXACT module
    // values (:16-17) — a one-character drift would flip the
    // answer (witness pins the exact strings).
    assert!(!is_space_route("most-recent-space"));
    assert!(is_space_route("most-recent-spac"));
    assert!(!is_space_route("little-window"));
    assert!(is_space_route("little-window!"));
}

#[test]
fn unit_and_chain_shortcircuit_result() {
    // R4 blend: the `&&` chain — the first match ends the
    // evaluation; the result is FALSE for both constants and
    // TRUE for everything else (pure — no side effects).
    assert!(!is_space_route("most-recent-space"));
    assert!(!is_space_route("little-window"));
    assert!(is_space_route("neutral"));
}

#[test]
fn unit_purity_x1000() {
    // R4: the predicate is PURE — 1000 identical runs.
    for _ in 0..1000 {
        assert!(is_space_route("x"));
        assert!(!is_space_route("most-recent-space"));
        assert!(!is_space_route("little-window"));
    }
}
