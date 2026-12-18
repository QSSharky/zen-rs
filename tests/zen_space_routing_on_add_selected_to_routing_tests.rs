// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onAddSelectedToRouting(event)` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:78`
// (Q2346 — size 7 — PRIVATE): the IN-PORT TERNARY (multiselected
// ? selectedTabs : [contextTab]) + the addRouteForSelected Q2381
// delegation — ALWAYS 1 leg. Citation: ZenSpaceRoutingManager
// .sys.mjs:78 — the queue row Q2346 (own line, exact, no range).
// Pins from probe b232_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::space_routing::on_add_selected_to_routing;
use std::cell::RefCell;

fn run_oastr(
    order: &RefCell<Vec<String>>,
    multiselected: bool,
    selected_tabs: Vec<u64>,
    context_tab: u64,
    window: u64,
) {
    on_add_selected_to_routing(
        multiselected,
        selected_tabs,
        context_tab,
        window,
        |tabs, win| {
            order
                .borrow_mut()
                .push(format!("addRouteForSelected:{tabs:?}:{win}"));
        },
    );
}

#[test]
fn unit_reference_multi() {
    // The port leg equals the independent reference (the multi
    // arm — the selected array flows).
    let order = RefCell::new(Vec::new());
    run_oastr(&order, true, vec![11, 22], 33, 44);
    assert_eq!(
        *order.borrow(),
        vec!["addRouteForSelected:[11, 22]:44".to_string()]
    );
}

#[test]
fn ternary_multi_arm() {
    // multiselected=true → the selectedTabs array flows VERBATIM
    // (the probe P2 multi witness).
    let order = RefCell::new(Vec::new());
    run_oastr(&order, true, vec![11, 22], 33, 44);
    assert_eq!(order.borrow()[0], "addRouteForSelected:[11, 22]:44");
}

#[test]
fn ternary_single_arm() {
    // multiselected=false → the SINGLE contextTab wrapped in an
    // array (the probe P2 single witness).
    let order = RefCell::new(Vec::new());
    run_oastr(&order, false, vec![11, 22], 33, 44);
    assert_eq!(order.borrow()[0], "addRouteForSelected:[33]:44");
}

#[test]
fn window_flow() {
    // The window handle flows verbatim into the delegation.
    let order = RefCell::new(Vec::new());
    run_oastr(&order, false, vec![], 55, 66);
    assert_eq!(order.borrow()[0], "addRouteForSelected:[55]:66");
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS exactly 1 leg (the ternary is a pure
    // in-port computation — no extra legs).
    let order = RefCell::new(Vec::new());
    run_oastr(&order, true, vec![1], 2, 3);
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; both ternary arms stable.
    for i in 0..1000u64 {
        let multi = RefCell::new(Vec::new());
        run_oastr(&multi, true, vec![i], i + 1, i + 2);
        assert_eq!(multi.borrow().len(), 1, "iteration {i}");
        let single = RefCell::new(Vec::new());
        run_oastr(&single, false, vec![i], i + 1, i + 2);
        assert_eq!(
            single.borrow()[0],
            format!("addRouteForSelected:[{}]:{}", i + 1, i + 2),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + an EMPTY multi arm flow verbatim.
    let order = RefCell::new(Vec::new());
    run_oastr(&order, true, vec![], u64::MAX, u64::MAX);
    assert_eq!(
        order.borrow()[0],
        format!("addRouteForSelected:[]:{}", u64::MAX)
    );
    let single = RefCell::new(Vec::new());
    run_oastr(&single, false, vec![], u64::MAX, 0);
    assert_eq!(
        single.borrow()[0],
        format!("addRouteForSelected:[{}]:0", u64::MAX)
    );
}
