// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#now()` — the leading-`#` private
// convention DROPPED (B171) —
// `src/zen/common/sys/ZenPGOTraining.sys.mjs:291` (Q0887 — size 3):
// `return this.#window.performance.now();` — pure f64 forwarder.
// Citation: ZenPGOTraining.sys.mjs:291 — the queue row Q0887 (own
// line, exact, no range). Pins from probe b205_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::now;
use std::cell::Cell;

/// The IN-TEST reference — an independent forwarder model.
fn ref_now(value: f64) -> f64 {
    // JS: return this.#window.performance.now(); — the host reads.
    value
}

#[test]
fn unit_forwards_value() {
    // P1: the seam's value returns unchanged (no arithmetic).
    assert_eq!(now(|| 12.5), 12.5);
}

#[test]
fn unit_zero_forwards() {
    // P1: the zero clock value passes as-is (no falsy quirk).
    assert_eq!(now(|| 0.0), 0.0);
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one clock read out (no caching).
    let calls = Cell::new(0);
    now(|| {
        calls.set(calls.get() + 1);
        1.0
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_fractional_precision_preserved() {
    // The forwarder preserves the f64 bits exactly (the port
    // performs NO rounding — the host owns the precision).
    let value = 1234.567890123;
    assert_eq!(now(move || value), value);
    let tiny = f64::from(1e-9);
    assert_eq!(now(move || tiny), tiny);
}

#[test]
fn unit_security_extreme_values_no_panic() {
    // Security pin: extreme f64 values (MAX / MIN / subnormal) pass
    // cleanly (the port performs no arithmetic).
    assert_eq!(now(|| f64::MAX), f64::MAX);
    assert_eq!(now(|| f64::MIN), f64::MIN);
    assert_eq!(now(|| f64::from(5e-324)), 5e-324);
}

#[test]
fn family_pair_forwarding_shape() {
    // Family pin: the ambient-read forwarding family — the B204
    // browser_background_element port forwards the u64 handle domain;
    // this port forwards the f64 clock domain (witness: both return
    // the seam's value unchanged).
    let handle = rewritten_rust::zen::spaces::browser_background_element(|| 5);
    assert_eq!(handle, 5);
    let clock = now(|| 7.5);
    assert_eq!(clock, 7.5);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let value = (i as f64) / 4.0 + 0.25;
        assert_eq!(now(move || value), ref_now(value), "case {i}");
    }
}
