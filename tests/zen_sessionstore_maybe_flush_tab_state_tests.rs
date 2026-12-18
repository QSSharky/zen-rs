// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#maybeFlushTabState(aTab)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1286` (Q2135 —
// size 6): the `||` SHORT-CIRCUIT guard + the resolve/flush
// branches — 1/2/3 legs. Citation: ZenWindowSync.sys.mjs:1286
// — the queue row Q2135 (own line, exact, no range). Pins from
// probe b236_probe.js P4 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::{maybe_flush_tab_state, FlushTabStateOutcome};
use std::cell::RefCell;

fn run_mfs(
    order: &RefCell<Vec<String>>,
    tab: u64,
    browser: Option<u64>,
    has_pending: bool,
    flush_result: u64,
) -> FlushTabStateOutcome {
    maybe_flush_tab_state(
        tab,
        |handle| {
            order.borrow_mut().push(format!("linkedBrowser:{handle}"));
            browser
        },
        |handle, attr| {
            order
                .borrow_mut()
                .push(format!("hasAttribute:{handle}:{attr}"));
            has_pending
        },
        |handle| {
            order.borrow_mut().push(format!("flush:{handle}"));
            flush_result
        },
    )
}

fn reference_mfs(
    order: &RefCell<Vec<String>>,
    tab: u64,
    browser: Option<u64>,
    has_pending: bool,
    flush_result: u64,
) -> FlushTabStateOutcome {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:1286-1291): the ||-short-circuit
    // guard + the resolve/flush branches.
    order.borrow_mut().push(format!("linkedBrowser:{tab}"));
    match browser {
        None => FlushTabStateOutcome::Resolved,
        Some(browser) => {
            order
                .borrow_mut()
                .push(format!("hasAttribute:{tab}:pending"));
            if has_pending {
                FlushTabStateOutcome::Resolved
            } else {
                order.borrow_mut().push(format!("flush:{browser}"));
                FlushTabStateOutcome::Flushed(flush_result)
            }
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs + outcome equal the independent reference
    // (all three arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    let p1 = run_mfs(&port, 1, None, true, 9);
    let r1 = reference_mfs(&reference, 1, None, true, 9);
    assert_eq!(p1, r1);
    assert_eq!(*port.borrow(), *reference.borrow());
    let p2 = run_mfs(&port, 2, Some(3), true, 9);
    let r2 = reference_mfs(&reference, 2, Some(3), true, 9);
    assert_eq!(p2, r2);
    assert_eq!(*port.borrow(), *reference.borrow());
    let p3 = run_mfs(&port, 3, Some(4), false, 9);
    let r3 = reference_mfs(&reference, 3, Some(4), false, 9);
    assert_eq!(p3, r3);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn short_circuit_no_browser() {
    // The || SHORT-CIRCUIT: the absent browser → the guard
    // returns IMMEDIATELY — hasAttribute NEVER reads (the probe
    // P4 no-browser witness — 1 leg ONLY).
    let order = RefCell::new(Vec::new());
    let out = run_mfs(&order, 1, None, true, 9);
    assert_eq!(out, FlushTabStateOutcome::Resolved);
    assert_eq!(*order.borrow(), vec!["linkedBrowser:1".to_string()]);
}

#[test]
fn pending_arm() {
    // The PENDING arm — 2 legs + Resolved (the flush NEVER
    // runs; the probe P4 pending witness).
    let order = RefCell::new(Vec::new());
    let out = run_mfs(&order, 1, Some(2), true, 9);
    assert_eq!(out, FlushTabStateOutcome::Resolved);
    assert_eq!(
        *order.borrow(),
        vec![
            "linkedBrowser:1".to_string(),
            "hasAttribute:1:pending".to_string(),
        ]
    );
}

#[test]
fn flush_arm() {
    // The FLUSH arm — 3 legs in the EXACT JS order + the
    // Flushed outcome carrying the flush handle (the probe P4
    // flush witness).
    let order = RefCell::new(Vec::new());
    let out = run_mfs(&order, 1, Some(2), false, 42);
    assert_eq!(out, FlushTabStateOutcome::Flushed(42));
    assert_eq!(
        *order.borrow(),
        vec![
            "linkedBrowser:1".to_string(),
            "hasAttribute:1:pending".to_string(),
            "flush:2".to_string(),
        ]
    );
}

#[test]
fn verbatim_pending_pin() {
    // The VERBATIM «pending» attribute name rides the seam leg.
    let order = RefCell::new(Vec::new());
    run_mfs(&order, 1, Some(2), false, 9);
    assert_eq!(order.borrow()[1], "hasAttribute:1:pending");
    assert!(order.borrow()[1].ends_with(":pending"));
}

#[test]
fn flush_result_flow() {
    // The flush seam result flows into the Flushed outcome
    // verbatim (u64::MAX handle).
    let order = RefCell::new(Vec::new());
    let out = run_mfs(&order, u64::MAX, Some(u64::MAX), false, u64::MAX);
    assert_eq!(out, FlushTabStateOutcome::Flushed(u64::MAX));
    assert_eq!(order.borrow()[2], format!("flush:{}", u64::MAX));
}

#[test]
fn literal_leg_counts() {
    // The counts: the no-browser 1; the pending 2; the flush 3.
    let no_browser = RefCell::new(Vec::new());
    run_mfs(&no_browser, 1, None, false, 9);
    assert_eq!(no_browser.borrow().len(), 1);
    let pending = RefCell::new(Vec::new());
    run_mfs(&pending, 1, Some(2), true, 9);
    assert_eq!(pending.borrow().len(), 2);
    let flush = RefCell::new(Vec::new());
    run_mfs(&flush, 1, Some(2), false, 9);
    assert_eq!(flush.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let no_browser = RefCell::new(Vec::new());
        let o1 = run_mfs(&no_browser, i, None, i % 2 == 0, 9);
        assert_eq!(o1, FlushTabStateOutcome::Resolved, "iteration {i}");
        assert_eq!(no_browser.borrow().len(), 1, "iteration {i}");
        let flush = RefCell::new(Vec::new());
        let o2 = run_mfs(&flush, i, Some(i + 1), false, i + 100);
        assert_eq!(o2, FlushTabStateOutcome::Flushed(i + 100), "iteration {i}");
        assert_eq!(flush.borrow().len(), 3, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through every arm.
    let order = RefCell::new(Vec::new());
    let out = run_mfs(&order, u64::MAX, Some(u64::MAX), false, u64::MAX - 1);
    assert_eq!(out, FlushTabStateOutcome::Flushed(u64::MAX - 1));
    let legs = order.borrow();
    assert_eq!(legs[0], format!("linkedBrowser:{}", u64::MAX));
    assert_eq!(legs[1], format!("hasAttribute:{}:pending", u64::MAX));
    assert_eq!(legs[2], format!("flush:{}", u64::MAX));
}
