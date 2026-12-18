// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #animateFullOpen()` —
// `src/zen/glance/ZenGlanceManager.mjs:1911` (Q1289 — size 22 —
// ASYNC): the TWO EARLY style writes (width «100%» + height «100%»
// — the flickering-avoidance comment) + the AWAIT elementAnimate
// ORDERED seam (the VERBATIM scale triple [1, 1.005, 1] + the
// options pair {duration: 250, easing: «ease-in-out»} — the B224
// async pattern; the port is sync, the host wires the real await)
// + the FOUR style resets (scale/opacity/width/height = «») + the
// deactivateCurrentSplitView {removeDeckSelected: true} delegation
// — 8 legs. Citation: ZenGlanceManager.mjs:1911 — the queue row
// Q1289 (own line, exact, no range). Pins from probe b228_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::animate_full_open;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_afo(order: &RefCell<Vec<String>>, wrapper: u64, parent_element: u64) {
    animate_full_open(
        wrapper,
        parent_element,
        |el, value| order.borrow_mut().push(format!("setWidth:{el}:{value}")),
        |el, value| order.borrow_mut().push(format!("setHeight:{el}:{value}")),
        |el, sx1, sx2, sx3, dur, easing| {
            order.borrow_mut().push(format!(
                "elementAnimate:{el}:{sx1}:{sx2}:{sx3}:{dur}:{easing}"
            ));
        },
        |el, value| order.borrow_mut().push(format!("setScale:{el}:{value}")),
        |el, value| order.borrow_mut().push(format!("setOpacity:{el}:{value}")),
        |remove_deck| {
            order
                .borrow_mut()
                .push(format!("deactivateCurrentSplitView:{remove_deck}"))
        },
    );
}

#[test]
fn unit_reference() {
    // P4: the reference 8-leg sequence (wrapper 11 + parent 22).
    let order = RefCell::new(Vec::new());
    run_afo(&order, 11, 22);
    assert_eq!(
        *order.borrow(),
        vec![
            "setWidth:11:100%",
            "setHeight:11:100%",
            "elementAnimate:22:1:1.005:1:250:ease-in-out",
            "setScale:11:",
            "setOpacity:11:",
            "setWidth:11:",
            "setHeight:11:",
            "deactivateCurrentSplitView:true",
        ]
    );
}

#[test]
fn early_writes_first() {
    // P4: the TWO EARLY writes (width + height = «100%») PRECEDE
    // the await seam (the flickering-avoidance comment quirk).
    let order = RefCell::new(Vec::new());
    run_afo(&order, 11, 22);
    let legs = order.borrow();
    assert_eq!(legs[0], "setWidth:11:100%");
    assert_eq!(legs[1], "setHeight:11:100%");
    assert!(legs[2].starts_with("elementAnimate:"));
}

#[test]
fn await_seam_payload() {
    // P4: the elementAnimate ORDERED seam carries the VERBATIM
    // triple [1, 1.005, 1] + the options pair {250, ease-in-out};
    // the target = PARENT ELEMENT (22 — NOT the wrapper 11).
    let order = RefCell::new(Vec::new());
    run_afo(&order, 11, 22);
    assert_eq!(
        order.borrow()[2],
        "elementAnimate:22:1:1.005:1:250:ease-in-out"
    );
}

#[test]
fn four_resets_after_await() {
    // P4: the FOUR resets (scale + opacity + width + height = «»)
    // FOLLOW the await seam — in that exact order (the probe P4
    // resets witness).
    let order = RefCell::new(Vec::new());
    run_afo(&order, 11, 22);
    let legs = order.borrow();
    assert_eq!(legs[3], "setScale:11:");
    assert_eq!(legs[4], "setOpacity:11:");
    assert_eq!(legs[5], "setWidth:11:");
    assert_eq!(legs[6], "setHeight:11:");
}

#[test]
fn deactivate_last() {
    // P4: deactivateCurrentSplitView({removeDeckSelected: true}) is
    // the LAST leg (the VERBATIM option true).
    let order = RefCell::new(Vec::new());
    run_afo(&order, 11, 22);
    let legs = order.borrow();
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[7], "deactivateCurrentSplitView:true");
}

#[test]
fn verbatim_literals() {
    // P4: «100%»/«100%»/«1.005»/«250»/«ease-in-out»/«» — the port-
    // owned literals pass through the seams verbatim.
    let order = RefCell::new(Vec::new());
    run_afo(&order, 11, 22);
    let legs = order.borrow();
    assert!(legs[0].ends_with(":100%"));
    assert!(legs[1].ends_with(":100%"));
    assert!(legs[2].contains("1.005"));
    assert!(legs[2].contains("250"));
    assert!(legs[2].contains("ease-in-out"));
    assert!(legs[3].ends_with(':'));
    assert!(legs[4].ends_with(':'));
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS 8 legs (no guard branches in this port).
    let order = RefCell::new(Vec::new());
    run_afo(&order, 1, 2);
    assert_eq!(order.borrow().len(), 8);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 8 legs; the await payload stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_afo(&order, i, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 8, "iteration {i}");
        assert_eq!(
            legs[2],
            format!("elementAnimate:{}:1:1.005:1:250:ease-in-out", i + 1),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_afo(&order, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("setWidth:{}:100%", u64::MAX));
    assert_eq!(legs[7], "deactivateCurrentSplitView:true");
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_afo(&zero, 0, 0);
    assert_eq!(zero.borrow().len(), 8);
}
