// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `set_ignore_all` — tracker_ops.rs.
// `src/zen/sync/ZenSpacesSync.sys.mjs:89` (Q2902): the ignoreAll
// setter — the identity write of the tracker's own `_ignoreAll`
// field. Probe b352_probe.js S1-S7. The queue canonical `ignore_all`
// is shared with the getter head (Q2901 — collision x2); this row
// confirmed DONE via the audit similarity-winner pass (unique
// candidate >= 0.60; body-sim=0.65 — FINDINGS record), NOT via the
// getter import edge (the getter sibling is exercised in its own
// bin, G5/G6 coupling pins).
use rewritten_rust::zen::sync::tracker_ops::set_ignore_all;

fn run_set_ignore_all(ignore_all: &mut bool, value: bool) {
    set_ignore_all(ignore_all, value)
}

#[test]
fn unit_set_true() {
    // S1 — the write lands verbatim.
    let mut state = false;
    run_set_ignore_all(&mut state, true);
    assert!(state);
}

#[test]
fn unit_set_false() {
    // S2 — the clear lands verbatim.
    let mut state = true;
    run_set_ignore_all(&mut state, false);
    assert!(!state);
}

#[test]
fn unit_overwrite_cycle() {
    // S3 — true/false/true cycle: the last write wins.
    let mut state = false;
    run_set_ignore_all(&mut state, true);
    run_set_ignore_all(&mut state, false);
    run_set_ignore_all(&mut state, true);
    assert!(state);
}

#[test]
fn behavioral_idempotent_same_value() {
    // S4 — writing the same value twice: no drift.
    let mut state = true;
    run_set_ignore_all(&mut state, true);
    run_set_ignore_all(&mut state, true);
    assert!(state);
}

#[test]
fn edge_write_is_the_only_effect() {
    // S5 — the setter returns () and touches nothing else (the
    // carrier IS the field — the write is the whole effect).
    let mut state = false;
    run_set_ignore_all(&mut state, true);
    assert!(state);
    run_set_ignore_all(&mut state, false);
    assert!(!state);
}

#[test]
fn family_unit_return_contract() {
    // S6 — the JS setter returns undefined; the Rust port returns
    // () — the call site observes no value in both languages.
    let mut state = false;
    let result: () = run_set_ignore_all(&mut state, true);
    let _ = result;
}

#[test]
fn purity_1000_writes() {
    // S7 — 1000 alternating writes: the field tracks the last one.
    let mut state = false;
    for i in 0..1000 {
        run_set_ignore_all(&mut state, i % 2 == 0);
        assert_eq!(state, i % 2 == 0);
    }
}
