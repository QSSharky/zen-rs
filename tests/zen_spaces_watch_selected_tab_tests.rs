// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#watchSelectedTab()` —
// `src/zen/spaces/ZenSpace.mjs:475` (Q2549): the observer
// re-target step (observer guard; canOffer RESULT host-chained;
// STRICT watched-tab change compare; unobserve-when-truthy +
// reset on change; same-tab and same-null legs skip the reset;
// observe vs host-chained hide). Pins from probe
// b131_probe.js P1/P3/P4 (Node v24 host-language
// reimplementation; NOT original-code runs).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::watch_selected_tab;

/// Run the port; the record lands in `log`.
fn run(
    has_observer: bool,
    selected: u64,
    can_offer: bool,
    watched_tab: Option<u64>,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_un = Rc::clone(log);
    let log_reset = Rc::clone(log);
    let log_set = Rc::clone(log);
    let log_ob = Rc::clone(log);
    let log_hide = Rc::clone(log);
    watch_selected_tab(
        has_observer,
        selected,
        can_offer,
        watched_tab,
        move |old| log_un.borrow_mut().push(format!("unobserve:{old}")),
        move || log_reset.borrow_mut().push("reset".to_string()),
        move |tab| log_set.borrow_mut().push(format!("watched={tab:?}")),
        move |t| log_ob.borrow_mut().push(format!("observe:{t}")),
        move || log_hide.borrow_mut().push("hide".to_string()),
    );
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

/// Independent reference (ZenSpace.mjs:476-494): the branch
/// choice + the effect order.
fn reference(
    has_observer: bool,
    selected: u64,
    can_offer: bool,
    watched: Option<u64>,
) -> Vec<String> {
    if !has_observer {
        return Vec::new();
    }
    let tab = if can_offer { Some(selected) } else { None };
    let mut rec = Vec::new();
    if watched != tab {
        if let Some(old) = watched {
            rec.push(format!("unobserve:{old}"));
        }
        rec.push("reset".to_string());
    }
    rec.push(format!("watched={tab:?}"));
    match tab {
        Some(t) => rec.push(format!("observe:{t}")),
        None => rec.push("hide".to_string()),
    }
    rec
}

#[test]
fn unit_guard_no_observer_zero_effects() {
    // P1a: the observer guard FIRST — ZERO effects after it.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(false, 1, true, Some(5), &log);
    assert!(log_of(&log).is_empty());
}

#[test]
fn unit_change_from_null_resets_without_unobserve() {
    // P1b QUIRK: old=null FALSY → NO unobserve, but the reset
    // FIRES (the change WAS detected: null !== selected).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 1, true, None, &log);
    assert_eq!(log_of(&log), vec!["reset", "watched=Some(1)", "observe:1"]);
}

#[test]
fn unit_same_tab_skips_reset() {
    // P1c/P1f: watched === tab → NO unobserve, NO reset; the
    // set + observe still fire.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 1, true, Some(1), &log);
    assert_eq!(log_of(&log), vec!["watched=Some(1)", "observe:1"]);
}

#[test]
fn unit_offer_false_unobserves_old_and_hides() {
    // P1d: canOffer=false → tab=null; old=5 TRUTHY →
    // unobserve(5) + reset + watched=null + HIDE.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 1, false, Some(5), &log);
    assert_eq!(
        log_of(&log),
        vec!["unobserve:5", "reset", "watched=None", "hide"]
    );
}

#[test]
fn unit_same_null_no_reset() {
    // P1e QUIRK: watched=null === tab=null → NO change → NO
    // reset; just the set + HIDE.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 1, false, None, &log);
    assert_eq!(log_of(&log), vec!["watched=None", "hide"]);
}

#[test]
fn unit_change_order_unobserve_reset_set_observe() {
    // P1g: the FIXED order on a truthy-old change — unobserve,
    // reset, THEN the set, THEN observe.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 1, true, Some(5), &log);
    assert_eq!(
        log_of(&log),
        vec!["unobserve:5", "reset", "watched=Some(1)", "observe:1"]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Full matrix: guard × canOffer × selected × watched-state
    // (same-tab / truthy-other / same-null / change-from-null).
    for has_observer in [true, false] {
        for can_offer in [true, false] {
            for selected in [1_u64, 7] {
                for watched in [None, Some(1), Some(5), Some(7)] {
                    let log = Rc::new(RefCell::new(Vec::new()));
                    run(has_observer, selected, can_offer, watched, &log);
                    assert_eq!(
                        log_of(&log),
                        reference(has_observer, selected, can_offer, watched),
                        "obs={has_observer} offer={can_offer} sel={selected} watched={watched:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(true, 3, true, Some(9), &log);
        assert_eq!(
            log_of(&log),
            vec!["unobserve:9", "reset", "watched=Some(3)", "observe:3"],
            "i={i}"
        );
    }
}

#[test]
fn family_link_q2550_q2554_q2548() {
    // P3a: the canOffer RESULT is host-chained (the B129 Q2550
    // port has 8 seams of its own — threading deferred). P3b:
    // the hide leg IS the B130 Q2554 port's entry (its !shown
    // guard makes a redundant hide a no-op). P3d: the
    // set_watched seam writes the SAME JS-private field the
    // Q2548 teardown (B128) resets. P3e: the setup listener
    // (Q2545, NS row) is the producer.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 3, true, Some(9), &log);
    let rec = log_of(&log);
    // the set_watched value EQUALS the observe target — the
    // pair (field write, observe) stays consistent.
    assert_eq!(rec[2], "watched=Some(3)");
    assert_eq!(rec[3], "observe:3");
    // observe vs hide legs are MUTUALLY EXCLUSIVE.
    assert!(!rec.iter().any(|e| e == "hide"));
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(true, 3, false, Some(9), &log2);
    let rec2 = log_of(&log2);
    assert!(rec2.iter().any(|e| e == "hide"));
    assert!(!rec2.iter().any(|e| e.starts_with("observe")));
}
