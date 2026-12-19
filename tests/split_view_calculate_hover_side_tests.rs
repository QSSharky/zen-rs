// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `calculateHoverSide()` —
// `src/zen/split-view/ZenViewSplitter.mjs:1001-1018` (Q2832): the
// hover-side classifier (the DOMRect 4-tuple + the edge-hover
// band). Pins from probe b313_probe.js (33/33 — Node v24
// host-language reimplementation; pairs with `opposite_side` —
// the same drop-zone resize flow).
use rewritten_rust::zen::split_view::{calculate_hover_side, opposite_side};

/// The rect constructor mirrors the probe: (left, top, width,
/// height) — the DOMRect 4-tuple convention; the port derives
/// right = left + width / bottom = top + height.
fn rect(left: f64, top: f64, width: f64, height: f64) -> (f64, f64, f64, f64) {
    (left, top, width, height)
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_four_sides_basic() {
    // H1: the four basic side hits (rect 1000x500, edge=10 ->
    // h=100, v=50).
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    assert_eq!(calculate_hover_side(5.0, 250.0, r, 10.0), "left");
    assert_eq!(calculate_hover_side(995.0, 250.0, r, 10.0), "right");
    assert_eq!(calculate_hover_side(500.0, 5.0, r, 10.0), "top");
    assert_eq!(calculate_hover_side(500.0, 495.0, r, 10.0), "bottom");
}

#[test]
fn unit_center_fallback() {
    // H2: the middle point falls through to "center".
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    assert_eq!(calculate_hover_side(500.0, 250.0, r, 10.0), "center");
}

#[test]
fn unit_left_bound_inclusive() {
    // H3: the left bound is INCLUSIVE — x exactly ON left + h is
    // "left" (the <= operand).
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    // h = (1000 * 10) / 100 = 100; x = 100 -> 100 <= 0 + 100.
    assert_eq!(calculate_hover_side(100.0, 250.0, r, 10.0), "left");
}

#[test]
fn unit_right_bound_strict() {
    // H4: the right bound is STRICT — x exactly ON right - h is
    // NOT "right" (the > operand); it falls through (y=250: no
    // top/bottom hit) -> "center".
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    // h = 100; right - h = 900; x = 900 -> 900 > 900 FALSE.
    assert_eq!(calculate_hover_side(900.0, 250.0, r, 10.0), "center");
}

#[test]
fn unit_x_hit_precedence() {
    // H5/H6: the check ORDER left -> right -> top -> bottom ->
    // center — an x-hit wins over a y-hit.
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    assert_eq!(calculate_hover_side(5.0, 5.0, r, 10.0), "left");
    assert_eq!(calculate_hover_side(995.0, 495.0, r, 10.0), "right");
}

#[test]
fn unit_edge_scale() {
    // H7: the band scales by edge / 100 — edge=20 doubles h to
    // 200; edge=5 gives h=50.
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    assert_eq!(calculate_hover_side(200.0, 250.0, r, 20.0), "left");
    assert_eq!(calculate_hover_side(50.0, 250.0, r, 5.0), "left");
    assert_ne!(calculate_hover_side(51.0, 250.0, r, 5.0), "left");
}

#[test]
fn unit_zero_edge() {
    // H8: edge=0 collapses the band — only the exact edges match
    // (x=0 -> left via <=; x=1000 is NOT > 1000 -> center).
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    assert_eq!(calculate_hover_side(0.0, 250.0, r, 0.0), "left");
    assert_eq!(calculate_hover_side(500.0, 250.0, r, 0.0), "center");
    assert_eq!(calculate_hover_side(1000.0, 250.0, r, 0.0), "center");
}

#[test]
fn unit_offset_rect() {
    // H9: the offset rect (100, 50, 800, 400) — right=900,
    // bottom=450, h=80, v=40: the derived bounds ride the
    // arithmetic.
    let r = rect(100.0, 50.0, 800.0, 400.0);
    assert_eq!(calculate_hover_side(180.0, 250.0, r, 10.0), "left");
    assert_eq!(calculate_hover_side(821.0, 250.0, r, 10.0), "right");
    assert_eq!(calculate_hover_side(500.0, 411.0, r, 10.0), "bottom");
}

#[test]
fn unit_fractional_domain() {
    // H11: the fractional inputs ride the f64 arithmetic —
    // rect (0.5, 0.5, 99.5, 49.5), edge=10 -> h=9.95;
    // x=10.45 <= 0.5 + 9.95 = 10.45 -> "left".
    let r = rect(0.5, 0.5, 99.5, 49.5);
    assert_eq!(calculate_hover_side(10.45, 25.0, r, 10.0), "left");
}

#[test]
fn unit_sibling_flow_mirror() {
    // The SIBLING flow (ZenViewSplitter.mjs:941-955): the hover
    // side feeds the opposite-side lookup — the PAIR witness: a
    // right hover mirrors to "left", a left hover mirrors to
    // "right" (the same drop-zone resize flow).
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    let side = calculate_hover_side(995.0, 250.0, r, 10.0);
    assert_eq!(side, "right");
    assert_eq!(opposite_side(side), Some("left"));
    let side2 = calculate_hover_side(5.0, 250.0, r, 10.0);
    assert_eq!(side2, "left");
    assert_eq!(opposite_side(side2), Some("right"));
    // The "center" fallback has NO mirror (None — probe O2).
    let side3 = calculate_hover_side(500.0, 250.0, r, 10.0);
    assert_eq!(side3, "center");
    assert_eq!(opposite_side(side3), None);
}

#[test]
fn unit_purity_x1000() {
    // H10: the classifier is PURE — 1000 identical runs.
    let r = rect(0.0, 0.0, 1000.0, 500.0);
    for _ in 0..1000 {
        assert_eq!(calculate_hover_side(5.0, 250.0, r, 10.0), "left");
        assert_eq!(calculate_hover_side(500.0, 250.0, r, 10.0), "center");
    }
}
