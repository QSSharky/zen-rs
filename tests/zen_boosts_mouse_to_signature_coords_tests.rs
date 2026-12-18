// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `mouseToSignatureCoords(event)` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:483` (Q0443 — size 12, SYNC): the
// DESTRUCTURING QUIRK port-side (`[, , width, height]` SKIPS the first two
// viewBox parts); the per-part parse HOST-SIDE (spaces.rs precedent — the
// seam receives the raw part strings); a missing part → JS
// parseFloat(undefined) = NaN; the offset-then-scale arithmetic is IEEE f64.
// Pins from probe b253_probe.js M1–M8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::mouse_to_signature_coords;

/// The TEST-SIDE JS parseFloat model — the prefix parse (the pinned cases:
/// plain numbers, the empty string, non-numerics).
fn js_parse_float(s: &str) -> f64 {
    let trimmed = s.trim_start();
    let mut end = 0;
    let bytes = trimmed.as_bytes();
    // optional sign
    let mut i = 0;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    trimmed[..i].parse().unwrap_or(f64::NAN)
}

fn coords(cx: f64, cy: f64, rect: (f64, f64, f64, f64), vb: &str) -> (f64, f64) {
    mouse_to_signature_coords(cx, cy, rect.0, rect.1, rect.2, rect.3, vb, js_parse_float)
}

#[test]
fn unit_standard_scale() {
    // M1: the standard case — viewBox "0 0 100 50", rect 200×100.
    let (x, y) = coords(50.0, 25.0, (0.0, 0.0, 200.0, 100.0), "0 0 100 50");
    assert_eq!(x, 50.0 * (100.0 / 200.0));
    assert_eq!(y, 25.0 * (50.0 / 100.0));
}

#[test]
fn unit_destructuring_skips_first_two_parts() {
    // M2 QUIRK: the `[, , width, height]` destructuring SKIPS the first TWO
    // viewBox parts (the minX/minY origin pair) — "10 20 100 50" takes
    // width=100, height=50 (NOT 10/20).
    let (x, _) = coords(50.0, 25.0, (0.0, 0.0, 200.0, 100.0), "10 20 100 50");
    assert_eq!(x, 50.0 * (100.0 / 200.0));
}

#[test]
fn unit_rect_offset_is_relative() {
    // M3: the client coordinates are RELATIVE to the rect origin — the
    // left/top subtraction precedes the scale.
    let (x, y) = coords(80.0, 90.0, (30.0, 40.0, 100.0, 100.0), "0 0 100 100");
    assert_eq!(x, 50.0);
    assert_eq!(y, 50.0);
}

#[test]
fn unit_scale_factors_independent() {
    // M4: the width and height scale factors are INDEPENDENT ratios.
    let (x, y) = coords(100.0, 100.0, (0.0, 0.0, 400.0, 200.0), "0 0 100 50");
    assert_eq!(x, 25.0);
    assert_eq!(y, 25.0);
}

#[test]
fn unit_missing_parts_nan() {
    // M5 QUIRK: a short viewBox — the missing part models JS
    // parseFloat(undefined) = NaN (the poison flows through the product).
    let (x, y) = coords(50.0, 50.0, (0.0, 0.0, 100.0, 100.0), "0 0");
    assert!(x.is_nan(), "x is NaN");
    assert!(y.is_nan(), "y is NaN");
}

#[test]
fn unit_double_space_empty_part() {
    // M6 QUIRK: the split-on-single-space KEEPS the empty part between the
    // two spaces — the host parse of "" yields NaN (the width), while the
    // height part ("100") parses fine.
    let (x, y) = coords(50.0, 50.0, (0.0, 0.0, 100.0, 100.0), "0 0  100 50");
    assert!(x.is_nan(), "x is NaN (empty part)");
    assert_eq!(y, 50.0);
}

#[test]
fn unit_zero_rect_width_infinity() {
    // M7: the zero rect width → the IEEE division yields Infinity (the
    // JS semantics ride f64).
    let (x, _) = coords(50.0, 50.0, (0.0, 0.0, 0.0, 100.0), "0 0 100 50");
    assert_eq!(x, f64::INFINITY);
}

#[test]
fn unit_zero_times_infinity_nan() {
    // M7b: the zero client delta × Infinity → NaN (the IEEE 0×∞ = NaN).
    let (x, _) = coords(0.0, 0.0, (0.0, 0.0, 0.0, 0.0), "0 0 100 50");
    assert!(x.is_nan(), "x is NaN (0×∞)");
}

#[test]
fn purity_1000_coordinate_matrix() {
    // Purity x1000: the coordinate answers match the independent reference
    // (the split + index selection + the parse) over the spread — stable
    // answers, no drift.
    for i in 0..1000 {
        let cx = (i % 100) as f64;
        let cy = (i % 50) as f64;
        let rect = (
            (i % 10) as f64,
            (i % 7) as f64,
            if i % 13 == 0 {
                0.0
            } else {
                (i % 200 + 1) as f64
            },
            (i % 100 + 1) as f64,
        );
        let vb = match i % 4 {
            0 => "0 0 100 50",
            1 => "10 20 100 100",
            2 => "0 0",
            _ => "1 2 3 4",
        };
        let (x, y) = coords(cx, cy, rect, vb);
        // the reference: split + index 2/3 + the parse + the arithmetic.
        let parts: Vec<f64> = vb.split(' ').map(js_parse_float).collect();
        let w = parts.get(2).copied().unwrap_or(f64::NAN);
        let h = parts.get(3).copied().unwrap_or(f64::NAN);
        let rx = (cx - rect.0) * (w / rect.2);
        let ry = (cy - rect.1) * (h / rect.3);
        let eq = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || a == b;
        assert!(eq(x, rx), "case {i}");
        assert!(eq(y, ry), "case {i}");
    }
}
