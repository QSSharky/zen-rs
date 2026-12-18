// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shouldDeferTabSelection(beforeResult,
// win)` — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:230`
// (Q2352 — size 7 — PUBLIC): the THREE-CONJUNCT SHORT-CIRCUIT
// (isRouteFound && targetRoute !== activeWorkspace &&
// isMostRecentBrowserWindow) — the seam leg ONLY when both data
// conjuncts pass. Citation: ZenSpaceRoutingManager.sys.mjs:230 —
// the queue row Q2352 (own line, exact, no range). Pins from probe
// b232_probe.js P5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::space_routing::should_defer_tab_selection;
use std::cell::RefCell;

fn run_sdt(
    order: &RefCell<Vec<String>>,
    most_recent: bool,
    is_route_found: bool,
    target_route: u64,
    active_workspace: u64,
    window: u64,
) -> bool {
    should_defer_tab_selection(
        is_route_found,
        target_route,
        active_workspace,
        window,
        |win| {
            order
                .borrow_mut()
                .push(format!("isMostRecentBrowserWindow:{win}"));
            most_recent
        },
    )
}

fn reference_sdt(
    order: &RefCell<Vec<String>>,
    most_recent: bool,
    is_route_found: bool,
    target_route: u64,
    active_workspace: u64,
    window: u64,
) -> bool {
    // Independent test reference for the original body
    // (ZenSpaceRoutingManager.sys.mjs:230-238): the three-
    // conjunct chain — the seam leg ONLY when both data conjuncts
    // pass; the Rust && short-circuits EXACTLY like the JS chain.
    if is_route_found && target_route != active_workspace {
        order
            .borrow_mut()
            .push(format!("isMostRecentBrowserWindow:{window}"));
        return most_recent;
    }
    false
}

#[test]
fn unit_reference_matrix() {
    // The port answer equals the independent reference on the FULL
    // path (both data conjuncts pass — the seam runs).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    let p = run_sdt(&port, true, true, 11, 22, 33);
    let r = reference_sdt(&reference, true, true, 11, 22, 33);
    assert_eq!(p, r);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn short_circuit_conjunct1() {
    // isRouteFound=false → 0 legs + false (the probe P5 conj1
    // witness — the seam NEVER runs).
    let order = RefCell::new(Vec::new());
    let out = run_sdt(&order, true, false, 11, 22, 33);
    assert_eq!(*order.borrow(), Vec::<String>::new());
    assert!(!out);
}

#[test]
fn short_circuit_conjunct2() {
    // targetRoute === activeWorkspace (STRICT inequality fails) →
    // 0 legs + false (the probe P5 conj2 witness).
    let order = RefCell::new(Vec::new());
    let out = run_sdt(&order, true, true, 22, 22, 33);
    assert_eq!(*order.borrow(), Vec::<String>::new());
    assert!(!out);
}

#[test]
fn full_path_seam_flow() {
    // Both data conjuncts pass → the seam runs ONCE with the
    // window (the probe P5 full witness) + the result mirrors the
    // seam answer (mostRecent=true here).
    let order = RefCell::new(Vec::new());
    let out = run_sdt(&order, true, true, 11, 22, 33);
    assert_eq!(
        *order.borrow(),
        vec!["isMostRecentBrowserWindow:33".to_string()]
    );
    assert!(out);
}

#[test]
fn most_recent_false_result() {
    // The seam answer false flows out (the port mirrors it — the
    // chain result is the third conjunct, nothing more).
    let order = RefCell::new(Vec::new());
    let out = run_sdt(&order, false, true, 11, 22, 33);
    assert_eq!(order.borrow().len(), 1);
    assert!(!out);
}

#[test]
fn literal_leg_counts() {
    // The counts: short-circuit corners 0; the full path 1.
    let c1 = RefCell::new(Vec::new());
    run_sdt(&c1, true, false, 1, 2, 3);
    assert_eq!(c1.borrow().len(), 0);
    let c2 = RefCell::new(Vec::new());
    run_sdt(&c2, true, true, 2, 2, 3);
    assert_eq!(c2.borrow().len(), 0);
    let c3 = RefCell::new(Vec::new());
    run_sdt(&c3, true, true, 1, 2, 3);
    assert_eq!(c3.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the matrix stable (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        let out = run_sdt(&full, true, true, i, i + 1, i + 2);
        assert_eq!(full.borrow().len(), 1, "iteration {i}");
        assert!(out, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        let out2 = run_sdt(&guard, true, i % 2 == 0, i, i, i + 2);
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
        assert!(!out2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles: the strict inequality still distinguishes
    // (MAX ≠ MAX-1 → the seam runs; MAX === MAX → 0 legs).
    let diff = RefCell::new(Vec::new());
    let out = run_sdt(&diff, true, true, u64::MAX, u64::MAX - 1, u64::MAX);
    assert_eq!(diff.borrow().len(), 1);
    assert!(out);
    let same = RefCell::new(Vec::new());
    let out2 = run_sdt(&same, true, true, u64::MAX, u64::MAX, u64::MAX);
    assert_eq!(same.borrow().len(), 0);
    assert!(!out2);
}
