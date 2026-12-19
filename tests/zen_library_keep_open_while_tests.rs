// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `keepOpenWhile(openTab)` —
// `src/zen/library/ZenLibrary.mjs:990-997` (Q1386 — size 8):
// the try/FINALLY wrapper (the state write + the resetting
// delegation). Citation: ZenLibrary.mjs:990 — the queue row
// Q1386 (own line, exact, no range). Pins from probe
// b323_probe.js (54/54 — Node v24 host-language
// reimplementation). LESSON-80 NOTE: the legs capture their
// OWN RefCell — the `&mut bool` state is observed AFTER the
// call (the zen_sessionstore_init_tests precedent — a live
// read inside the leg would be E0502); the write-before-leg
// order is pinned by the probe KW3a (the JS mirror).
use rewritten_rust::zen::library::zen_library::keep_open_while;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_ok_result_propagates() {
    // KW1: a successful leg — the Ok result propagates.
    let mut keeping_open = false;
    let result = keep_open_while(&mut keeping_open, || Ok(()));
    assert!(result.is_ok());
}

#[test]
fn unit_state_reset_after_ok() {
    // KW1c: keepingOpen is FALSE after a successful call.
    let mut keeping_open = false;
    let _ = keep_open_while(&mut keeping_open, || Ok(()));
    assert!(!keeping_open);
}

#[test]
fn unit_leg_fires_once() {
    // KW1 chain: the openTab leg fires EXACTLY once.
    let mut keeping_open = false;
    let fired = RefCell::new(0usize);
    let _ = keep_open_while(&mut keeping_open, || {
        *fired.borrow_mut() += 1;
        Ok(())
    });
    assert_eq!(*fired.borrow(), 1);
}

#[test]
fn unit_throw_err_propagates() {
    // KW2a: a throwing leg — the Err payload propagates
    // VERBATIM (the welcome_ops throw-seam precedent).
    let mut keeping_open = false;
    let result = keep_open_while(&mut keeping_open, || Err("boom".to_string()));
    assert_eq!(result, Err("boom".to_string()));
}

#[test]
fn unit_finally_resets_on_throw() {
    // KW2b: THE FINALLY — the reset runs even when the leg
    // throws (unconditional).
    let mut keeping_open = false;
    let _ = keep_open_while(&mut keeping_open, || Err("boom".to_string()));
    assert!(!keeping_open);
}

#[test]
fn unit_state_cycle_from_true() {
    // KW3: starting from TRUE — the cycle still ends FALSE
    // (the write-true-then-false order).
    let mut keeping_open = true;
    let _ = keep_open_while(&mut keeping_open, || Ok(()));
    assert!(!keeping_open);
}

#[test]
fn unit_err_payload_verbatim() {
    // KW2a chain: a long payload passes through unchanged.
    let mut keeping_open = false;
    let payload = "tab open failed: corner case".to_string();
    let result = keep_open_while(&mut keeping_open, || Err(payload.clone()));
    assert_eq!(result, Err(payload));
}

#[test]
fn unit_purity_x1000() {
    // KW4: the wrapper is PURE per leg — 1000 alternating
    // ok/throw runs.
    for i in 0..1000 {
        let mut keeping_open = false;
        let result = if i % 2 == 0 {
            keep_open_while(&mut keeping_open, || Ok(()))
        } else {
            keep_open_while(&mut keeping_open, || Err("x".to_string()))
        };
        assert!(!keeping_open);
        assert_eq!(result.is_ok(), i % 2 == 0);
    }
}
