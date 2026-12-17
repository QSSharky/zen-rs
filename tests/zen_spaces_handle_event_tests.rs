// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleEvent(event)` —
// `src/zen/spaces/ZenSpace.mjs:376` (Q2538): the tab-container
// event delegation with the active guard. Pins from probe
// b121_probe.js P5 (Node v24 host-language reimplementation; NOT
// original-code runs). Canonical path import: the flat re-export
// is deliberately withheld (boosts-collision — see
// `src/zen/spaces/mod.rs`).
use rewritten_rust::zen::spaces::active;
use rewritten_rust::zen::spaces::space_element::handle_event;

#[test]
fn unit_active_delegates() {
    // P5a: the active guard passes — the delegation fires.
    let log = std::cell::RefCell::new(Vec::new());
    handle_event(7, true, |event| {
        log.borrow_mut().push(format!("tab:{event}"))
    });
    assert_eq!(*log.borrow(), vec!["tab:7".to_string()]);
}

#[test]
fn unit_inactive_blocks() {
    // P5b: the inactive guard — NOTHING is delegated.
    let log = std::cell::RefCell::new(Vec::new());
    handle_event(7, false, |event| {
        log.borrow_mut().push(format!("tab:{event}"))
    });
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_event_passthrough_untouched() {
    // The delegation carries the event handle UNTOUCHED (the seam
    // receives exactly the port's parameter — no transformation).
    for event in [0_u64, 1, 42, u64::MAX] {
        let log = std::cell::RefCell::new(Vec::new());
        handle_event(event, true, |e| log.borrow_mut().push(e));
        assert_eq!(*log.borrow(), vec![event]);
    }
}

#[test]
fn unit_seam_counts() {
    // The delegation seam fires EXACTLY once when active, NEVER
    // when inactive (no double dispatch).
    let fires = std::cell::Cell::new(0_usize);
    handle_event(1, true, |_| fires.set(fires.get() + 1));
    handle_event(2, false, |_| fires.set(fires.get() + 1));
    handle_event(3, true, |_| fires.set(fires.get() + 1));
    assert_eq!(fires.get(), 2);
}

#[test]
fn unit_reference_matches_truth_table() {
    // Independent reference for `if (this.active) { delegate(); }`
    // (ZenSpace.mjs:377-379): explicit branch; the port matches
    // across the whole domain (guard × event).
    let reference = |is_active: bool, log: &mut Vec<u64>| {
        if is_active {
            log.push(1);
        }
    };
    for is_active in [false, true] {
        let mut port_log = Vec::new();
        handle_event(5, is_active, |e| port_log.push(e));
        let mut ref_log = Vec::new();
        reference(is_active, &mut ref_log);
        assert_eq!(port_log.len(), ref_log.len(), "is_active={is_active}");
        if is_active {
            assert_eq!(port_log, vec![5]);
        }
    }
}

#[test]
fn family_guard_fact_is_active_getter() {
    // P6a chain: the guard IS the `active` getter (Q2531) —
    // end-to-end: the attribute state routes the delegation.
    let delegated = std::cell::Cell::new(0_usize);
    let is_active = active(|_| true);
    handle_event(9, is_active, |_| delegated.set(delegated.get() + 1));
    let is_not_active = active(|_| false);
    handle_event(9, is_not_active, |_| delegated.set(delegated.get() + 1));
    assert_eq!(delegated.get(), 1);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical dispatch pattern.
    let fires = std::cell::Cell::new(0_usize);
    for i in 0..1000 {
        handle_event(i, i % 2 == 0, |_| fires.set(fires.get() + 1));
    }
    assert_eq!(fires.get(), 500);
}

#[test]
fn security_no_surface() {
    // The domain is u64 + bool + seam: hostile event handles are
    // inert data (passed through untouched); the guard is total —
    // the inactive guard NEVER invokes the seam (the panic closure
    // is the leak witness: if it fires, the gate failed).
    handle_event(u64::MAX, false, |_| {
        panic!("the inactive guard must never delegate");
    });
    // The active path: the handle passes through untouched.
    let log = std::cell::RefCell::new(Vec::new());
    handle_event(u64::MAX, true, |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec![u64::MAX]);
}
