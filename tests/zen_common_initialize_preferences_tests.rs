// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B248 (2026-12-27): backs queue Q0844 initializePreferences --
// original src/zen/common/modules/ZenVerticalTabsManager.mjs:256
// (the object-literal method `initializePreferences(updateEvent)`).
// Ground truth: probe b248_probe.js 7/7 (this file backs pins
// P1.1-P1.7). Size 37 > 20 -- the GOAL section 3 rule adds
// per-branch unit tests for each switch/match branch; THIS
// function has NO switch/match (five straight-line getter
// registrations), so the floor-7 set stands alone. The pins fold
// 1:1 (4 bool fires, 1 int fire, the 4-then-1 order, the exact
// literals, the update_event forwarding, purity).
// NOTE (t6): the update_event IDENTITY forwarding is STATIC -- the
// port passes ONE binding (`update_event`) into all five call
// sites; the test witnesses the FORWARDING (the seam invokes the
// forwarded callback; 5 receipts -> 5 events).
// State: RefCell (BOTH seams AND the event closure touch the SAME
// witness -- the B246 t4 RefCell precedent).
#![forbid(unsafe_code)]
use rewritten_rust::zen::common::initialize_preferences;
use std::cell::RefCell;

struct Witness {
    seq: Vec<&'static str>,
    bool_calls: Vec<(&'static str, &'static str, bool)>,
    int_calls: Vec<(&'static str, &'static str, i32)>,
    event_count: usize,
}

impl Witness {
    fn new() -> RefCell<Witness> {
        RefCell::new(Witness {
            seq: Vec::new(),
            bool_calls: Vec::new(),
            int_calls: Vec::new(),
            event_count: 0,
        })
    }
}

/// Runs the port once against a shared witness; the two seams and
/// the event closure all record into the SAME RefCell.
fn run_port(w: &RefCell<Witness>) {
    let update_event = || {
        w.borrow_mut().event_count += 1;
    };
    let bool_seam = |prop: &str, key: &str, def: bool, ev: &dyn Fn()| {
        w.borrow_mut().seq.push("bool");
        w.borrow_mut()
            .bool_calls
            .push((leak_static(prop), leak_static(key), def));
        ev();
    };
    let int_seam = |prop: &str, key: &str, def: i32, ev: &dyn Fn()| {
        w.borrow_mut().seq.push("int");
        w.borrow_mut()
            .int_calls
            .push((leak_static(prop), leak_static(key), def));
        ev();
    };
    initialize_preferences(&update_event, bool_seam, int_seam);
}

// The port owns the literals as `&'static str`; the seam receives
// them as `&str`. Record them as `&'static str` by re-leaking --
// the literals are identical (the port passes its own literals).
fn leak_static(s: &str) -> &'static str {
    Box::leak(s.to_string().into_boxed_str())
}

#[test]
fn t1_bool_seam_fires_four_times() {
    // P1.1: the bool seam fires EXACTLY 4 times (4 bool getters).
    let w = Witness::new();
    run_port(&w);
    let g = w.borrow();
    assert_eq!(g.bool_calls.len(), 4);
    assert_eq!(g.seq.iter().filter(|s| **s == "bool").count(), 4);
}

#[test]
fn t2_int_seam_fires_once() {
    // P1.2: the int seam fires EXACTLY 1 time (the 300 default).
    let w = Witness::new();
    run_port(&w);
    let g = w.borrow();
    assert_eq!(g.int_calls.len(), 1);
}

#[test]
fn t3_order_four_bool_then_one_int() {
    // P1.3: ORDER -- the first 4 calls are bool, the 5th is int
    // (the JS :257-290 registration order).
    let w = Witness::new();
    run_port(&w);
    let g = w.borrow();
    assert_eq!(g.seq, vec!["bool", "bool", "bool", "bool", "int"]);
}

#[test]
fn t4_bool_literals_exact() {
    // P1.4: the FOUR bool literals are EXACT (prop, key, default).
    let w = Witness::new();
    run_port(&w);
    let g = w.borrow();
    assert_eq!(
        g.bool_calls,
        vec![
            ("_prefsVerticalTabs", "zen.tabs.vertical", true),
            ("_prefsRightSide", "zen.tabs.vertical.right-side", false),
            (
                "_prefsUseSingleToolbar",
                "zen.view.use-single-toolbar",
                false
            ),
            ("_prefsSidebarExpanded", "zen.view.sidebar-expanded", false),
        ]
    );
}

#[test]
fn t5_int_literal_exact() {
    // P1.5: the INT literal is EXACT (prop, key, default 300).
    let w = Witness::new();
    run_port(&w);
    let g = w.borrow();
    assert_eq!(
        g.int_calls,
        vec![(
            "_prefsSidebarExpandedMaxWidth",
            "zen.view.sidebar-expanded.max-width",
            300
        )]
    );
}

#[test]
fn t6_update_event_forwarded_to_all_five() {
    // P1.6: update_event is forwarded to ALL FIVE seam calls (the
    // seam invokes the forwarded callback; 5 receipts -> 5 events).
    let w = Witness::new();
    run_port(&w);
    let g = w.borrow();
    assert_eq!(g.event_count, 5);
}

#[test]
fn t7_purity_two_calls_double() {
    // P1.7: purity -- the port holds NO hidden state; two
    // independent calls double every count.
    let w = Witness::new();
    run_port(&w);
    run_port(&w);
    let g = w.borrow();
    assert_eq!(g.seq.len(), 10);
    assert_eq!(g.bool_calls.len(), 8);
    assert_eq!(g.int_calls.len(), 2);
    assert_eq!(g.event_count, 10);
}
