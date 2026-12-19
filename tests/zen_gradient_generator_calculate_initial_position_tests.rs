// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `calculateInitialPosition([r, g, b])` —
// `src/zen/spaces/ZenGradientGenerator.mjs:738` (Q2422 — size 20):
// the hard-coded-rect placement (364 + padding·2, padding 0) over the
// DONE rgb_to_hsl anchor (Q2420 — the lightness element UNREAD) with
// the /100 saturation QUIRK. Citation: ZenGradientGenerator.mjs:738 —
// the queue row Q2422 (own line, exact, no range). Pins from probe
// b337_probe.js 23/23 (Node host-language reimplementation; NOT
// original-code runs). The cos/sin pins ride the house 1e-6
// tolerance (the transcendental libm domain); the special-angle
// pins (cos(0) = 1, sin(0) = 0) are EXACT.
use rewritten_rust::zen::spaces::gradient_generator::calculate_initial_position;

// The tolerance pattern (the split_view house precedent).
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

// CI1: [255,0,0] — hue 0, s 1 → angle 0: cos(0) = 1 / sin(0) = 0 —
// the EXACT pins (no libm precision domain); the /100 quirk lands
// the dot 1.82 px from the centre.
#[test]
fn initial_red_exact() {
    let (x, y) = calculate_initial_position([255, 0, 0]);
    assert_eq!(x, 183.82);
    assert_eq!(y, 182.0);
}

// CI2: [128,128,128] achromatic — s 0 → the dot EXACTLY at the
// centre (182, 182).
#[test]
fn initial_achromatic_centre() {
    let (x, y) = calculate_initial_position([128, 128, 128]);
    assert_eq!(x, 182.0);
    assert_eq!(y, 182.0);
}

// CI3: [0,255,0] — the max===g branch: hue 120 → the left-upper
// quadrant (x < 182, y > 182).
#[test]
fn initial_green_branch() {
    let (x, y) = calculate_initial_position([0, 255, 0]);
    assert!(x < 182.0 && y > 182.0);
    assert!(near(x, 181.09) && near(y, 183.57616623488767));
}

// CI4: [255,0,128] — the max===r branch FIRST: ((g-b)/d)%6 = -0.502
// → the NEGATIVE hue -30.1° (x > 183.3, y < 181.5 — the b-branch
// would answer hue 300 with a different x).
#[test]
fn initial_r_branch_first() {
    let (x, y) = calculate_initial_position([255, 0, 128]);
    assert!(x > 183.3 && y < 181.5);
    assert!(near(x, 183.57429438455497) && near(y, 181.08676553352453));
}

// CI5: [0,0,255] — the max===b branch: hue 240 → the lower half.
#[test]
fn initial_blue_branch() {
    let (x, y) = calculate_initial_position([0, 0, 255]);
    assert!(y < 182.0);
    assert!(near(x, 181.09) && near(y, 180.42383376511233));
}

// CI6: [0,255,128] — the max===g branch with a mixed b: hue 150.1.
#[test]
fn initial_green_mixed() {
    let (x, y) = calculate_initial_position([0, 255, 128]);
    assert!(near(x, 180.42196856014326) && near(y, 182.90676169682206));
}

// CI7: the lightness element UNREAD — [128,0,0] and [255,0,0]
// (different l, same hue 0 + s 1) answer BIT-IDENTICAL positions.
#[test]
fn initial_lightness_unread() {
    let a = calculate_initial_position([128, 0, 0]);
    let b = calculate_initial_position([255, 0, 0]);
    assert_eq!(a, b);
}

// CI8: [255,255,255] white achromatic — s 0 → the centre EXACT.
#[test]
fn initial_white_centre() {
    let (x, y) = calculate_initial_position([255, 255, 255]);
    assert_eq!(x, 182.0);
    assert_eq!(y, 182.0);
}
