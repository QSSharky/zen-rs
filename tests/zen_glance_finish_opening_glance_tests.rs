// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `finishOpeningGlance()` —
// `src/zen/glance/ZenGlanceManager.mjs:1814` (Q1285 — size 10 —
// PUBLIC method): the _invalidateCachedTabs + the
// updateTabsContainers + the «zen-glance-overlay» class removal
// + the clearContainerStyles + the animatingFullOpen false +
// the closeGlance({noAnimation: true, skipPermitUnload: true})
// + the deleteGlance of the CURRENT id — 7 legs. Citation:
// ZenGlanceManager.mjs:1814 — the queue row Q1285 (own line,
// exact, no range). Pins from probe b221_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::finish_opening_glance;
use std::cell::RefCell;

/// The IN-TEST reference — the 7-leg teardown.
fn ref_fog(overlay: u64, wrapper: u64, glance_id: u64) -> Vec<String> {
    vec![
        "invalidateCachedTabs".to_string(),
        "updateTabsContainers".to_string(),
        format!("classRemove:{overlay}:zen-glance-overlay"),
        format!("clearContainerStyles:{wrapper}"),
        "setAnimatingFullOpen:false".to_string(),
        "closeGlance:true:true".to_string(),
        format!("deleteGlance:{glance_id}"),
    ]
}

fn run_fog(
    order: &RefCell<Vec<String>>,
    overlay: u64,
    browser_wrapper: u64,
    current_glance_id: u64,
) {
    finish_opening_glance(
        overlay,
        browser_wrapper,
        current_glance_id,
        || order.borrow_mut().push("invalidateCachedTabs".to_string()),
        || order.borrow_mut().push("updateTabsContainers".to_string()),
        |owner, cls| {
            order
                .borrow_mut()
                .push(format!("classRemove:{owner}:{cls}"))
        },
        |owner| {
            order
                .borrow_mut()
                .push(format!("clearContainerStyles:{owner}"))
        },
        |value| {
            order
                .borrow_mut()
                .push(format!("setAnimatingFullOpen:{value}"))
        },
        |no_anim, skip_permit| {
            order
                .borrow_mut()
                .push(format!("closeGlance:{no_anim}:{skip_permit}"));
        },
        |id| order.borrow_mut().push(format!("deleteGlance:{id}")),
    );
}

#[test]
fn unit_reference_seven_legs() {
    // P5: the reference 7-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_fog(&order, 110, 121, 131);
    assert_eq!(*order.borrow(), ref_fog(110, 121, 131));
    assert_eq!(order.borrow().len(), 7);
}

#[test]
fn order_exact_sequence() {
    // P5: the EXACT order — invalidate → update → classRemove →
    // clear → animatingFullOpen → closeGlance → deleteGlance.
    let order = RefCell::new(Vec::new());
    run_fog(&order, 110, 121, 131);
    assert_eq!(
        *order.borrow(),
        vec![
            "invalidateCachedTabs",
            "updateTabsContainers",
            "classRemove:110:zen-glance-overlay",
            "clearContainerStyles:121",
            "setAnimatingFullOpen:false",
            "closeGlance:true:true",
            "deleteGlance:131",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P5: «zen-glance-overlay» VERBATIM + the animatingFullOpen
    // false + the closeGlance option pair (true, true).
    let order = RefCell::new(Vec::new());
    run_fog(&order, 1, 2, 3);
    let legs = order.borrow();
    assert!(legs.contains(&"classRemove:1:zen-glance-overlay".to_string()));
    assert!(legs.contains(&"setAnimatingFullOpen:false".to_string()));
    assert!(legs.contains(&"closeGlance:true:true".to_string()));
}

#[test]
fn close_glance_options_pair() {
    // P5: the closeGlance options — noAnimation=true AND
    // skipPermitUnload=true (the VERBATIM pair; both legs true).
    let order = RefCell::new(Vec::new());
    run_fog(&order, 1, 2, 3);
    assert_eq!(order.borrow()[5], "closeGlance:true:true");
}

#[test]
fn delete_carries_current_id() {
    // P5: the deleteGlance leg carries the CURRENT glance id
    // (the field read is a host-side value flow — the leg
    // witness of the id flow).
    let order = RefCell::new(Vec::new());
    run_fog(&order, 110, 121, 131);
    let legs = order.borrow();
    assert_eq!(legs[6], "deleteGlance:131");
}

#[test]
fn overlay_remove_before_clear() {
    // P5: the class removal PRECEDES the clearContainerStyles
    // (the JS source order — the overlay teardown first).
    let order = RefCell::new(Vec::new());
    run_fog(&order, 110, 121, 131);
    let legs = order.borrow();
    assert!(legs[2].starts_with("classRemove:"));
    assert!(legs[3].starts_with("clearContainerStyles:"));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 7 legs — 2 globals + 1 classRemove +
    // 1 clear + 1 animating + 1 close + 1 delete.
    let order = RefCell::new(Vec::new());
    run_fog(&order, 1, 2, 3);
    let legs = order.borrow();
    assert_eq!(legs.len(), 7);
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("classRemove")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("deleteGlance"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("closeGlance")).count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 7 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_fog(&order, i, i + 1, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 7, "iteration {i}");
        assert_eq!(*legs, ref_fog(i, i + 1, i + 2), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_fog(&order, u64::MAX, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[6], format!("deleteGlance:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_fog(&zero, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 7);
}
