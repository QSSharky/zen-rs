// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `ignore_all` — tracker_ops.rs.
// `src/zen/sync/ZenSpacesSync.sys.mjs:85` (Q2901): the ignoreAll
// getter — the identity read of the tracker's own `_ignoreAll`
// field. Probe b352_probe.js G1-G7. The setter sibling
// `set_ignore_all` (Q2902) is imported for the coupling pins
// (G5/G6 — the read-after-write legs); the setter row confirmed
// DONE via the audit similarity-winner pass (body-sim — FINDINGS).
use rewritten_rust::zen::sync::tracker_ops::{ignore_all, set_ignore_all};

fn run_ignore_all(ignore_all: &bool) -> bool {
    rewritten_rust::zen::sync::tracker_ops::ignore_all(ignore_all)
}

#[test]
fn unit_identity_read_true_and_false() {
    // G1/G2 — the getter returns the field verbatim.
    assert_eq!(run_ignore_all(&false), false);
    assert_eq!(run_ignore_all(&true), true);
}

#[test]
fn unit_repeated_read_is_identity() {
    // G3 — repeated reads answer the same value.
    let state = true;
    assert_eq!(
        [run_ignore_all(&state), run_ignore_all(&state)],
        [true, true]
    );
}

#[test]
fn behavioral_read_does_not_mutate() {
    // G4 — the read leaves the field untouched (true stays true).
    let mut state = true;
    let _ = run_ignore_all(&mut state);
    assert!(state);
}

#[test]
fn edge_read_after_setter_write() {
    // G5 — the setter write is observable through the getter.
    let mut state = false;
    set_ignore_all(&mut state, true);
    assert_eq!(run_ignore_all(&state), true);
}

#[test]
fn edge_read_after_setter_clear() {
    // G6 — the setter clear is observable through the getter.
    let mut state = true;
    set_ignore_all(&mut state, false);
    assert_eq!(run_ignore_all(&state), false);
}

#[test]
fn family_zero_control_fresh_field() {
    // G7 — the class-field initial value (false) reads as false.
    assert_eq!(run_ignore_all(&false), false);
}

#[test]
fn purity_1000_calls() {
    // G3-variant — 1000 reads: same value, no drift, no mutation.
    let state = true;
    for _ in 0..1000 {
        assert_eq!(run_ignore_all(&state), true);
    }
    assert!(state);
}
