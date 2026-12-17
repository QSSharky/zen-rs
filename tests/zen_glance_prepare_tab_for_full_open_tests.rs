// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#prepareTabForFullOpen()` —
// `src/zen/glance/ZenGlanceManager.mjs:1894` (Q1288 — size 13):
// the «zen-glance-tab» removal + the clearContainerStyles + the
// «glance-id» removals ×2 + the selectedTab set + the closest
// «.browserSidebarContainer» + the «zen-glance-background» class
// removal + the _visuallySelected false + the TabStateFlusher.
// flush — 9 legs. Citation: ZenGlanceManager.mjs:1894 — the
// queue row Q1288 (own line, exact, no range). Pins from probe
// b220_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::prepare_tab_for_full_open;
use std::cell::RefCell;

/// The IN-TEST reference — the 9-leg sequence.
fn ref_pfo(
    current_tab: u64,
    parent_tab: u64,
    wrapper: u64,
    linked: u64,
    sidebar: u64,
) -> Vec<String> {
    vec![
        format!("removeAttr:{current_tab}:zen-glance-tab"),
        format!("clearContainerStyles:{wrapper}"),
        format!("removeAttr:{current_tab}:glance-id"),
        format!("removeAttr:{parent_tab}:glance-id"),
        format!("setSelectedTab:{current_tab}"),
        format!("closest:{parent_tab}:.browserSidebarContainer"),
        format!("removeClass:{sidebar}:zen-glance-background"),
        format!("setVisuallySelected:{parent_tab}:false"),
        format!("flushTabState:{linked}"),
    ]
}

#[allow(clippy::too_many_arguments)]
fn run_pfo(
    order: &RefCell<Vec<String>>,
    current_tab: u64,
    parent_tab: u64,
    wrapper: u64,
    linked: u64,
    sidebar: u64,
) {
    prepare_tab_for_full_open(
        current_tab,
        parent_tab,
        wrapper,
        linked,
        |owner, name| {
            order
                .borrow_mut()
                .push(format!("removeAttr:{owner}:{name}"))
        },
        |owner| {
            order
                .borrow_mut()
                .push(format!("clearContainerStyles:{owner}"))
        },
        |owner| order.borrow_mut().push(format!("setSelectedTab:{owner}")),
        |owner, sel| {
            order.borrow_mut().push(format!("closest:{owner}:{sel}"));
            sidebar
        },
        |owner, cls| {
            order
                .borrow_mut()
                .push(format!("removeClass:{owner}:{cls}"))
        },
        |owner, value| {
            order
                .borrow_mut()
                .push(format!("setVisuallySelected:{owner}:{value}"))
        },
        |owner| order.borrow_mut().push(format!("flushTabState:{owner}")),
    );
}

#[test]
fn unit_reference_nine_legs() {
    // P4: the reference 9-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 77, 88, 99, 100, 110);
    assert_eq!(*order.borrow(), ref_pfo(77, 88, 99, 100, 110));
    assert_eq!(order.borrow().len(), 9);
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT order — removeAttr(zen-glance-tab) → clear →
    // removeAttr(glance-id) ×2 → setSelected → closest →
    // removeClass → visuallySelected → flush.
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 77, 88, 99, 100, 110);
    assert_eq!(
        *order.borrow(),
        vec![
            "removeAttr:77:zen-glance-tab",
            "clearContainerStyles:99",
            "removeAttr:77:glance-id",
            "removeAttr:88:glance-id",
            "setSelectedTab:77",
            "closest:88:.browserSidebarContainer",
            "removeClass:110:zen-glance-background",
            "setVisuallySelected:88:false",
            "flushTabState:100",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P4: «zen-glance-tab»/«glance-id»/«zen-glance-background»/
    // «.browserSidebarContainer» are VERBATIM; the visually-
    // selected value is VERBATIM false.
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 1, 2, 3, 4, 5);
    let legs = order.borrow();
    assert!(legs.contains(&"removeAttr:1:zen-glance-tab".to_string()));
    assert!(legs.contains(&"removeAttr:1:glance-id".to_string()));
    assert!(legs.contains(&"removeAttr:2:glance-id".to_string()));
    assert!(legs.contains(&"removeClass:5:zen-glance-background".to_string()));
    assert!(legs.contains(&"closest:2:.browserSidebarContainer".to_string()));
    assert!(legs.contains(&"setVisuallySelected:2:false".to_string()));
}

#[test]
fn glance_id_removed_twice() {
    // P4: the «glance-id» removal ×2 — the CURRENT tab AND the
    // parent tab (the two-owner pair; the literal-leg count pin).
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 77, 88, 99, 100, 110);
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|l| l.ends_with(":glance-id")).count(), 2);
    // The two owners differ (tab vs parent).
    assert_eq!(legs[2], "removeAttr:77:glance-id");
    assert_eq!(legs[3], "removeAttr:88:glance-id");
}

#[test]
fn flush_carries_current_tab_browser() {
    // P4: the TabStateFlusher.flush carries the CURRENT tab's
    // linkedBrowser (NOT the parent's — the handle-flow pin).
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 77, 88, 99, 100, 110);
    let legs = order.borrow();
    assert_eq!(legs[8], "flushTabState:100");
    assert_ne!(legs[8], "flushTabState:88");
}

#[test]
fn sidebar_chain_flow() {
    // P4: the closest chain — the parent tab is the receiver; the
    // removeClass carries the SIDEBAR result (not the parent).
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 1, 22, 33, 44, 55);
    let legs = order.borrow();
    assert_eq!(legs[5], "closest:22:.browserSidebarContainer");
    assert_eq!(legs[6], "removeClass:55:zen-glance-background");
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 3 removeAttr + 1 clear + 1 setSelected +
    // 1 closest + 1 removeClass + 1 visually + 1 flush = 9.
    let order = RefCell::new(Vec::new());
    run_pfo(&order, 1, 2, 3, 4, 5);
    let legs = order.borrow();
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("removeAttr")).count(),
        3
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("clearContainerStyles"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setSelectedTab"))
            .count(),
        1
    );
    assert_eq!(legs.iter().filter(|l| l.starts_with("closest")).count(), 1);
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("removeClass")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setVisuallySelected"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("flushTabState"))
            .count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 9 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_pfo(&order, i, i + 1, i + 2, i + 3, i + 4);
        let legs = order.borrow();
        assert_eq!(legs.len(), 9, "iteration {i}");
        assert_eq!(
            *legs,
            ref_pfo(i, i + 1, i + 2, i + 3, i + 4),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_pfo(&order, u64::MAX, u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("removeAttr:{}:zen-glance-tab", u64::MAX));
    assert_eq!(legs[8], format!("flushTabState:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_pfo(&zero, 0, 0, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 9);
}
