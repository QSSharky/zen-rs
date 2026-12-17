// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#isGlanceLoadAllowed(data)` —
// `src/zen/glance/ZenGlanceManager.mjs:521` (Q1230 — size 15):
// the url/principal GUARD (None/empty url → false; the 0-falsy
// principal — the B218 truthiness) + the try/catch
// checkLoadURIStrWithPrincipal seam (Err → false; Ok → true) —
// 0/1 legs. Citation: ZenGlanceManager.mjs:521 — the queue row
// Q1230 (own line, exact, no range). Pins from probe b223_probe.js
// P3 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::is_glance_load_allowed;
use std::cell::RefCell;

fn run_ilo(
    order: &RefCell<Vec<String>>,
    url: Option<&str>,
    principal: u64,
    check_result: Result<(), ()>,
) -> bool {
    is_glance_load_allowed(url, principal, |p, u| {
        order.borrow_mut().push(format!("checkLoadUri:{p}:{u}"));
        check_result
    })
}

#[test]
fn unit_reference_ok_path() {
    // P3: the reference ok-path sequence + result.
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, Some("https://example.com"), 55, Ok(()));
    assert_eq!(*order.borrow(), vec!["checkLoadUri:55:https://example.com"]);
    assert_eq!(order.borrow().len(), 1);
    assert!(result);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT leg — the single checkLoadUri (principal
    // FIRST, then url — the JS argument order).
    let order = RefCell::new(Vec::new());
    run_ilo(&order, Some("u"), 55, Ok(()));
    assert_eq!(*order.borrow(), vec!["checkLoadUri:55:u"]);
}

#[test]
fn err_path_returns_false() {
    // P3: the catch corner — the check seam Err → false (the
    // try/catch shape; the leg STILL runs — 1 leg).
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, Some("u"), 55, Err(()));
    assert_eq!(order.borrow().len(), 1);
    assert!(!result);
}

#[test]
fn guard_null_url_zero_legs() {
    // P3: the null-url guard corner — ZERO legs + false (the
    // typeof check; the seam NEVER called).
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, None, 55, Ok(()));
    assert_eq!(order.borrow().len(), 0);
    assert!(!result);
}

#[test]
fn guard_empty_url_zero_legs() {
    // P3: the empty-url guard corner — ZERO legs + false (the
    // !url.length check).
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, Some(""), 55, Ok(()));
    assert_eq!(order.borrow().len(), 0);
    assert!(!result);
}

#[test]
fn guard_zero_principal_zero_legs() {
    // P3: the zero-principal guard corner — ZERO legs + false
    // (the JS truthiness: 0 is falsy — the B218 lesson).
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, Some("u"), 0, Ok(()));
    assert_eq!(order.borrow().len(), 0);
    assert!(!result);
}

#[test]
fn ok_path_returns_true() {
    // P3: the ok path — the check seam Ok → true (the JS return
    // true after the successful check).
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, Some("u"), 1, Ok(()));
    assert!(result);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the ok path ALWAYS 1 leg + true; the
    // guard corners ALWAYS 0 legs (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_ilo(&order, Some("u"), i + 1, Ok(()));
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        assert!(result, "iteration {i}");
        let guard_order = RefCell::new(Vec::new());
        run_ilo(&guard_order, None, i + 1, Ok(()));
        assert_eq!(guard_order.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX principal — the check leg carries it verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_ilo(&order, Some("u"), u64::MAX, Ok(()));
    assert!(result);
    assert!(order
        .borrow()
        .contains(&format!("checkLoadUri:{}:u", u64::MAX)));
    // Zero principal — the guard (falsy) wins over the check.
    let zero = RefCell::new(Vec::new());
    let zero_result = run_ilo(&zero, Some("u"), 0, Ok(()));
    assert!(!zero_result);
    assert_eq!(zero.borrow().len(), 0);
}
