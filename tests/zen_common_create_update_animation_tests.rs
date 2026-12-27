// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B252 (2026-12-27): backs queue Q0774 createUpdateAnimation --
// original src/zen/common/modules/ZenStartup.mjs:222 (method
// body :222-225). Ground truth: probe b252_probe.js 7/7 (this
// file backs pins P1.1-P1.7). Size 4 <= 20 -- the floor-7 set
// stands alone (no switch/match in the body, GOAL section 3
// per-branch rule not engaged). The pins fold 1:1 (both seams
// fire exactly once, the STRICT source order check-before-
// create, the carrier pass-through of the :224 await-on-
// opaque-handle, statelessness across calls, exclusivity of
// effects, call independence, the carrier marker contract).
// State: plain &RefCell witness -- the port's seams are
// impl FnOnce consumed INSIDE the call (NO 'static bound,
// unlike the B251 boxed-continuation seams), so the closures
// borrow the witness directly (the B246 t4 pattern -- the Rc
// clones of B241/B251 are NOT needed here).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::{create_update_animation, UpdateAnimationPromise};
use std::cell::RefCell;

struct Witness {
    events: Vec<String>,
}

fn witness() -> RefCell<Witness> {
    RefCell::new(Witness { events: Vec::new() })
}

/// Runs the port once against a shared witness; BOTH seam
/// closures are BUILT HERE and consumed by the call (the
/// B248/B249/B250 run_port pattern; the B246 &RefCell shape --
/// no owned clones required).
fn run_port(w: &RefCell<Witness>) {
    // The port is #[must_use] (the B010 house precedent -- the
    // carrier IS the point); this pin discards it via a named
    // underscore binding.
    let _got = create_update_animation(
        || w.borrow_mut().events.push("check".to_string()),
        || {
            w.borrow_mut().events.push("create".to_string());
            UpdateAnimationPromise
        },
    );
}

#[test]
fn t1_single_call_both_seams_fire_once() {
    // P1.1: one call -> the check seam (:223) and the create
    // seam (:224) EACH fire exactly once; nothing else.
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
    assert_eq!(
        log.events.iter().filter(|e| e.as_str() == "check").count(),
        1
    );
    assert_eq!(
        log.events.iter().filter(|e| e.as_str() == "create").count(),
        1
    );
}

#[test]
fn t2_strict_source_order_check_before_create() {
    // P1.2: the JS source order is STRICT -- checkForZenUpdates()
    // (:223) runs BEFORE createWindowUpdateAnimation() (:224).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events[0], "check");
    assert_eq!(log.events[1], "create");
}

#[test]
fn t3_carrier_pass_through_verbatim() {
    // P1.3: `return await createWindowUpdateAnimation()` (:224)
    // -- the await unwraps the OPAQUE Promise handle and the
    // async method rewraps it: UNOBSERVABLE at the seam level.
    // The carrier is forwarded VERBATIM (the B010
    // SweepAnimationPromise precedent, same house): the
    // returned marker equals a directly constructed one.
    let w = witness();
    let got = create_update_animation(
        || w.borrow_mut().events.push("check".to_string()),
        || {
            w.borrow_mut().events.push("create".to_string());
            UpdateAnimationPromise
        },
    );
    assert_eq!(got, UpdateAnimationPromise);
}

#[test]
fn t4_stateless_two_calls_same_witness() {
    // P1.4: the port holds NO state -- two consecutive calls
    // against the SAME witness yield exactly 4 events, each
    // pair ordered [check, create] (no accumulation inside a
    // pair, no carry-over between pairs).
    let w = witness();
    run_port(&w);
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events.len(), 4);
    assert_eq!(log.events[0], "check");
    assert_eq!(log.events[1], "create");
    assert_eq!(log.events[2], "check");
    assert_eq!(log.events[3], "create");
}

#[test]
fn t5_exclusivity_exactly_two_events() {
    // P1.5: ONE call yields EXACTLY 2 events -- no hidden
    // side effects beyond the two injected seams (the
    // delegation is thin: :223 + :224 only).
    let w = witness();
    run_port(&w);
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
}

#[test]
fn t6_call_independence_separate_witnesses() {
    // P1.6: separate witnesses (fresh closures per call -- the
    // B248/B249/B250 run_port pattern) produce the IDENTICAL
    // event stream: no cross-call leakage through the port.
    let wa = witness();
    let wb = witness();
    run_port(&wa);
    run_port(&wb);
    assert_eq!(
        wa.borrow().events,
        vec!["check".to_string(), "create".to_string()]
    );
    assert_eq!(
        wb.borrow().events,
        vec!["check".to_string(), "create".to_string()]
    );
}

#[test]
fn t7_carrier_marker_contract() {
    // P1.7: the carrier is an OPAQUE UNIT MARKER (B009
    // ToastShowPromise / B010 SweepAnimationPromise pattern):
    // Clone + Copy + PartialEq + Eq + Debug; carriers from two
    // calls are EQUAL, and the marker formats under Debug.
    let w = witness();
    let first = create_update_animation(
        || w.borrow_mut().events.push("check".to_string()),
        || {
            w.borrow_mut().events.push("create".to_string());
            UpdateAnimationPromise
        },
    );
    let second = create_update_animation(
        || w.borrow_mut().events.push("check".to_string()),
        || {
            w.borrow_mut().events.push("create".to_string());
            UpdateAnimationPromise
        },
    );
    assert_eq!(first, second);
    assert_eq!(first, UpdateAnimationPromise);
    let copied = first;
    let cloned = first.clone();
    assert_eq!(copied, cloned);
    let debug = format!("{:?}", first);
    assert!(debug.contains("UpdateAnimationPromise"));
}
