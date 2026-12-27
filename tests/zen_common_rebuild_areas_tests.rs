// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B247 (2026-12-27): backs queue Q0851 rebuildAreas --
// original src/zen/common/modules/ZenVerticalTabsManager.mjs:672
// (the object-literal method `rebuildAreas()`). Ground truth:
// probe b247_probe.js 7/7 (this file backs pins P1.1-P1.7).
// Complexity 5 <= 20 -- the floor-7 test set (the GOAL section 3
// rule); the pins fold 1:1 (exactly-once fire, the strict true
// flag, the arity-1 seam, purity, never-false, stability, the
// unit return).
// NOTE (t3/t7): the ARITY-1 witness and the UNIT-return witness
// are STATIC in Rust -- the seam signature `impl FnOnce(bool)`
// and the unit binding admit only the one-arg / no-return shapes.
// State: plain Vec log (the toggle_expand test-bin precedent --
// ONE closure per variable).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::rebuild_areas;

type Log = Vec<bool>;

/// Runs the port once; the seam records each received flag.
fn run_port(log: &mut Log) {
    rebuild_areas(|flag| log.push(flag));
}

#[test]
fn t1_seam_fires_exactly_once() {
    // P1.1: the seam fires EXACTLY ONCE per call.
    let mut log: Log = Vec::new();
    run_port(&mut log);
    assert_eq!(log.len(), 1);
}

#[test]
fn t2_flag_is_true_strict() {
    // P1.2: the flag is EXACTLY `true` (strict boolean; the
    // port-owned literal -- no other value passes).
    let mut log: Log = Vec::new();
    run_port(&mut log);
    assert_eq!(log[0], true);
}

#[test]
fn t3_seam_arity_one() {
    // P1.3: ARITY 1 -- the seam signature `impl FnOnce(bool)`
    // admits EXACTLY one argument (static witness: zero-arg or
    // two-arg shapes would not compile); the log equals [true].
    let mut log: Log = Vec::new();
    run_port(&mut log);
    assert_eq!(log, vec![true]);
}

#[test]
fn t4_purity_two_calls() {
    // P1.4: the port holds NO hidden state; two independent calls
    // double the fire count.
    let mut log: Log = Vec::new();
    run_port(&mut log);
    run_port(&mut log);
    assert_eq!(log, vec![true, true]);
}

#[test]
fn t5_never_passes_false() {
    // P1.5: the port NEVER passes `false` -- the literal overrides
    // the callee default `false` (CustomizableUI-sys-mjs.patch:139-140).
    let mut log: Log = Vec::new();
    run_port(&mut log);
    for flag in &log {
        assert_ne!(*flag, false);
    }
}

#[test]
fn t6_stability_identical_logs() {
    // P1.6: repeated calls produce IDENTICAL logs.
    let mut a: Log = Vec::new();
    let mut b: Log = Vec::new();
    run_port(&mut a);
    run_port(&mut b);
    assert_eq!(a, b);
}

#[test]
fn t7_returns_unit_no_propagation() {
    // P1.7: the JS method RETURNS NOTHING -- the port returns `()`
    // (the callee's return value does NOT propagate; typed witness:
    // the unit binding admits only the no-value shape).
    let mut log: Log = Vec::new();
    let result: () = rebuild_areas(|flag| log.push(flag));
    assert_eq!(result, ());
    assert_eq!(log, vec![true]);
}
