// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::downloads::{
    clean_box_animation_state, BoxAnimationElement, BoxAnimationState,
};

// Pins from probe b412_probe.js S1-S8 + I2 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenDownloadAnimation.mjs:506 — the queue row Q1019 (exact line, no
// ranges). The clearTimeout DOM-timer FFI rides the clear_timeout seam.

fn state(
    el: Option<BoxAnimationElement>,
    timeout: Option<u64>,
    running: bool,
) -> BoxAnimationState {
    BoxAnimationState {
        element: el,
        timeout_id: timeout,
        is_running: running,
    }
}

#[test]
fn unit_full_clear() {
    // JS :507-512 — the full state: element/timeout/running all cleared;
    // clear_timeout ×1 with the exact id (S1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_clear = Rc::clone(&log);
    let mut st = state(Some(BoxAnimationElement), Some(42), true);
    clean_box_animation_state(&mut st, move |id| log_clear.borrow_mut().push(id));
    assert_eq!(st.element, None);
    assert_eq!(st.timeout_id, None);
    assert_eq!(st.is_running, false);
    assert_eq!(*log.borrow(), vec![42u64]);
}

#[test]
fn unit_null_timeout_gate_no_call() {
    // JS :508 — the truthy gate: None (= null id) → 0 calls; the OTHER
    // fields still clear (S2 — the element leg :507 is unconditional).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_clear = Rc::clone(&log);
    let mut st = state(Some(BoxAnimationElement), None, true);
    clean_box_animation_state(&mut st, move |id| log_clear.borrow_mut().push(id));
    assert!(log.borrow().is_empty());
    assert_eq!(st.element, None);
    assert_eq!(st.is_running, false);
}

#[test]
fn unit_null_element_ok() {
    // JS :507 — the element leg tolerates the nullish element (no throw);
    // the timeout leg still fires (S3).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_clear = Rc::clone(&log);
    let mut st = state(None, Some(7), false);
    clean_box_animation_state(&mut st, move |id| log_clear.borrow_mut().push(id));
    assert_eq!(*log.borrow(), vec![7u64]);
    assert_eq!(st.element, None);
}

#[test]
fn behavioral_idempotent_running() {
    // JS :512 — is_running already false → stays false (the assignment
    // is total; S4 idempotence).
    let mut st = state(None, None, false);
    clean_box_animation_state(&mut st, |_| {});
    assert_eq!(st.is_running, false);
}

#[test]
fn edge_zero_id_fires_rust_side() {
    // QUIRK S5 (recorded NOT fixed): the JS truthy gate `if (0)` SKIPS
    // the id 0 (falsy); the Rust Option gate FIRES on Some(0) — the
    // host contract maps the absent handle to None, so a 0-id only
    // arrives if the host explicitly carries it. The Rust leg is pinned
    // here: the seam fires with 0 + the id nulls.
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_clear = Rc::clone(&log);
    let mut st = state(None, Some(0), true);
    clean_box_animation_state(&mut st, move |id| log_clear.borrow_mut().push(id));
    assert_eq!(*log.borrow(), vec![0u64]);
    assert_eq!(st.timeout_id, None);
}

#[test]
fn behavioral_repeated_calls_no_double() {
    // JS :508-511 — the second call sees the nulled timeout → 0 extra
    // clears (S6: the gate reads the CURRENT state — no latching).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_clear = Rc::clone(&log);
    let mut st = state(Some(BoxAnimationElement), Some(5), true);
    let log_second = Rc::clone(&log_clear);
    clean_box_animation_state(&mut st, move |id| log_clear.borrow_mut().push(id));
    clean_box_animation_state(&mut st, move |id| log_second.borrow_mut().push(id));
    assert_eq!(*log.borrow(), vec![5u64]);
}

#[test]
fn unit_clear_receives_exact_id() {
    // The seam identity pin (S7): the clear_timeout seam receives the
    // EXACT carrier id (no transform).
    let seen = Rc::new(RefCell::new(Vec::new()));
    let seen_clone = Rc::clone(&seen);
    let mut st = state(None, Some(999), true);
    clean_box_animation_state(&mut st, move |id| seen_clone.borrow_mut().push(id));
    assert_eq!(*seen.borrow(), vec![999u64]);
}

#[test]
fn unit_element_cleared_independent_of_timeout() {
    // JS :507 vs :508 — the element leg is INDEPENDENT of the timeout
    // gate: element clears even when the gate skips (S8).
    let mut st = state(Some(BoxAnimationElement), None, true);
    clean_box_animation_state(&mut st, |_| {});
    assert_eq!(st.element, None);
    assert_eq!(st.is_running, false);
}

#[test]
fn unit_default_mirrors_js_initializers() {
    // I2 — the carrier Default mirrors the class field initializers
    // (:77-79: null / null / false) VERBATIM.
    let st = BoxAnimationState::default();
    assert_eq!(st.element, None);
    assert_eq!(st.timeout_id, None);
    assert_eq!(st.is_running, false);
}
