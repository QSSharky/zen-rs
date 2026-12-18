// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `quickCloseGlance({closeCurrentTab =
// true, closeParentTab = true, justAnimateParent = false, clearID =
// true} = {})` — `src/zen/glance/ZenGlanceManager.mjs:1516`
// (Q1272 — size 21 — PUBLIC): the closest «.browserSidebarContainer»
// + the UNCONDITIONAL removeParentBackground delegation + the
// TWO-condition guard (!justAnimateParent && overlay →
// resetGlanceStates) + the conditional glance-id-null write —
// 2/3/4 legs. Citation: ZenGlanceManager.mjs:1516 — the queue row
// Q1272 (own line, exact, no range). Pins from probe b228_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::quick_close_glance;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_qcg(
    order: &RefCell<Vec<String>>,
    just_animate: bool,
    overlay: Option<u64>,
    clear_id: bool,
    parent_has_browser: bool,
    container_result: u64,
) {
    quick_close_glance(
        true, // closeCurrentTab (the JS default).
        true, // closeParentTab (the JS default).
        just_animate,
        clear_id,
        parent_has_browser,
        11, // the linkedBrowser handle.
        overlay,
        |browser, cls| {
            order.borrow_mut().push(format!("closest:{browser}:{cls}"));
            container_result
        },
        |has_browser, container| {
            order
                .borrow_mut()
                .push(format!("removeParentBackground:{has_browser}:{container}"));
        },
        |close_current, close_parent, has_browser, container| {
            order.borrow_mut().push(format!(
                "resetGlanceStates:{close_current}:{close_parent}:{has_browser}:{container}"
            ));
        },
        || order.borrow_mut().push("setGlanceIdNull".to_string()),
    );
}

#[test]
fn unit_reference_defaults() {
    // P1: the DEFAULTS path (justAnimate false + overlay present +
    // clearID true) — 4 legs.
    let order = RefCell::new(Vec::new());
    run_qcg(&order, false, Some(33), true, true, 22);
    assert_eq!(
        *order.borrow(),
        vec![
            "closest:11:.browserSidebarContainer",
            "removeParentBackground:true:22",
            "resetGlanceStates:true:true:true:22",
            "setGlanceIdNull",
        ]
    );
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — closest → removeParentBackground →
    // resetGlanceStates → setGlanceIdNull (the JS source order;
    // the «.browserSidebarContainer» VERBATIM class).
    let order = RefCell::new(Vec::new());
    run_qcg(&order, false, Some(33), true, true, 22);
    let legs = order.borrow();
    assert_eq!(legs[0], "closest:11:.browserSidebarContainer");
    assert_eq!(legs[1], "removeParentBackground:true:22");
}

#[test]
fn guard_just_animate() {
    // P1: justAnimateParent=true → the reset DELEGATION SKIPPED
    // (3 legs — the probe P1 justAnimate witness).
    let order = RefCell::new(Vec::new());
    run_qcg(&order, true, Some(33), true, false, 22);
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(!legs.iter().any(|l| l.starts_with("resetGlanceStates")));
}

#[test]
fn guard_no_overlay() {
    // P1: overlay=None → the reset DELEGATION SKIPPED (the
    // TRUTHINESS — the probe P1 no-overlay witness; 3 legs).
    let order = RefCell::new(Vec::new());
    run_qcg(&order, false, None, true, true, 22);
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(!legs.iter().any(|l| l.starts_with("resetGlanceStates")));
}

#[test]
fn guard_min_path() {
    // P1: justAnimate=true + clearID=false → 2 legs (closest +
    // removeParentBackground ONLY — the probe P1 min witness).
    let order = RefCell::new(Vec::new());
    run_qcg(&order, true, Some(33), false, true, 22);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert_eq!(legs[1], "removeParentBackground:true:22");
}

#[test]
fn delegation_args_flow() {
    // P1: the removeParentBackground delegation is UNCONDITIONAL
    // (the parentHasBrowser flag flows even when false — the guard
    // is INSIDE the delegate); the reset receives the 4-арг tuple.
    let order = RefCell::new(Vec::new());
    run_qcg(&order, false, Some(33), true, false, 22);
    let legs = order.borrow();
    assert_eq!(legs[1], "removeParentBackground:false:22");
    assert_eq!(legs[2], "resetGlanceStates:true:true:false:22");
}

#[test]
fn literal_leg_counts() {
    // The counts: the defaults path 4; the guard corners 3; the min
    // path 2 (the three answer shapes).
    let defaults = RefCell::new(Vec::new());
    run_qcg(&defaults, false, Some(1), true, true, 2);
    assert_eq!(defaults.borrow().len(), 4);
    let just_animate = RefCell::new(Vec::new());
    run_qcg(&just_animate, true, Some(1), true, true, 2);
    assert_eq!(just_animate.borrow().len(), 3);
    let min = RefCell::new(Vec::new());
    run_qcg(&min, true, Some(1), false, true, 2);
    assert_eq!(min.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the defaults path ALWAYS 4 (overlay Some);
    // the no-overlay path ALWAYS 3 (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_qcg(&full, false, Some(i), true, i % 2 == 0, i + 1);
        assert_eq!(full.borrow().len(), 4, "iteration {i}");
        let partial = RefCell::new(Vec::new());
        run_qcg(&partial, false, None, true, i % 2 == 0, i + 1);
        assert_eq!(partial.borrow().len(), 3, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_qcg(&order, false, Some(u64::MAX), true, true, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[1], format!("removeParentBackground:true:{}", u64::MAX));
    assert_eq!(
        legs[2],
        format!("resetGlanceStates:true:true:true:{}", u64::MAX)
    );
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_qcg(&zero, false, Some(0), true, false, 0);
    assert_eq!(zero.borrow().len(), 4);
}
