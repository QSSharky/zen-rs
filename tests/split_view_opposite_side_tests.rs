// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `_oppositeSide()` —
// `src/zen/split-view/ZenViewSplitter.mjs:990-999` (Q2831): the
// side mirror over the VERBATIM OPPOSITE_SIDES map. Pins from
// probe b313_probe.js (33/33 — Node v24 host-language
// reimplementation; pairs with `calculate_hover_side`). The
// leading-`_` drops in the Rust name (the B171/B202 module
// precedent).
use rewritten_rust::zen::split_view::opposite_side;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_all_four_sides() {
    // O1: the four sides map to their mirrors.
    assert_eq!(opposite_side("top"), Some("bottom"));
    assert_eq!(opposite_side("bottom"), Some("top"));
    assert_eq!(opposite_side("left"), Some("right"));
    assert_eq!(opposite_side("right"), Some("left"));
}

#[test]
fn unit_unknown_side_none() {
    // O2: an unknown side yields JS undefined -> None (the
    // LOOSE-guard convention folds null+undefined into None).
    // "center" — the calculateHoverSide fallback — is the
    // realistic unknown.
    assert_eq!(opposite_side("center"), None);
    assert_eq!(opposite_side(""), None);
    assert_eq!(opposite_side("middle"), None);
}

#[test]
fn unit_case_sensitive() {
    // O3: the keys are CASE-SENSITIVE JS object properties.
    assert_eq!(opposite_side("Top"), None);
    assert_eq!(opposite_side("LEFT"), None);
    assert_eq!(opposite_side("tOp"), None);
}

#[test]
fn unit_prototype_keys_domain_record() {
    // O4 (DOMAIN RECORD): in JS the object literal inherits
    // Object.prototype — "toString"/"constructor" yield the
    // INHERITED values, NOT undefined. The port domain is the
    // calculateHoverSide output set (the five literals) — the
    // prototype keys are OUTSIDE it; the port answers None and
    // the divergence is RECORDED (the quirks-not-fixed rule).
    assert_eq!(opposite_side("toString"), None);
    assert_eq!(opposite_side("constructor"), None);
    assert_eq!(opposite_side("__proto__"), None);
}

#[test]
fn unit_numeric_key_none() {
    // O5: a numeric-like key is not in the map -> None.
    assert_eq!(opposite_side("0"), None);
    assert_eq!(opposite_side("1"), None);
}

#[test]
fn unit_stable_values() {
    // O6: the map is constructed per call in JS — the Rust const
    // array is observationally identical: the string values are
    // stable across calls.
    let first = opposite_side("top");
    let second = opposite_side("top");
    assert_eq!(first, second);
    assert_eq!(first, Some("bottom"));
}

#[test]
fn unit_mirror_involution() {
    // Domain blend: mirroring twice returns the original side
    // (the map is an involution on the four sides).
    for side in ["top", "bottom", "left", "right"] {
        let mirrored = opposite_side(side).expect("side in the map");
        assert_eq!(opposite_side(mirrored), Some(side), "involution");
    }
}

#[test]
fn unit_purity_x1000() {
    // O7: the lookup is PURE — 1000 identical runs.
    let expected = [
        ("top", "bottom"),
        ("bottom", "top"),
        ("left", "right"),
        ("right", "left"),
    ];
    for _ in 0..1000 {
        for (key, value) in expected {
            assert_eq!(opposite_side(key), Some(value));
        }
    }
}
