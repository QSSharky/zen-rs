// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async routeStartupTab(initialTab,
// win)` — `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs
// :201` (Q2350 — size 8 — ASYNC): the startupExternalRoute leg +
// the TRUTHINESS guard + the AWAIT routeToWorkspace leg (the
// VERBATIM false literal) — 1/2 legs. Citation:
// ZenSpaceRoutingManager.sys.mjs:201 — the queue row Q2350 (own
// line, exact, no range). Pins from probe b232_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::route_startup_tab;
use std::cell::RefCell;

fn run_rst(order: &RefCell<Vec<String>>, initial_tab: u64, window: u64, route: Option<u64>) {
    route_startup_tab(
        initial_tab,
        window,
        |win| {
            order
                .borrow_mut()
                .push(format!("startupExternalRoute:{win}"));
            route
        },
        |target, tab, background, win| {
            order.borrow_mut().push(format!(
                "routeToWorkspace:{target}:{tab}:{background}:{win}"
            ));
        },
    );
}

#[test]
fn unit_reference_guard() {
    // The GUARD corner (route None) — 1 leg + early return (the
    // probe P3 guard witness).
    let order = RefCell::new(Vec::new());
    run_rst(&order, 7, 8, None);
    assert_eq!(*order.borrow(), vec!["startupExternalRoute:8".to_string()]);
}

#[test]
fn order_exact_full() {
    // The FULL path — 2 legs in the EXACT JS order; the resolve
    // of the await is the SECOND leg (the probe P3 full witness).
    let order = RefCell::new(Vec::new());
    run_rst(&order, 7, 8, Some(99));
    assert_eq!(
        *order.borrow(),
        vec![
            "startupExternalRoute:8".to_string(),
            "routeToWorkspace:99:7:false:8".to_string(),
        ]
    );
}

#[test]
fn guard_verbatim_false() {
    // The VERBATIM false literal rides the AWAIT leg (the third
    // argument — the port-owned literal).
    let order = RefCell::new(Vec::new());
    run_rst(&order, 7, 8, Some(99));
    assert_eq!(order.borrow()[1], "routeToWorkspace:99:7:false:8");
}

#[test]
fn guard_corner_shapes() {
    // The guard fires on the None handle; the Some handle ALWAYS
    // proceeds (2 legs — no other branches).
    let none = RefCell::new(Vec::new());
    run_rst(&none, 1, 2, None);
    assert_eq!(none.borrow().len(), 1);
    let some = RefCell::new(Vec::new());
    run_rst(&some, 1, 2, Some(3));
    assert_eq!(some.borrow().len(), 2);
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 1; the full 2 (the two answer
    // shapes of this port).
    let guard = RefCell::new(Vec::new());
    run_rst(&guard, 5, 6, None);
    assert_eq!(guard.borrow().len(), 1);
    let full = RefCell::new(Vec::new());
    run_rst(&full, 5, 6, Some(7));
    assert_eq!(full.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard ALWAYS 1; the full ALWAYS 2
    // (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        run_rst(&guard, i, i + 1, None);
        assert_eq!(guard.borrow().len(), 1, "iteration {i}");
        let full = RefCell::new(Vec::new());
        run_rst(&full, i, i + 1, Some(i + 2));
        assert_eq!(full.borrow().len(), 2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through both legs.
    let order = RefCell::new(Vec::new());
    run_rst(&order, u64::MAX, u64::MAX, Some(u64::MAX));
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert_eq!(legs[0], format!("startupExternalRoute:{}", u64::MAX));
    assert_eq!(
        legs[1],
        format!(
            "routeToWorkspace:{}:{}:false:{}",
            u64::MAX,
            u64::MAX,
            u64::MAX
        )
    );
}
