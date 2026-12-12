// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::{arc_color, ArcColor};

fn color(red: f64, green: f64, blue: f64, alpha: Option<f64>) -> ArcColor {
    ArcColor {
        red: Some(red),
        green: Some(green),
        blue: Some(blue),
        alpha,
    }
}

fn reference_channel(value: f64) -> f64 {
    // Independent test reference for
    // `Math.round(Math.min(1, Math.max(0, value)) * 255)`
    // (ZenMigrationUtils.sys.mjs:155-157): explicit min/max comparisons
    // (the `Math.max` then `Math.min` order, NaN passing both) instead of
    // Rust `clamp`; then the same `* 255` and round.
    let bounded = if value.is_nan() {
        value
    } else if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    };
    (bounded * 255.0).round()
}

fn reference_arc_color(color: Option<&ArcColor>) -> Option<[f64; 3]> {
    let color = color?;
    let (red, green, blue) = (color.red?, color.green?, color.blue?);
    match color.alpha {
        Some(alpha) if alpha <= 0.0 => return None,
        _ => {}
    }
    Some([
        reference_channel(red),
        reference_channel(green),
        reference_channel(blue),
    ])
}

fn same_rgb(a: &[f64; 3], b: &[f64; 3]) -> bool {
    a.iter()
        .zip(b.iter())
        .all(|(x, y)| x.is_nan() && y.is_nan() || x == y)
}

#[test]
fn unit_rounds_channels_to_8_bit_values() {
    // Observed contract (`ZenMigrationUtils.sys.mjs:148-157`): each channel
    // clamps to [0, 1], scales * 255, rounds — `1.0` → 255, `0.5` → 128
    // (round(127.5), half up in both languages on the clamped non-negative
    // range), `0.0` → 0. An absent alpha does not null the result.
    let got = arc_color(Some(&color(1.0, 0.5, 0.0, None)));
    assert_eq!(got, Some([255.0, 128.0, 0.0]));
    let got = arc_color(Some(&color(1.0, 0.5, 0.0, Some(1.0))));
    assert_eq!(got, Some([255.0, 128.0, 0.0]));
}

#[test]
fn edge_missing_channel_nulls_the_result() {
    // `channels.every(value => typeof value === "number")` (`:149`): any
    // missing (or non-number, pinned by the carrier type) channel → null.
    // The non-object case (`!color || typeof color !== "object"`, `:145`)
    // is modeled by `None`.
    let missing_red = ArcColor {
        red: None,
        green: Some(0.5),
        blue: Some(0.5),
        alpha: None,
    };
    assert_eq!(arc_color(Some(&missing_red)), None);
    let missing_blue = ArcColor {
        red: Some(0.5),
        green: Some(0.5),
        blue: None,
        alpha: None,
    };
    assert_eq!(arc_color(Some(&missing_blue)), None);
    assert_eq!(arc_color(None), None);
}

#[test]
fn edge_transparent_and_non_numeric_alpha() {
    // `typeof color.alpha === "number" && color.alpha <= 0` (`:152`):
    // `0.0` and negatives → null (fully transparent); `NaN` fails `<= 0`
    // and passes through; an absent alpha skips the check.
    assert_eq!(arc_color(Some(&color(1.0, 1.0, 1.0, Some(0.0)))), None);
    assert_eq!(arc_color(Some(&color(1.0, 1.0, 1.0, Some(-1.0)))), None);
    let with_nan_alpha = arc_color(Some(&color(1.0, 0.5, 0.0, Some(f64::NAN))));
    assert_eq!(with_nan_alpha, Some([255.0, 128.0, 0.0]));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases: Vec<Option<ArcColor>> = vec![
        Some(color(1.0, 0.5, 0.0, None)),
        Some(color(0.0, 0.0, 0.0, Some(0.25))),
        Some(color(-0.5, 1.5, 0.5, Some(-3.0))),
        Some(ArcColor {
            red: Some(f64::NAN),
            green: Some(1.0),
            blue: None,
            alpha: Some(1.0),
        }),
        None,
    ];
    for case in &cases {
        let got = arc_color(case.as_ref());
        let expected = reference_arc_color(case.as_ref());
        let shapes_match = match (&got, &expected) {
            (Some(_), Some(_)) => true,
            (None, None) => true,
            _ => false,
        };
        assert!(shapes_match, "shape mismatch: {:?} vs {:?}", got, expected);
        if let (Some(a), Some(b)) = (&got, &expected) {
            assert!(same_rgb(a, b), "{:?} vs {:?}", a, b);
        }
    }
}

#[test]
fn edge_extreme_finite_and_nan_channels() {
    // `typeof NaN === "number"` admits NaN/±Infinity through the channels
    // check (`:149`); the clamp maps ±Inf to 1/0 (as JS `Math.min`/`Math.max`
    // do) and NaN passes through the clamp and the round (verified:
    // `clamp(NaN) = NaN`, `round(NaN) = NaN`).
    let got = arc_color(Some(&color(f64::NEG_INFINITY, f64::INFINITY, 0.5, None)));
    assert_eq!(got, Some([0.0, 255.0, 128.0]));
    let got = arc_color(Some(&color(f64::NAN, 1.0, 1.0, None)));
    let nan_result = match got {
        Some(rgb) => rgb,
        None => {
            assert!(false, "NaN channel must not null the result");
            [0.0, 0.0, 0.0]
        }
    };
    assert!(nan_result[0].is_nan());
    assert_eq!(nan_result[1], 255.0);
    assert_eq!(nan_result[2], 255.0);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier holds numbers only (inert strings are not
    // representable, pinned by the carrier type); the unit is a pure numeric
    // map with no string input, no DOM, no FFI, no command execution, no
    // panic. The caller side (`:202` `const color = arcColor(candidate);`)
    // is a separate position.
    assert_eq!(arc_color(None), None);
    let got = arc_color(Some(&color(0.25, 0.5, 0.75, Some(0.5))));
    assert_eq!(got, Some([64.0, 128.0, 191.0]));
}
