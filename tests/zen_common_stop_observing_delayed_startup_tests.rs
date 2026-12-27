// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B253 (2026-12-27): backs queue Q0768 stopObservingDelayedStartup
// -- original src/zen/common/modules/ZenStartup.mjs:94 (method
// body :94-100). Ground truth: probe b253_probe.js 7/7 (this
// file backs pins P1.1-P1.7). Size 7 <= 20 -- the floor-7 set
// stands alone (no switch/match in the body: single gate-if, the
// GOAL section 3 per-branch rule not engaged). The pins fold 1:1
// (the true-path single remove, the false-path GUARD skip, the
// VERBATIM topic literal, the state clear, the false-path state
// purity, the idempotence, the state-dependent re-arm).
// State: plain &RefCell witness -- the port's seam is impl FnMut
// consumed INSIDE the call (NO 'static bound), so the closure
// borrows the witness directly (the B246 t4 pattern). The state
// field #observingDelayedStartup (ZenStartup.mjs:17) is the
// &mut bool carrier (the DIRECT shape precedent zen_window_sync.rs:146
// uninit Q2098 -- the observer-lifecycle semantic sibling).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::stop_observing_delayed_startup;
use std::cell::RefCell;

struct Witness {
    events: Vec<String>,
}

fn witness() -> RefCell<Witness> {
    RefCell::new(Witness { events: Vec::new() })
}

/// Runs the port once against a shared witness and the given
/// state carrier; the seam closure is BUILT HERE and consumed by
/// the call (the B248/B249/B250/B252 run_port pattern; the B246
/// &RefCell shape -- no owned clones required).
fn run_port(w: &RefCell<Witness>, state: &mut bool) {
    stop_observing_delayed_startup(state, |topic| {
        w.borrow_mut().events.push(format!("remove:{topic}"));
    });
}

#[test]
fn t1_true_path_remove_fires_once() {
    // P1.1: observing=true -> the GUARD (:95-97) passes, the
    // removeObserver (:99) fires EXACTLY once.
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state);
    let log = w.borrow();
    assert_eq!(log.events.len(), 1);
}

#[test]
fn t2_false_path_remove_never_fires() {
    // P1.2: observing=false -> the GUARD (:95-97) RETURNS early;
    // NO removeObserver (the seam never fires).
    let w = witness();
    let mut state = false;
    run_port(&w, &mut state);
    let log = w.borrow();
    assert_eq!(log.events.len(), 0);
}

#[test]
fn t3_verbatim_topic_literal() {
    // P1.3: the topic passed to the seam is the VERBATIM literal
    // from :99 -- "browser-delayed-startup-finished" (the
    // B115/B118 literal precedent; the chrome.rs:523 single-topic
    // shape).
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state);
    let log = w.borrow();
    assert_eq!(log.events[0], "remove:browser-delayed-startup-finished");
}

#[test]
fn t4_true_path_state_cleared() {
    // P1.4: observing=true -> the state is cleared to false (:98
    // -- the flag is cleared BEFORE the remove, the Q2098 order;
    // at the seam level the post-call value is the pin).
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state);
    assert!(!state);
}

#[test]
fn t5_false_path_state_pure() {
    // P1.5: observing=false -> the GUARD writes NOTHING; the
    // state stays false (the value contract of the early return).
    let w = witness();
    let mut state = false;
    run_port(&w, &mut state);
    assert!(!state);
}

#[test]
fn t6_idempotence_two_calls_once_total() {
    // P1.6: the first call (true) fires; the SECOND call sees the
    // cleared state and hits the GUARD -- remove fires ONCE total
    // (the port is not a one-shot latch; it reads the CURRENT
    // field every call).
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state);
    run_port(&w, &mut state);
    let log = w.borrow();
    assert_eq!(log.events.len(), 1);
}

#[test]
fn t7_state_dependent_rearm_fires_again() {
    // P1.7: after a host-side re-arm (state back to true -- the
    // field is re-set by the addObserver side, zenInitBrowserLayout
    // :85), the port fires AGAIN: 2 events total. The GUARD reads
    // the CURRENT field, not a stale one.
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state);
    state = true; // host-side re-arm (the field lifecycle)
    run_port(&w, &mut state);
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
}
