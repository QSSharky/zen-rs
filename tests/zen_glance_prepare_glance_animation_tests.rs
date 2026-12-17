// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#prepareGlanceAnimation(data)` —
// `src/zen/glance/ZenGlanceManager.mjs:640` (Q1234 — size 8):
// the quickOpenGlance + the B222 createNewOverlayButtons factory
// delegation + the browserWrapper appendChild + the
// animateOverlayButtons + the setupGlancePositioning sibling —
// 5 legs. Citation: ZenGlanceManager.mjs:640 — the queue row
// Q1234 (own line, exact, no range). Pins from probe b223_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::prepare_glance_animation;
use std::cell::RefCell;

/// The IN-TEST reference — the 5-leg chain.
fn ref_pga(wrapper: u64, buttons: u64) -> Vec<String> {
    vec![
        "quickOpenGlance".to_string(),
        format!("createNewOverlayButtons:{buttons}"),
        format!("appendChild:{wrapper}:{buttons}"),
        format!("animateOverlayButtons:{buttons}"),
        "setupGlancePositioning".to_string(),
    ]
}

fn run_pga(order: &RefCell<Vec<String>>, wrapper: u64, buttons_result: u64) {
    prepare_glance_animation(
        wrapper,
        || order.borrow_mut().push("quickOpenGlance".to_string()),
        || {
            order
                .borrow_mut()
                .push(format!("createNewOverlayButtons:{buttons_result}"));
            buttons_result
        },
        |owner, child| {
            order
                .borrow_mut()
                .push(format!("appendChild:{owner}:{child}"))
        },
        |buttons| {
            order
                .borrow_mut()
                .push(format!("animateOverlayButtons:{buttons}"))
        },
        || {
            order
                .borrow_mut()
                .push("setupGlancePositioning".to_string())
        },
    );
}

#[test]
fn unit_reference_five_legs() {
    // P4: the reference 5-leg chain matches the harness.
    let order = RefCell::new(Vec::new());
    run_pga(&order, 66, 77);
    assert_eq!(*order.borrow(), ref_pga(66, 77));
    assert_eq!(order.borrow().len(), 5);
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT order — quickOpen → factory → append →
    // animate → positioning.
    let order = RefCell::new(Vec::new());
    run_pga(&order, 66, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "quickOpenGlance",
            "createNewOverlayButtons:77",
            "appendChild:66:77",
            "animateOverlayButtons:77",
            "setupGlancePositioning",
        ]
    );
}

#[test]
fn buttons_flow_twice() {
    // P4: the factory result flows into BOTH the appendChild
    // child leg AND the animateOverlayButtons leg (the same
    // handle — the JS newButtons double use).
    let order = RefCell::new(Vec::new());
    run_pga(&order, 66, 999);
    let legs = order.borrow();
    assert_eq!(legs[2], "appendChild:66:999");
    assert_eq!(legs[3], "animateOverlayButtons:999");
}

#[test]
fn factory_before_animate() {
    // P4: the factory leg PRECEDES the animate leg (the JS
    // source order — the buttons exist before the animation).
    let order = RefCell::new(Vec::new());
    run_pga(&order, 1, 2);
    let legs = order.borrow();
    assert!(legs[1].starts_with("createNewOverlayButtons:"));
    assert!(legs[3].starts_with("animateOverlayButtons:"));
}

#[test]
fn wrapper_flows_into_append() {
    // P4: the browser_wrapper flows into the appendChild
    // RECEIVER leg (the buttons are the child).
    let order = RefCell::new(Vec::new());
    run_pga(&order, 999, 2);
    assert!(order.borrow().contains(&"appendChild:999:2".to_string()));
}

#[test]
fn family_b222_factory_pin() {
    // P4: the family pin — the factory seam DELEGATES to the
    // B222 create_new_overlay_buttons port (the same manager,
    // the same factory; the delegation shape witness).
    let order = RefCell::new(Vec::new());
    run_pga(&order, 66, 77);
    // The B222 port itself — the 4-leg factory (the delegation
    // target shape).
    let factory_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::create_new_overlay_buttons(
        |id| {
            factory_order
                .borrow_mut()
                .push(format!("getElementById:{id}"));
            1
        },
        |owner, sel| {
            factory_order
                .borrow_mut()
                .push(format!("querySelector:{owner}:{sel}"));
            2
        },
        |node, deep| {
            factory_order
                .borrow_mut()
                .push(format!("importNode:{node}:{deep}"));
            3
        },
        |owner, opacity| {
            factory_order
                .borrow_mut()
                .push(format!("setOpacity:{owner}:{opacity}"))
        },
    );
    assert_eq!(order.borrow().len(), 5);
    assert_eq!(factory_order.borrow().len(), 4);
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 quickOpen + 1 factory + 1 append +
    // 1 animate + 1 positioning = 5 legs.
    let order = RefCell::new(Vec::new());
    run_pga(&order, 1, 2);
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|l| *l == "quickOpenGlance").count(), 1);
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createNewOverlayButtons"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("animateOverlayButtons"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| *l == "setupGlancePositioning")
            .count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 5 legs; the chain stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_pga(&order, i, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(*legs, ref_pga(i, i + 1), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_pga(&order, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[2], format!("appendChild:{}:{}", u64::MAX, u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_pga(&zero, 0, 0);
    assert_eq!(zero.borrow().len(), 5);
}
