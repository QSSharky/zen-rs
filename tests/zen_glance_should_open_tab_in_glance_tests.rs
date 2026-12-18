// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shouldOpenTabInGlance(tab, uri)` —
// `src/zen/glance/ZenGlanceManager.mjs:1761` (Q1282 — size 12 —
// PUBLIC method): the SIX-conjunct `&&` chain — the leading
// truthy checks (host-resolved — NO legs) + the «glance-id»
// hasAttribute leg + the lazy-pref value + the isAppTab optional
// chain + the tabDomainsDiffer leg — 0/1/2 legs with the &&
// short-circuit. Citation: ZenGlanceManager.mjs:1761 — the queue
// row Q1282 (own line, exact, no range). Pins from probe
// b224_probe.js P5 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::glance::should_open_tab_in_glance;
use std::cell::RefCell;

fn run_soto(
    order: &RefCell<Vec<String>>,
    owner: u64,
    uri: u64,
    owner_present: bool,
    owner_pinned: bool,
    has_glance_id: bool,
    lazy_pref_enabled: bool,
    is_app_tab: Option<bool>,
    domains_differ: bool,
) -> bool {
    should_open_tab_in_glance(
        owner,
        uri,
        owner_present,
        owner_pinned,
        lazy_pref_enabled,
        is_app_tab,
        |o, name| {
            order.borrow_mut().push(format!("hasAttribute:{o}:{name}"));
            has_glance_id
        },
        |o, u| {
            order.borrow_mut().push(format!("tabDomainsDiffer:{o}:{u}"));
            domains_differ
        },
    )
}

#[test]
fn unit_reference_full_path() {
    // P5: the reference full-path result + legs.
    let order = RefCell::new(Vec::new());
    let result = run_soto(&order, 3, 4, true, true, false, true, Some(true), true);
    assert!(result);
    assert_eq!(
        *order.borrow(),
        vec!["hasAttribute:3:glance-id", "tabDomainsDiffer:3:4"]
    );
}

#[test]
fn order_exact_sequence() {
    // P5: the EXACT leg order — hasAttribute BEFORE
    // tabDomainsDiffer (the && left-to-right).
    let order = RefCell::new(Vec::new());
    run_soto(&order, 3, 4, true, true, false, true, Some(true), false);
    let legs = order.borrow();
    assert_eq!(legs[0], "hasAttribute:3:glance-id");
    assert_eq!(legs[1], "tabDomainsDiffer:3:4");
}

#[test]
fn short_circuit_no_owner() {
    // P5: the owner-absent corner — 0 legs + false (the leading
    // truthy check; the seams NEVER called).
    let order = RefCell::new(Vec::new());
    let result = run_soto(&order, 1, 2, false, true, false, true, Some(true), true);
    assert!(!result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn short_circuit_no_pin() {
    // P5: the unpinned-owner corner — 0 legs + false.
    let order = RefCell::new(Vec::new());
    let result = run_soto(&order, 1, 2, true, false, false, true, Some(true), true);
    assert!(!result);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn short_circuit_glance_id() {
    // P5: the glance-id-present corner — 1 leg (the hasAttribute
    // runs, THEN the false) — the && short-circuit witness.
    let order = RefCell::new(Vec::new());
    let result = run_soto(&order, 1, 2, true, true, true, true, Some(true), true);
    assert!(!result);
    assert_eq!(*order.borrow(), vec!["hasAttribute:1:glance-id"]);
}

#[test]
fn short_circuit_lazy_pref() {
    // P5: the lazy-pref-off corner — 1 leg (hasAttribute ONLY —
    // the pref is a host value flow, NO leg).
    let order = RefCell::new(Vec::new());
    let result = run_soto(&order, 1, 2, true, true, false, false, Some(true), true);
    assert!(!result);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn short_circuit_app_tab() {
    // P5: the isAppTab corners — None AND Some(false) BOTH →
    // 1 leg + false (the optional-chain falsy; the probe P5
    // no-app witness).
    let none_order = RefCell::new(Vec::new());
    let none_result = run_soto(&none_order, 1, 2, true, true, false, true, None, true);
    assert!(!none_result);
    assert_eq!(none_order.borrow().len(), 1);
    let false_order = RefCell::new(Vec::new());
    let false_result = run_soto(
        &false_order,
        1,
        2,
        true,
        true,
        false,
        true,
        Some(false),
        true,
    );
    assert!(!false_result);
    assert_eq!(false_order.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path ALWAYS 2 legs + the
    // domainsDiffer result; the corners stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_soto(&order, i, i + 1, true, true, false, true, Some(true), true);
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        assert!(result, "iteration {i}");
        let corner = RefCell::new(Vec::new());
        run_soto(
            &corner,
            i,
            i + 1,
            false,
            true,
            false,
            true,
            Some(true),
            true,
        );
        assert_eq!(corner.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; the
    // domainsDiffer=false result flows through (the full path).
    let order = RefCell::new(Vec::new());
    let result = run_soto(
        &order,
        u64::MAX,
        u64::MAX,
        true,
        true,
        false,
        true,
        Some(true),
        false,
    );
    assert!(!result);
    assert!(order
        .borrow()
        .contains(&format!("tabDomainsDiffer:{}:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_soto(&zero, 0, 0, true, true, false, true, Some(true), true);
    assert_eq!(zero.borrow().len(), 2);
}
