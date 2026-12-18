// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shouldRedirectNavigation(uriString,
// currentWorkspaceId, win)` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:253`
// (Q2353 — size 7 — PUBLIC): the getRedirectTargetWorkspaceId
// delegation (Q2354 seam) + the DOUBLE-NEGATION TRUTHINESS
// (Some → true; None → false — the host maps the JS empty string
// to None; FINDINGS quirk) — ALWAYS 1 leg. Citation:
// ZenSpaceRoutingManager.sys.mjs:253 — the queue row Q2353 (own
// line, exact, no range). Pins from probe b232_probe.js P6 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::should_redirect_navigation;
use std::cell::RefCell;

fn run_srn(
    order: &RefCell<Vec<String>>,
    uri: &str,
    current: Option<u64>,
    window: u64,
    target: Option<u64>,
) -> bool {
    should_redirect_navigation(uri, current, window, |u, cur, win| {
        order
            .borrow_mut()
            .push(format!("getRedirectTarget:{u}:{cur:?}:{win}"));
        target
    })
}

fn reference_srn(
    order: &RefCell<Vec<String>>,
    uri: &str,
    current: Option<u64>,
    window: u64,
    target: Option<u64>,
) -> bool {
    // Independent test reference for the original body
    // (ZenSpaceRoutingManager.sys.mjs:253-259): ONE delegation
    // leg + the !! TRUTHINESS (Some → true; None → false).
    order
        .borrow_mut()
        .push(format!("getRedirectTarget:{uri}:{current:?}:{window}"));
    target.is_some()
}

#[test]
fn unit_reference_delegation() {
    // The port leg equals the independent reference (the same
    // single delegation + the same !! answer).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    let p = run_srn(&port, "u", Some(5), 6, Some(7));
    let r = reference_srn(&reference, "u", Some(5), 6, Some(7));
    assert_eq!(p, r);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn order_exact_sequence() {
    // ONE leg in the EXACT position: the arguments (uri,
    // currentWorkspaceId, window) flow into the seam in JS order
    // (the probe P6 some-leg witness).
    let order = RefCell::new(Vec::new());
    run_srn(&order, "u", Some(5), 6, Some(7));
    assert_eq!(
        *order.borrow(),
        vec!["getRedirectTarget:u:Some(5):6".to_string()]
    );
}

#[test]
fn some_target_true() {
    // The !! TRUTHINESS: Some(target) → true (the probe P6
    // some-true witness).
    let order = RefCell::new(Vec::new());
    assert!(run_srn(&order, "u", Some(5), 6, Some(7)));
}

#[test]
fn none_target_false() {
    // The !! TRUTHINESS: None → false (the probe P6 none-false
    // witness — the seam still runs; the answer is the negation).
    let order = RefCell::new(Vec::new());
    let out = run_srn(&order, "u", None, 6, None);
    assert!(!out);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn current_workspace_none_flows() {
    // The None currentWorkspaceId (the JS falsy "" → None host
    // mapping) flows into the leg VERBATIM (the seam records it).
    let order = RefCell::new(Vec::new());
    run_srn(&order, "uri-x", None, 9, Some(1));
    assert_eq!(
        *order.borrow(),
        vec!["getRedirectTarget:uri-x:None:9".to_string()]
    );
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS exactly 1 leg (the single delegation — no
    // branches in this port).
    for target in [Some(1u64), None] {
        let order = RefCell::new(Vec::new());
        run_srn(&order, "u", Some(2), 3, target);
        assert_eq!(order.borrow().len(), 1);
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the answer tracks the
    // target presence (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let yes = i % 2 == 0;
        let out = run_srn(&order, "u", Some(i), i, yes.then_some(i));
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        assert_eq!(out, yes, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // Long uri + u64::MAX handles flow verbatim into the leg.
    let order = RefCell::new(Vec::new());
    let uri = "u".repeat(4096);
    run_srn(&order, &uri, Some(u64::MAX), u64::MAX, Some(u64::MAX));
    let leg = order.borrow()[0].clone();
    assert!(leg.contains(&uri));
    assert!(leg.contains(&format!(
        "getRedirectTarget:{uri}:Some({}):{}",
        u64::MAX,
        u64::MAX
    )));
}
