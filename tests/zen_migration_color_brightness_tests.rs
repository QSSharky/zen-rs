// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::color_brightness;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_brightest_channel_wins() {
    // The original body: `Math.round((Math.max(r, g, b) / 255) * 100);`
    // — the brightest channel of the triple, scaled to 0..=100.
    assert_eq!(color_brightness([255.0, 0.0, 0.0]), 100);
    assert_eq!(color_brightness([0.0, 255.0, 0.0]), 100);
    assert_eq!(color_brightness([0.0, 0.0, 255.0]), 100);
    assert_eq!(color_brightness([0.0, 0.0, 0.0]), 0);
    // 200/255*100 = 78.43... + 0.5 = 78.93 → floor 78.
    assert_eq!(color_brightness([10.0, 200.0, 30.0]), 78);
}

#[test]
fn unit_channel_order_does_not_matter() {
    // `Math.max` is order-insensitive: every permutation of the same
    // triple yields the same brightness.
    let permutations = [
        [5.0, 100.0, 200.0],
        [5.0, 200.0, 100.0],
        [100.0, 5.0, 200.0],
        [100.0, 200.0, 5.0],
        [200.0, 5.0, 100.0],
        [200.0, 100.0, 5.0],
    ];
    for perm in permutations {
        assert_eq!(color_brightness(perm), 78);
    }
}

#[test]
fn domain_exhaustive_all_channels() {
    // Exhaustive scan over every channel value 0..=255 (the observed
    // domain: `arc_color` clamps to 0.0..=1.0 before `* 255.0`) and
    // every placement of the maximum, against an independent exact
    // rational oracle: Math.round(v/255*100) == (40v + 51) / 102 in
    // integer division (no exact .5 ties exist: 40v + 51 is odd,
    // 102k even).
    for v in 0..=255u32 {
        let expected = (40 * v + 51) / 102;
        let vf = v as f64;
        assert_eq!(color_brightness([vf, 0.0, 0.0]), expected as u8, "v={v}");
        assert_eq!(color_brightness([0.0, vf, 0.0]), expected as u8, "v={v}");
        assert_eq!(color_brightness([0.0, 0.0, vf]), expected as u8, "v={v}");
        // Maximum buried between two smaller channels.
        let lo = (v / 2) as f64;
        assert_eq!(color_brightness([lo, vf, lo]), expected as u8, "v={v}");
    }
}

#[test]
fn edge_boundary_zero_and_full_scale() {
    // Boundary values: all-zero is 0, full-scale is 100, and a
    // one-step channel rounds down (1/255*100 + 0.5 < 1).
    assert_eq!(color_brightness([0.0, 0.0, 0.0]), 0);
    assert_eq!(color_brightness([255.0, 255.0, 255.0]), 100);
    assert_eq!(color_brightness([1.0, 0.0, 0.0]), 0);
    // 254/255*100 = 99.607... + 0.5 = 100.107 → floor 100; oracle
    // (40*254 + 51)/102 = 10211/102 = 100.107 → 100.
    assert_eq!(color_brightness([254.0, 0.0, 0.0]), 100);
    // Sub-unit channels stay at 0: 0.4/255*100 + 0.5 = 0.657 → 0.
    assert_eq!(color_brightness([0.4, 0.0, 0.0]), 0);
}

#[test]
fn purity_no_state_repeats_stable() {
    // No hidden state and no mutation: the input array is Copy and
    // repeated calls on the same input agree.
    for _ in 0..3 {
        assert_eq!(color_brightness([10.0, 200.0, 30.0]), 78);
        assert_eq!(color_brightness([255.0, 0.0, 0.0]), 100);
    }
}

#[test]
fn family_space_theme_from_arc_shares_one_lightness() {
    // Measured family: one definition position (:221). Sole measured
    // consumer: `spaceThemeFromArc` (`:230`, Q1967, pending) —
    // `const lightness = colorBrightness(colors[0]);`, then every
    // gradient color is stamped with that SAME lightness
    // (`type: "explicit-lightness"`), and only colors[0] is primary.
    // The oracle below models that consumer contract independently:
    // one lightness derived from the FIRST color, shared by all.
    fn oracle_shared_lightness(colors: &[[f64; 3]]) -> u8 {
        let first = colors[0];
        let brightest = first[0].max(first[1]).max(first[2]);
        ((brightest / 255.0) * 100.0 + 0.5).floor() as u8
    }
    let colors = [[200.0, 30.0, 10.0], [10.0, 20.0, 30.0], [90.0, 90.0, 90.0]];
    let lightness = oracle_shared_lightness(&colors);
    assert_eq!(lightness, color_brightness(colors[0]));
    // Later colors cannot change the shared lightness.
    assert_eq!(lightness, 78);
    assert_eq!(color_brightness([90.0, 90.0, 90.0]), 35);
}

#[test]
fn security_total_constant_never_unwinds() {
    // Totality: the body has no seam — no injected callable, no
    // panicking operation (`f64::max`, `floor` and the saturating
    // `as u8` never panic) — so catch_unwind always succeeds; the
    // original has no try/catch either.
    let result = catch_unwind(AssertUnwindSafe(|| color_brightness([1.0, 2.0, 3.0])));
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 1);
    // Documented divergence (off observed domain): Rust `f64::max`
    // ignores NaN while JS `Math.max` propagates it, so a NaN channel
    // yields 0 here where the original yields NaN.
    assert_eq!(color_brightness([f64::NAN, 0.0, 0.0]), 0);
}
