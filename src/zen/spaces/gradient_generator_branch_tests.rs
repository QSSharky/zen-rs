// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// P4 RETRO spaces: per-branch tests for the private `rgb_to_hsl` (queue
// Q2420, original `ZenGradientGenerator.mjs:697-717`). This module is a
// child of `gradient_generator` (wired from gradient_generator.rs with
// #[path]), so it can reach the private function — the `d == 0` branch is
// unreachable through the public `get_accent_color_for_ui` (its grayscale
// early-return shadows it), user decision 2026-12-16. The file name ends
// with `_tests.rs`, so compare_progress and audit skip it and headline
// counters stay unchanged.

use super::rgb_to_hsl;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn branch_grayscale_zero_hue_zero_saturation() {
    // `d === 0` arm: h = 0, s = 0; l is the plain average.
    let (h, s, l) = rgb_to_hsl([128, 128, 128]);
    assert_eq!(h, 0.0);
    assert_eq!(s, 0.0);
    assert!(close(l, 128.0 / 255.0));
}

#[test]
fn branch_max_red_positive_modulo() {
    // `max === r` arm: ((g - b) / d) % 6, positive remainder.
    let (h, s, l) = rgb_to_hsl([255, 128, 0]);
    assert!(close(h, (128.0 / 255.0) * 60.0));
    // l = 0.5 → denominator 1 - |2*0.5 - 1| = 1 → s = d = 1.
    assert!(close(s, 1.0));
    assert!(close(l, 0.5));
}

#[test]
fn branch_max_red_negative_modulo_hue() {
    // (g - b) < 0: JS `%` keeps the dividend sign → negative hue, inside the
    // documented [-60, 360] range (f64 remainder matches JS `%`).
    let (h, _, _) = rgb_to_hsl([255, 0, 128]);
    assert!(h < 0.0);
    assert!(close(h, -(128.0 / 255.0) * 60.0));
}

#[test]
fn branch_max_green() {
    // `max === g` arm: (b - r) / d + 2.
    let (h, _, _) = rgb_to_hsl([0, 255, 128]);
    assert!(close(h, ((128.0 / 255.0) + 2.0) * 60.0));
}

#[test]
fn branch_max_blue() {
    // Final `else` arm (max === b): (r - g) / d + 4.
    let (h, _, _) = rgb_to_hsl([0, 128, 255]);
    assert!(close(h, (-(128.0 / 255.0) + 4.0) * 60.0));
}

#[test]
fn branch_tie_red_green_prefers_red_arm() {
    // r == g == max: the else-if chain takes `max === r` first →
    // ((1 - 0) / 1) % 6 = 1 → 60° exactly (255/255 is exact in f64).
    let (h, s, l) = rgb_to_hsl([255, 255, 0]);
    assert_eq!(h, 60.0);
    assert!(close(s, 1.0));
    assert!(close(l, 0.5));
}

#[test]
fn branch_saturation_formula_mid_lightness() {
    // (200, 100, 50): d = 150/255, l = 125/255, denominator 250/255 →
    // s = 0.6; hue ((50/255)/(150/255)) % 6 = 1/3 → 20°.
    let (h, s, l) = rgb_to_hsl([200, 100, 50]);
    assert!(close(h, 20.0));
    assert!(close(s, 0.6));
    assert!(close(l, 125.0 / 255.0));
}
