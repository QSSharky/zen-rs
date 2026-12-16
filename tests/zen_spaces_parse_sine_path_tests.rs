// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `parseSinePath` —
// `src/zen/spaces/ZenGradientGenerator.mjs:101` (Q2395): the
// module-level sine-path parser ([MCL]\s*[\d\s.\-,]+ global match →
// per-command coordinate split → M/C/L WavePoint pushes; the C length
// guard counts the empty split tokens). Probe pins
// (/tmp/opencode/b098_probe.js R1–R6 raw-engine + P1–P13 mirror;
// Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{interpolate_wave_path, parse_sine_path, WavePoint};

fn is_nan(v: f64) -> bool {
    v.is_nan()
}

#[test]
fn unit_no_match_returns_empty() {
    // Probe P1/R1: no match → null → the EMPTY point list (bare "M",
    // lowercase commands, junk letters — the class needs ≥1 char).
    for input in ["", "abc", "M", "m1,2", "xyz", "  ,  "] {
        assert!(parse_sine_path(input).is_empty(), "input={input:?}");
    }
}

#[test]
fn branch_m_command_basic() {
    // Probe P2/P11: the M branch — comma and space forms agree;
    // negatives pass through; trailing junk stops the class run.
    assert_eq!(
        parse_sine_path("M10,20"),
        vec![WavePoint::M { x: 10.0, y: 20.0 }]
    );
    assert_eq!(
        parse_sine_path("M 10 20"),
        vec![WavePoint::M { x: 10.0, y: 20.0 }]
    );
    assert_eq!(
        parse_sine_path("M-10,-20"),
        vec![WavePoint::M { x: -10.0, y: -20.0 }]
    );
    assert_eq!(
        parse_sine_path("M10,20abc"),
        vec![WavePoint::M { x: 10.0, y: 20.0 }]
    );
}

#[test]
fn branch_c_command_valid() {
    // Probe P4/P4b/P11: the C branch — 6 coords → ONE point; 12 →
    // TWO points in order; inner space/comma mixes split identically.
    let one = parse_sine_path("C1,2,3,4,5,6");
    assert_eq!(
        one,
        vec![WavePoint::C {
            x1: 1.0,
            y1: 2.0,
            x2: 3.0,
            y2: 4.0,
            x: 5.0,
            y: 6.0,
        }]
    );
    let two = parse_sine_path("C1,2,3,4,5,6,7,8,9,10,11,12");
    assert_eq!(two.len(), 2);
    assert_eq!(
        two[1],
        WavePoint::C {
            x1: 7.0,
            y1: 8.0,
            x2: 9.0,
            y2: 10.0,
            x: 11.0,
            y: 12.0,
        }
    );
    assert_eq!(parse_sine_path("C1 2,3 4,5,6"), one);
}

#[test]
fn branch_c_command_length_guard() {
    // Probe P5: the length guard (≥6 AND %6==0) — 5 coords SKIP; 7
    // coords SKIP; the TRAILING-COMMA QUIRK: "C1,2,3,4,5,6," splits
    // into 7 tokens (the empty last one COUNTS) → 7 % 6 ≠ 0 → SKIP.
    assert!(parse_sine_path("C1,2,3,4,5").is_empty());
    assert!(parse_sine_path("C1,2,3,4,5,6,7").is_empty());
    assert!(parse_sine_path("C1,2,3,4,5,6,").is_empty());
}

#[test]
fn branch_l_command_basic() {
    // Probe P3: the L branch — verbatim two-coordinate push.
    assert_eq!(
        parse_sine_path("L30,40"),
        vec![WavePoint::L { x: 30.0, y: 40.0 }]
    );
}

#[test]
fn edge_empty_tokens_are_zeros() {
    // Probe P6/R3 QUIRK: leading/trailing separator runs yield EMPTY
    // tokens → Number("") === 0: "M10," → [10, 0]; "M,,20" → [0, 20]
    // (the run ",," is ONE boundary); "M," → [0, 0].
    assert_eq!(
        parse_sine_path("M10,"),
        vec![WavePoint::M { x: 10.0, y: 0.0 }]
    );
    assert_eq!(
        parse_sine_path("M,,20"),
        vec![WavePoint::M { x: 0.0, y: 20.0 }]
    );
    assert_eq!(parse_sine_path("M,"), vec![WavePoint::M { x: 0.0, y: 0.0 }]);
}

#[test]
fn edge_whitespace_only_command_y_is_undefined_as_nan() {
    // Probe P7/R2 QUIRK: a whitespace-only run DOES match ("M "/"L ")
    // — trim leaves "" → coords [0] → coords[1] is UNDEFINED. The
    // WavePoint mirror represents undefined as NaN (the consumer only
    // does arithmetic — FINDINGS B098). NaN ≠ NaN: matches!-style pin.
    let l = parse_sine_path("L ");
    assert!(matches!(l.as_slice(), [WavePoint::L { x, y }] if *x == 0.0 && is_nan(*y)));
    let m = parse_sine_path("M ");
    assert!(matches!(m.as_slice(), [WavePoint::M { x, y }] if *x == 0.0 && is_nan(*y)));
    let m5 = parse_sine_path("M 5");
    assert!(matches!(m5.as_slice(), [WavePoint::M { x, y }] if *x == 5.0 && is_nan(*y)));
}

#[test]
fn edge_number_grammar_tokens() {
    // Probe P8/R4: the Number grammar on the token domain — "1.2.3"
    // → NaN; bare "-" → NaN; ".5"/"5." → 0.5/5 (Rust parse agrees).
    let a = parse_sine_path("M1.2.3,4");
    assert!(matches!(a.as_slice(), [WavePoint::M { x, y }] if is_nan(*x) && *y == 4.0));
    let b = parse_sine_path("M-,5");
    assert!(matches!(b.as_slice(), [WavePoint::M { x, y }] if is_nan(*x) && *y == 5.0));
    assert_eq!(
        parse_sine_path("M.5,.5"),
        vec![WavePoint::M { x: 0.5, y: 0.5 }]
    );
    assert_eq!(
        parse_sine_path("M5.,5"),
        vec![WavePoint::M { x: 5.0, y: 5.0 }]
    );
}

#[test]
fn edge_negative_zero_and_overflow_infinity() {
    // Probe P9/R5: "-0" keeps the negative zero SIGN (bit-level pin —
    // f64 equality would hide it); a 400-digit integer overflows to
    // +Infinity (and the negative form to -Infinity) — NOT NaN.
    let z = parse_sine_path("M-0,5");
    assert!(matches!(z.as_slice(), [WavePoint::M { x, y }]
        if x.to_bits() == (-0.0f64).to_bits() && *y == 5.0));
    let big = parse_sine_path(&format!("M{},1", "9".repeat(400)));
    assert!(matches!(big.as_slice(), [WavePoint::M { x, y }]
        if x.is_infinite() && x.is_sign_positive() && *y == 1.0));
    let big_neg = parse_sine_path(&format!("M-{},1", "9".repeat(400)));
    assert!(matches!(big_neg.as_slice(), [WavePoint::M { x, y }]
        if x.is_infinite() && x.is_sign_negative() && *y == 1.0));
}

#[test]
fn unit_letter_runs_and_command_order() {
    // Probe R6/P10b QUIRK: "ML3,4" — M alone has no class run (no
    // match), L takes the run → ONE L point. P10: command order is
    // preserved; junk letters are skipped; mixed M/C sequences parse.
    assert_eq!(
        parse_sine_path("ML3,4"),
        vec![WavePoint::L { x: 3.0, y: 4.0 }]
    );
    let order = parse_sine_path("M1,2L3,4M5,6");
    assert_eq!(
        order,
        vec![
            WavePoint::M { x: 1.0, y: 2.0 },
            WavePoint::L { x: 3.0, y: 4.0 },
            WavePoint::M { x: 5.0, y: 6.0 },
        ]
    );
    let mixed = parse_sine_path("xyzM1,2C3,4,5,6,7,8");
    assert_eq!(mixed.len(), 2);
    assert_eq!(mixed[0], WavePoint::M { x: 1.0, y: 2.0 });
}

#[test]
fn purity_repeated_calls_fresh_and_equal() {
    // Probe P12: the parser is PURE — repeated calls deep-equal, the
    // Vec is fresh per call (no shared state; the :188 field
    // initializer owns the caller side).
    let input = "M1,2C3,4,5,6,7,8L9,10";
    let first = parse_sine_path(input);
    let second = parse_sine_path(input);
    assert_eq!(first, second);
    assert_eq!(first.len(), 3);
    let mut third = parse_sine_path(input);
    third.clear();
    assert_eq!(first.len(), 3, "the earlier call's list is independent");
}

#[test]
fn security_long_junk_terminates() {
    // Probe P13: long junk input (10k letters, 5k commas, a 1000-digit
    // integer) — total, no panic, correct first point; the overflow
    // digit run maps to +Infinity (R5), not a crash.
    let junk = format!("{}M1,2{}", "x".repeat(10000), ",".repeat(5000));
    let parsed = parse_sine_path(&junk);
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0], WavePoint::M { x: 1.0, y: 2.0 });
    let huge = parse_sine_path(&format!("M{}", "9".repeat(1000)));
    assert!(matches!(huge.as_slice(), [WavePoint::M { x, y }] if x.is_infinite() && is_nan(*y)));
}

#[test]
fn family_parse_then_interpolate_wave_path() {
    // The :188 → :2512 consumption: the parsed points feed
    // interpolate_wave_path — M y=0 at t=0.5 interpolates around the
    // 27.3 reference to 13.65 (the B093 I1-verified arithmetic); the
    // L segment stays VERBATIM (the B093 L-verbatim quirk).
    let points = parse_sine_path("M0,0L100,40");
    let out = interpolate_wave_path("M 0 27.3 L 100 40", "M 0 0 L 100 40", &points, 0.5);
    assert_eq!(out, "M 0 13.65 L 100 40");
}
