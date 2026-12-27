// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B254 (2026-12-27): backs queue Q0769 observe -- original
// src/zen/common/modules/ZenStartup.mjs:102 (method body :102-109).
// Ground truth: probe b254_probe.js 7/7 (this file backs pins
// P1.1-P1.7). Size 8 <= 20 -- the floor-7 set stands alone (the
// body has NO switch/match: single gate-if, the GOAL section 3
// per-branch rule not engaged). The pins fold 1:1 (the true-path
// double fire, the two gate legs, the source order guard->delayed,
// the guard pass-through state clear, the guard-gate-with-delayed-
// fires path, the case-sensitive VERBATIM literal).
// State: plain &RefCell witness -- the seams (remove_observer
// FnMut pass-through to the same-house guard; delayed_startup_
// finished FnOnce) are consumed INSIDE the call (NO 'static bound),
// so the closures borrow the witness directly (the B246 t4
// pattern; run_port -- the SEVENTH confirmation, E0700 did not
// recur). The guard is called DIRECTLY (same house, B253 -- the
// module doc records the intent): the observe pins witness the
// guard's propagation (state clear / guard-gate skip).
// Canonical name: `observe` is shared repo-wide (boosts/glance/
// mods/sessionstore export their own observe ports -- the PRE-
// EXISTING glob-ambiguity class at zen:: level); within zen::common
// the name is FREE (verified at design time -- the B243 lesson);
// the import rides the full common path.
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::observe;
use std::cell::RefCell;

struct Witness {
    events: Vec<String>,
}

fn witness() -> RefCell<Witness> {
    RefCell::new(Witness { events: Vec::new() })
}

/// Runs the port once against a shared witness; the seams are
/// BUILT HERE and consumed by the call (the B248-B253 run_port
/// pattern; the B246 &RefCell shape -- no owned clones required).
fn run_port(w: &RefCell<Witness>, observing: &mut bool, topic: &str, subject_is_window: bool) {
    observe(
        subject_is_window,
        topic,
        observing,
        |t| {
            w.borrow_mut().events.push(format!("remove:{t}"));
        },
        || {
            w.borrow_mut().events.push("delayed".to_string());
        },
    );
}

const DELAYED_TOPIC: &str = "browser-delayed-startup-finished";

#[test]
fn t1_true_path_double_fire() {
    // P1.1: topic match + subject-is-window + observing=true ->
    // the guard (:106) fires the remove AND the delayed seam
    // (:107) fires: TWO events total.
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state, DELAYED_TOPIC, true);
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
}

#[test]
fn t2_topic_mismatch_gate() {
    // P1.2: topic NOT the literal -> the gate (:105) FAILS;
    // NOTHING fires (the seam never runs).
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state, "some-other-topic", true);
    let log = w.borrow();
    assert_eq!(log.events.len(), 0);
}

#[test]
fn t3_subject_not_window_gate() {
    // P1.3: topic matches BUT the host-extracted subject-is-window
    // bool is false -> the gate (:105) FAILS; NOTHING fires.
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state, DELAYED_TOPIC, false);
    let log = w.borrow();
    assert_eq!(log.events.len(), 0);
}

#[test]
fn t4_source_order_guard_then_delayed() {
    // P1.4: the guard (:106) fires BEFORE the delayed seam (:107)
    // -- source order: event[0] = the remove, event[1] = delayed.
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state, DELAYED_TOPIC, true);
    let log = w.borrow();
    assert_eq!(log.events[0], "remove:browser-delayed-startup-finished");
    assert_eq!(log.events[1], "delayed");
}

#[test]
fn t5_guard_pass_through_state_cleared() {
    // P1.5: observing=true -> the DIRECT guard call (same house,
    // B253) clears the state to false (the guard's :98 beat runs
    // THROUGH the observe call -- pass-through &mut bool carrier).
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state, DELAYED_TOPIC, true);
    assert!(!state);
}

#[test]
fn t6_guard_gate_but_delayed_fires() {
    // P1.6: observing=false -> the guard's OWN gate (:95-97) skips
    // the remove (NO remove event), but the delayed seam (:107)
    // STILL fires (it sits AFTER the guard call, not inside it):
    // ONE event = "delayed".
    let w = witness();
    let mut state = false;
    run_port(&w, &mut state, DELAYED_TOPIC, true);
    let log = w.borrow();
    assert_eq!(log.events.len(), 1);
    assert_eq!(log.events[0], "delayed");
    assert!(!state);
}

#[test]
fn t7_verbatim_literal_case_sensitive() {
    // P1.7: the topic literal (:105) is VERBATIM and case-SENSITIVE
    // (the JS == on strings): "Browser-delayed-startup-finished"
    // (capital B) does NOT match -> the gate FAILS, NOTHING fires.
    let w = witness();
    let mut state = true;
    run_port(&w, &mut state, "Browser-delayed-startup-finished", true);
    let log = w.borrow();
    assert_eq!(log.events.len(), 0);
}
