// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#whenCutoff()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:254`
// (Q1552 — size 4): the download-list-section cutoff timestamp —
// the JS truthiness on the inherited when-filter day count (null/0/
// NaN → falsy → 0; any other value → `Date.now() - days *
// MS_PER_DAY` — the clock is an INPUT, the B110
// format_relative_time precedent). Citation: ZenLibraryDownloads
// Section.mjs:254 — the queue row Q1552 (own line, exact, no
// range). Pins from probe b190_probe.js P4/Purity (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::when_cutoff;
use std::cell::Cell;

/// The IN-TEST reference — an independent JS-truthiness model (the
/// literal 86400000 is written HERE, not imported).
fn ref_cutoff(days: Option<f64>, now: f64) -> f64 {
    match days {
        Some(d) if !d.is_nan() && d != 0.0 => now - d * 86_400_000.0,
        _ => 0.0,
    }
}

const NOW: f64 = 1_765_400_000_000.0;

#[test]
fn unit_null_is_zero() {
    // P4: null (None — the getter's no-option answer) → 0.
    assert_eq!(when_cutoff(None, NOW), 0.0);
}

#[test]
fn unit_zero_falsy() {
    // P4: 0.0 AND -0.0 are FALSY → 0 (the +0 answer — the JS
    // literal; the sign pin below).
    assert_eq!(when_cutoff(Some(0.0), NOW), 0.0);
    let out = when_cutoff(Some(-0.0), NOW);
    assert_eq!(out, 0.0);
    assert!(out.is_sign_positive(), "the answer is +0 (the JS literal)");
}

#[test]
fn unit_nan_falsy() {
    // P4: NaN is FALSY in JS → 0 (the port's explicit NaN guard —
    // the f64 fidelity model, probe P4).
    assert_eq!(when_cutoff(Some(f64::NAN), NOW), 0.0);
}

#[test]
fn unit_when_days_literals() {
    // P4: the WHEN_DAYS literals (1/7/30 — ZenLibrarySearchSection
    // .mjs:12) — the exact cutoff arithmetic, exact literals.
    assert_eq!(when_cutoff(Some(1.0), NOW), NOW - 86_400_000.0);
    assert_eq!(when_cutoff(Some(7.0), NOW), NOW - 7.0 * 86_400_000.0);
    assert_eq!(when_cutoff(Some(30.0), NOW), NOW - 30.0 * 86_400_000.0);
}

#[test]
fn unit_literal_ms_per_day() {
    // The ported constant is the literal 86400000 (the original
    // exports it, SearchSection.mjs:11 — the B189 PAGE_SIZE
    // precedent).
    assert_eq!(
        rewritten_rust::zen::library::sections::search::MS_PER_DAY,
        86_400_000.0
    );
}

#[test]
fn unit_infinity_edges() {
    // P4: ±Infinity are TRUTHY in JS → the arithmetic runs:
    // now - Inf = -Inf; now - (-Inf) = +Inf (the IEEE model — the
    // B110 format_relative_time precedent).
    assert_eq!(when_cutoff(Some(f64::INFINITY), NOW), f64::NEG_INFINITY);
    assert_eq!(when_cutoff(Some(f64::NEG_INFINITY), NOW), f64::INFINITY);
}

#[test]
fn unit_negative_and_fractional_truthy() {
    // P4: negative and fractional day counts are TRUTHY (!= 0) →
    // the arithmetic runs (unreachable via the getter — pinned as
    // body semantics).
    assert_eq!(when_cutoff(Some(-5.0), NOW), NOW + 5.0 * 86_400_000.0);
    assert_eq!(when_cutoff(Some(0.5), NOW), NOW - 0.5 * 86_400_000.0);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference's for every
    // edge class.
    let cases: Vec<Option<f64>> = vec![
        None,
        Some(0.0),
        Some(-0.0),
        Some(f64::NAN),
        Some(1.0),
        Some(7.0),
        Some(30.0),
        Some(f64::INFINITY),
        Some(f64::NEG_INFINITY),
        Some(-5.0),
        Some(0.5),
    ];
    for days in cases {
        assert_eq!(
            when_cutoff(days, NOW),
            ref_cutoff(days, NOW),
            "days {days:?}"
        );
    }
}

#[test]
fn unit_clock_is_an_input_not_read() {
    // The clock is an INPUT (the original reads Date.now() at call
    // time — the B110 precedent): the same inputs give the same
    // answer regardless of wall time; zero (the probe P4 zero-now
    // edge) included.
    assert_eq!(when_cutoff(Some(1.0), 0.0), -86_400_000.0);
    assert_eq!(when_cutoff(Some(1.0), 0.0), when_cutoff(Some(1.0), 0.0));
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer is exact every round (the
    // port holds no state, no clock reading).
    let calls = Cell::new(0usize);
    for i in 0..1000 {
        let days = if i % 3 == 0 { None } else { Some(7.0) };
        let out = when_cutoff(days, NOW);
        if i % 3 == 0 {
            assert_eq!(out, 0.0);
        } else {
            assert_eq!(out, NOW - 7.0 * 86_400_000.0);
        }
        calls.set(calls.get() + 1);
    }
    assert_eq!(calls.get(), 1000);
}

#[test]
fn security_no_clock_leak() {
    // SECURITY: the port reads NO clock and NO ambient state — the
    // `now_ms` parameter is the ONLY time surface (the determinism
    // pin above); no DOM, no FFI, no panic.
    let a = when_cutoff(Some(30.0), 1.0);
    let b = when_cutoff(Some(30.0), 1.0);
    assert_eq!(a, b);
    assert_eq!(a, 1.0 - 30.0 * 86_400_000.0);
}
