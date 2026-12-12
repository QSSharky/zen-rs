// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{connected_move_callback, ElementMoveDisposition};

fn reference_connected_move_callback() -> ElementMoveDisposition {
    // Independent test reference for the original empty method
    // `connectedMoveCallback() {}` (ZenSpaceCreation.mjs:154): no base
    // behavior, no state change, nothing performed.
    ElementMoveDisposition::NoBaseBehavior
}

#[test]
fn unit_returns_no_base_behavior() {
    assert_eq!(
        connected_move_callback(),
        ElementMoveDisposition::NoBaseBehavior
    );
}

#[test]
fn edge_repeated_calls_stable() {
    // No arguments, no state: every call yields the same observed disposition.
    for _ in 0..5 {
        assert_eq!(
            connected_move_callback(),
            ElementMoveDisposition::NoBaseBehavior
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    assert_eq!(
        connected_move_callback(),
        reference_connected_move_callback()
    );
}

#[test]
fn security_no_parameters_no_injection_surface() {
    // No parameters, enum-only return: strings such as
    // `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /` are
    // not representable as inputs (type-level guarantee); no DOM, no
    // custom-element registration, no events; no panic possible.
    assert_eq!(
        connected_move_callback(),
        reference_connected_move_callback()
    );
    // Single-variant enum: no other behavior can masquerade as this hook.
    assert_eq!(
        connected_move_callback(),
        ElementMoveDisposition::NoBaseBehavior
    );
}
