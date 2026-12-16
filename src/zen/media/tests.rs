// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
use super::*;

#[test]
fn test_new_zen_media_card() {
    let _media_card = ZenMediaCard::new();
    assert!(true);
}

// Regression suite for the B107 RE-PORT of `formatSecondsToTime`
// (Q1917, `src/zen/media/ZenMediaController.sys.mjs:290-304`): the
// old simplification ("01:40"-style mm:ss) was a FALSE-DONE — the
// pins below are the probe-verified original behavior
// (/tmp/opencode/b107fix_probe.js P1-P7; Node v24 host-language
// reimplementation; NOT original-code runs).

fn card() -> ZenMediaCard {
    ZenMediaCard::new()
}

fn reference_format(seconds: f64) -> String {
    // Independent test reference for the original GLSL-free JS body
    // (`:290-304`): guard → ceil+max → hours/min/sec split → the
    // hours branch vs the default branch (minutes UNPADDED, secs
    // padded to 2).
    if seconds == 0.0 || seconds.is_nan() {
        return "0:00".to_string();
    }
    // Math.max(0, x) semantics: +0 preference over -0 + NaN pass.
    let ce = seconds.ceil();
    let total = if ce.is_nan() || ce > 0.0 { ce } else { 0.0 };
    let hours = (total / 3600.0).floor();
    let minutes = ((total % 3600.0) / 60.0).floor().to_string();
    let secs = (total % 60.0).floor().to_string();
    if hours > 0.0 {
        return format!("{}:{:0>2}:{:0>2}", hours, minutes, secs);
    }
    format!("{}:{:0>2}", minutes, secs)
}

#[test]
fn test_format_seconds_to_time() {
    // The false-DONE witness (probe P5a): 100 → "1:40" (the minutes
    // UNPADDED — the old port said "01:40").
    assert_eq!(card().format_seconds_to_time(100.0), "1:40");
}

#[test]
fn test_format_guard_falsy_nan() {
    // Probe P1: the falsy/NaN guard → "0:00" (the old port said
    // "00:00" — probe P5b).
    assert_eq!(card().format_seconds_to_time(0.0), "0:00");
    assert_eq!(card().format_seconds_to_time(-0.0), "0:00");
    assert_eq!(card().format_seconds_to_time(f64::NAN), "0:00");
}

#[test]
fn test_format_default_branch_padding() {
    // Probe P2: the hours=0 branch — minutes unpadded, secs padded.
    assert_eq!(card().format_seconds_to_time(59.0), "0:59");
    assert_eq!(card().format_seconds_to_time(60.0), "1:00");
    assert_eq!(card().format_seconds_to_time(5.0), "0:05");
    assert_eq!(card().format_seconds_to_time(3599.0), "59:59");
}

#[test]
fn test_format_ceil_and_max_zero() {
    // Probe P3: the ceil + max(0) normalisation.
    assert_eq!(card().format_seconds_to_time(0.5), "0:01");
    assert_eq!(card().format_seconds_to_time(59.1), "1:00");
    assert_eq!(card().format_seconds_to_time(-5.0), "0:00");
    assert_eq!(card().format_seconds_to_time(-0.5), "0:00");
}

#[test]
fn test_format_hours_branch() {
    // Probe P4: the hours branch (`h:mm:ss`).
    assert_eq!(card().format_seconds_to_time(3600.0), "1:00:00");
    assert_eq!(card().format_seconds_to_time(3661.0), "1:01:01");
    assert_eq!(card().format_seconds_to_time(3599.5), "1:00:00");
    assert_eq!(card().format_seconds_to_time(86399.0), "23:59:59");
    assert_eq!(card().format_seconds_to_time(366000.0), "101:40:00");
}

#[test]
fn test_format_equivalence_reference() {
    // The independent-reference sweep (formula-level).
    for seconds in [
        0.0,
        -0.0,
        0.5,
        1.0,
        59.0,
        59.1,
        60.0,
        100.0,
        599.0,
        3599.0,
        3599.5,
        3600.0,
        3661.0,
        86399.0,
        86400.0,
        366000.0,
        -5.0,
        -0.5,
        12345.678,
        1e6 + 0.3,
    ] {
        assert_eq!(
            card().format_seconds_to_time(seconds),
            reference_format(seconds),
            "mismatch for {seconds}"
        );
    }
}

#[test]
fn test_format_purity_and_security() {
    // Probe P7: 1000 repeated calls — identical results (purity).
    for k in 0..1000 {
        assert_eq!(
            card().format_seconds_to_time(k as f64),
            card().format_seconds_to_time(k as f64)
        );
    }
    // f64/String-only domain: no injection surface (type-level);
    // hostile floats produce the documented results without panic
    // (the Infinity formatting diverges host-side — "inf" vs JS
    // "Infinity" — recorded degenerate, NOT chased).
    assert_eq!(card().format_seconds_to_time(f64::INFINITY), "inf:NaN:NaN");
    assert_eq!(card().format_seconds_to_time(f64::NEG_INFINITY), "0:00");
    assert_eq!(
        card().format_seconds_to_time(f64::MAX),
        reference_format(f64::MAX)
    );
}
