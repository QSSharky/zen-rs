// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onAfterAddTab(uriString, newTab,
// options, win, beforeResult)` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:221`
// (Q2351 — size 8 — PUBLIC): the OPTIONAL-CHAINING read ladder
// (beforeResult?.targetRoute) + the TRUTHINESS guard + the
// routeToWorkspace delegation — 0/1/2 legs; DEAD PARAMETER
// uriString (QUIRK — kept, NOT fixed). Citation:
// ZenSpaceRoutingManager.sys.mjs:221 — the queue row Q2351 (own
// line, exact, no range). Pins from probe b232_probe.js P4 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::on_after_add_tab;
use std::cell::RefCell;

fn run_oaat(
    order: &RefCell<Vec<String>>,
    new_tab: u64,
    in_background: bool,
    window: u64,
    before_result: Option<u64>,
    target: Option<u64>,
) {
    on_after_add_tab(
        "any-uri",
        new_tab,
        in_background,
        window,
        before_result,
        |handle| {
            order.borrow_mut().push(format!("getTargetRoute:{handle}"));
            target
        },
        |target_route, tab, background, win| {
            order.borrow_mut().push(format!(
                "routeToWorkspace:{target_route}:{tab}:{background}:{win}"
            ));
        },
    );
}

#[test]
fn unit_reference_no_before() {
    // The NO-BEFORE corner (beforeResult null) — 0 legs (the
    // optional chain short-circuits; the probe P4 noBefore
    // witness).
    let order = RefCell::new(Vec::new());
    run_oaat(&order, 11, true, 22, None, Some(33));
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn read_ladder_shapes() {
    // The ladder: before Some + target None → 1 leg (the read
    // only); before Some + target Some → 2 legs (the probe P4
    // noTarget/full witnesses).
    let no_target = RefCell::new(Vec::new());
    run_oaat(&no_target, 11, true, 22, Some(44), None);
    assert_eq!(*no_target.borrow(), vec!["getTargetRoute:44".to_string()]);
    let full = RefCell::new(Vec::new());
    run_oaat(&full, 11, true, 22, Some(44), Some(55));
    assert_eq!(
        *full.borrow(),
        vec![
            "getTargetRoute:44".to_string(),
            "routeToWorkspace:55:11:true:22".to_string(),
        ]
    );
}

#[test]
fn order_exact_full() {
    // The FULL path — the read leg FIRST, the delegation SECOND
    // (the JS source order).
    let order = RefCell::new(Vec::new());
    run_oaat(&order, 11, true, 22, Some(44), Some(55));
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(legs[0].starts_with("getTargetRoute:"));
    assert!(legs[1].starts_with("routeToWorkspace:"));
}

#[test]
fn dead_param_pin() {
    // The DEAD PARAMETER: uriString — the JS body never reads it
    // (the port keeps it as _uri_string — JS-signature fidelity;
    // B226 precedent). Any value → the SAME legs.
    let a = RefCell::new(Vec::new());
    let b = RefCell::new(Vec::new());
    on_after_add_tab(
        "",
        11,
        true,
        22,
        Some(44),
        |h| {
            a.borrow_mut().push(format!("r:{h}"));
            Some(55)
        },
        |t, tab, bg, w| {
            a.borrow_mut().push(format!("d:{t}:{tab}:{bg}:{w}"));
        },
    );
    on_after_add_tab(
        "totally-different-uri",
        11,
        true,
        22,
        Some(44),
        |h| {
            b.borrow_mut().push(format!("r:{h}"));
            Some(55)
        },
        |t, tab, bg, w| {
            b.borrow_mut().push(format!("d:{t}:{tab}:{bg}:{w}"));
        },
    );
    assert_eq!(*a.borrow(), *b.borrow());
}

#[test]
fn literal_leg_counts() {
    // The counts: no-before 0; read-only 1; full 2.
    let zero = RefCell::new(Vec::new());
    run_oaat(&zero, 1, false, 2, None, None);
    assert_eq!(zero.borrow().len(), 0);
    let one = RefCell::new(Vec::new());
    run_oaat(&one, 1, false, 2, Some(3), None);
    assert_eq!(one.borrow().len(), 1);
    let two = RefCell::new(Vec::new());
    run_oaat(&two, 1, false, 2, Some(3), Some(4));
    assert_eq!(two.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the ladder shapes stable (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_oaat(&full, i, i % 2 == 0, i + 1, Some(i + 2), Some(i + 3));
        assert_eq!(full.borrow().len(), 2, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_oaat(&guard, i, i % 2 == 0, i + 1, None, Some(i + 3));
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through the ladder.
    let order = RefCell::new(Vec::new());
    run_oaat(
        &order,
        u64::MAX,
        true,
        u64::MAX,
        Some(u64::MAX),
        Some(u64::MAX),
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert_eq!(legs[0], format!("getTargetRoute:{}", u64::MAX));
    assert_eq!(
        legs[1],
        format!(
            "routeToWorkspace:{}:{}:true:{}",
            u64::MAX,
            u64::MAX,
            u64::MAX
        )
    );
}
