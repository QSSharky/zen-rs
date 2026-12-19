// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B384 (2026-12-20): backs queue Q2820 calculateDropSide — original
// src/zen/split-view/ZenViewSplitter.mjs:288-325. Ground truth: probe
// b384_probe.js 12/12 (pins P1-P12). CARRIER: the DOMRect 4-tuple
// (left, top, width, height) — the calculate_hover_side Q2832 HOUSE
// precedent (the sibling side-classifier); right/bottom DERIVED (the
// DOMRect relation). PURE — no seams.
#![forbid(unsafe_code)]

// Clean-room unit under test: `calculate_drop_side` — zen/split_view/
// mod.rs. Порядок аргументов структурно повторяет сигнатуру порта
// (класс B270 закрыт).
use rewritten_rust::zen::split_view::calculate_drop_side;

/// A 400x400 rect at the origin: the quarters are 100 wide/tall
/// (left=0, top=0, width=400, height=400).
const RECT: (f64, f64, f64, f64) = (0.0, 0.0, 400.0, 400.0);

// P1 — inside the LEFT quarter band: "left".
#[test]
fn behavioral_left() {
    assert_eq!(calculate_drop_side(50.0, 200.0, RECT), Some("left"));
}

// P2 — inside the RIGHT quarter band: "right".
#[test]
fn behavioral_right() {
    assert_eq!(calculate_drop_side(350.0, 200.0, RECT), Some("right"));
}

// P3 — inside the TOP quarter band: "top".
#[test]
fn behavioral_top() {
    assert_eq!(calculate_drop_side(200.0, 50.0, RECT), Some("top"));
}

// P4 — inside the BOTTOM quarter band: "bottom".
#[test]
fn behavioral_bottom() {
    assert_eq!(calculate_drop_side(200.0, 350.0, RECT), Some("bottom"));
}

// P5 — the CENTER (no edge within its quarter band): null -> None.
#[test]
fn behavioral_center_null() {
    assert_eq!(calculate_drop_side(200.0, 200.0, RECT), None);
}

// P6 — TIE left/top (both dist 50 < 100): "left" (the FIRST edge in
// array order wins — the strict < on the min_dist).
#[test]
fn behavioral_tie_left_top() {
    assert_eq!(calculate_drop_side(50.0, 50.0, RECT), Some("left"));
}

// P7 — OUTSIDE the left edge (negative dist): negative < positive
// threshold AND < Infinity -> "left" wins (the outside point COUNTS).
#[test]
fn behavioral_outside_left() {
    assert_eq!(calculate_drop_side(-50.0, 200.0, RECT), Some("left"));
}

// P8 — FAR outside left+top: dist_left=-50, dist_top=-100; the MOST
// NEGATIVE (furthest-outside) edge wins -> "top" (the quirk: for
// outside points the walk picks the SMALLEST dist, NOT the nearest).
#[test]
fn behavioral_outside_most_negative() {
    assert_eq!(calculate_drop_side(-50.0, -100.0, RECT), Some("top"));
}

// P9 — BOUNDARY: dist_left == quarter_width (100) exactly -> the
// strict < EXCLUDES it -> None (no other edge qualifies).
#[test]
fn behavioral_boundary_excluded() {
    assert_eq!(calculate_drop_side(100.0, 200.0, RECT), None);
}

// P10 — TIE right/top (both dist 50): "right" (right is array index
// 1, top index 2 — the earlier index wins).
#[test]
fn behavioral_tie_right_top() {
    assert_eq!(calculate_drop_side(350.0, 50.0, RECT), Some("right"));
}

// P11 — FRACTIONAL coordinates (the zoom domain): quarter_width =
// 400.5/4 = 100.125; dist_left 50.5 < 100.125 -> "left" (f64 math).
#[test]
fn behavioral_fractional() {
    assert_eq!(
        calculate_drop_side(50.5, 200.5, (0.0, 0.0, 400.5, 400.0)),
        Some("left")
    );
}

// P12 — JUST inside the left boundary (dist 99 < 100): "left" (the
// complement of P9 — the strict < admits 99, excludes 100).
#[test]
fn behavioral_just_inside() {
    assert_eq!(calculate_drop_side(99.0, 200.0, RECT), Some("left"));
}
