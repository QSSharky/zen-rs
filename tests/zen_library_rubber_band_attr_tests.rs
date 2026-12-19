// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room ATTRIBUTION unit: `static #rubberBand(offset,
// dimension, constant)` — `src/zen/library/ZenLibrary.mjs:705-715`
// (Q1369 — size 10): the rubber-band damping (the body is
// VERBATIM-identical to the Q2574 add_swipe::rubber_band port —
// the B322 FUTURE-NOTE: NOT re-ported; this bin attributes the
// row via the shared port — the B321 Q1555 precedent).
// Citation: ZenLibrary.mjs:705 — the queue row Q1369 (own line,
// exact, no range). Pins from probe b323_probe.js (54/54 — Node
// v24 host-language reimplementation; literals from the b322
// probe chain).
use rewritten_rust::zen::spaces::add_swipe::rubber_band;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_default_equals_explicit() {
    // RA1: the default constant (None -> 0.55) == the explicit.
    assert_eq!(
        rubber_band(10.0, 100.0, None),
        rubber_band(10.0, 100.0, Some(0.55))
    );
}

#[test]
fn unit_offset_zero_guard() {
    // RA2: offset === 0 — the guard returns 0.
    assert_eq!(rubber_band(0.0, 100.0, None), 0.0);
}

#[test]
fn unit_dimension_zero_guard() {
    // RA2b: dimension === 0 — the guard returns 0.
    assert_eq!(rubber_band(10.0, 0.0, None), 0.0);
}

#[test]
fn unit_sign_flip() {
    // RA3: the sign flip is EXACT (Math.sign mirror).
    assert_eq!(
        rubber_band(-10.0, 100.0, None),
        -rubber_band(10.0, 100.0, None)
    );
}

#[test]
fn unit_literal_42() {
    // RA4: the probe literal rb(100, 100, 0.55) = 42.30501896195133.
    let got = rubber_band(100.0, 100.0, Some(0.55));
    assert!((got - 42.30501896195133).abs() < 1e-12, "got {got}");
}

#[test]
fn unit_saturation() {
    // RA4 chain: rb(1e6, 100, 0.55) saturates to 100 EXACTLY
    // (the exp underflow — the B322 probe witness).
    assert_eq!(rubber_band(1e6, 100.0, None), 100.0);
}

#[test]
fn unit_purity_x1000() {
    // RA5: the formula is PURE — 1000 runs.
    for _ in 0..1000 {
        assert_eq!(
            rubber_band(10.0, 100.0, None),
            rubber_band(10.0, 100.0, Some(0.55))
        );
    }
}
