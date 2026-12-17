// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createTabOptions(currentTab, data)`
// — `src/zen/glance/ZenGlanceManager.mjs:367` (Q1221 — size 12):
// the getAttribute «usercontextid» leg + the `|| ""` fallback
// (None → the empty string) + the FIVE fixed fields + the
// ownerTab + the triggeringPrincipal + the skipRoute — 1 leg;
// the return tuple is the 8-field options record in the JS field
// order. Citation: ZenGlanceManager.mjs:367 — the queue row
// Q1221 (own line, exact, no range). Pins from probe b222_probe.js
// P5 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::create_tab_options;
use std::cell::RefCell;

fn run_cto(
    order: &RefCell<Vec<String>>,
    current_tab: u64,
    principal: u64,
    attr_result: Option<String>,
) -> (String, bool, bool, bool, bool, u64, u64, bool) {
    create_tab_options(current_tab, principal, |owner, name| {
        order
            .borrow_mut()
            .push(format!("getAttribute:{owner}:{name}"));
        attr_result.clone()
    })
}

#[test]
fn unit_reference_one_leg() {
    // P5: the reference 1-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    let tuple = run_cto(&order, 151, 161, Some("ctx-7".to_string()));
    assert_eq!(*order.borrow(), vec!["getAttribute:151:usercontextid"]);
    assert_eq!(tuple.0, "ctx-7");
}

#[test]
fn order_exact_sequence() {
    // P5: the EXACT leg — the single getAttribute «usercontextid»
    // query (the fixed fields carry NO legs — pure literals).
    let order = RefCell::new(Vec::new());
    run_cto(&order, 151, 161, Some("x".to_string()));
    assert_eq!(*order.borrow(), vec!["getAttribute:151:usercontextid"]);
}

#[test]
fn verbatim_attr_literal() {
    // P5: «usercontextid» is VERBATIM (the port owns it).
    let order = RefCell::new(Vec::new());
    run_cto(&order, 1, 2, Some("x".to_string()));
    assert!(order
        .borrow()
        .contains(&"getAttribute:1:usercontextid".to_string()));
}

#[test]
fn tuple_fixed_fields() {
    // P5: the FIVE fixed fields in the JS order —
    // skipBackgroundNotify(true) + insertTab(true) + skipLoad
    // (false) + skipAnimation(true) + skipRoute(true) — the
    // positions 1/2/3/4/7 of the tuple.
    let order = RefCell::new(Vec::new());
    let tuple = run_cto(&order, 151, 161, Some("ctx".to_string()));
    assert_eq!(tuple.1, true);
    assert_eq!(tuple.2, true);
    assert_eq!(tuple.3, false);
    assert_eq!(tuple.4, true);
    assert_eq!(tuple.7, true);
}

#[test]
fn owner_tab_flow() {
    // P5: the ownerTab field carries the current_tab handle
    // (position 5 — the JS `ownerTab: currentTab`).
    let order = RefCell::new(Vec::new());
    let tuple = run_cto(&order, 999, 161, Some("ctx".to_string()));
    assert_eq!(tuple.5, 999);
}

#[test]
fn principal_flow() {
    // P5: the triggeringPrincipal field carries the host value
    // flow (position 6 — the JS `data.triggeringPrincipal`).
    let order = RefCell::new(Vec::new());
    let tuple = run_cto(&order, 151, 888, Some("ctx".to_string()));
    assert_eq!(tuple.6, 888);
}

#[test]
fn null_attr_fallback_empty() {
    // P5: the || "" fallback — the None attr result → the EMPTY
    // string (the port owns the literal; the JS null → "" shape).
    let order = RefCell::new(Vec::new());
    let tuple = run_cto(&order, 151, 161, None);
    assert_eq!(tuple.0, "");
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the tuple stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let tuple = run_cto(&order, i, i + 1, Some(format!("ctx-{i}")));
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        assert_eq!(tuple.0, format!("ctx-{i}"), "iteration {i}");
        assert_eq!(tuple.5, i, "iteration {i}");
        assert_eq!(tuple.6, i + 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the owner/principal legs carry them.
    let order = RefCell::new(Vec::new());
    let tuple = run_cto(&order, u64::MAX, u64::MAX, Some("ctx".to_string()));
    assert_eq!(tuple.5, u64::MAX);
    assert_eq!(tuple.6, u64::MAX);
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    let tuple0 = run_cto(&zero, 0, 0, None);
    assert_eq!(tuple0.0, "");
    assert_eq!(tuple0.5, 0);
}
