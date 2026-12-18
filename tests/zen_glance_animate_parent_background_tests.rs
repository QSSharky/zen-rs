// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateParentBackground()` —
// `src/zen/glance/ZenGlanceManager.mjs:652` (Q1235 — size 20): the
// closest «.browserSidebarContainer» + the transform scale-template
// («scale(0.97)» — the port-owned VERBATIM constant) + the opacity
// 0.3 + the animateSpring (the THREE keyframe pairs + the bounce
// 0.2) — 4 legs. Citation: ZenGlanceManager.mjs:652 — the queue row
// Q1235 (own line, exact, no range). Pins from probe b227_probe.js
// P2 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::glance::{
    animate_parent_background, ZEN_GLANCE_BACKGROUND_SCALE, ZEN_GLANCE_OPEN_BOUNCE,
};
use std::cell::RefCell;

fn run_apb(order: &RefCell<Vec<String>>, linked_browser: u64, closest_result: u64, duration: f64) {
    animate_parent_background(
        linked_browser,
        duration,
        |el, cls| {
            order.borrow_mut().push(format!("closest:{el}:{cls}"));
            closest_result
        },
        |el, value| {
            order
                .borrow_mut()
                .push(format!("setTransform:{el}:{value}"))
        },
        |el, value| order.borrow_mut().push(format!("setOpacity:{el}:{value}")),
        |el, sx1, sx2, sy1, sy2, o1, o2, dur, bounce| {
            order.borrow_mut().push(format!(
                "animateSpring:{el}:{sx1}:{sx2}:{sy1}:{sy2}:{o1}:{o2}:{dur}:{bounce}"
            ));
        },
    );
}

#[test]
fn unit_reference() {
    // P2: the reference 4-leg sequence.
    let order = RefCell::new(Vec::new());
    run_apb(&order, 33, 44, 500.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "closest:33:.browserSidebarContainer",
            "setTransform:44:scale(0.97)",
            "setOpacity:44:0.3",
            "animateSpring:44:1:0.97:1:0.97:1:0.3:500:0.2",
        ]
    );
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — closest → transform → opacity →
    // animateSpring (the JS source order).
    let order = RefCell::new(Vec::new());
    run_apb(&order, 33, 44, 500.0);
    let legs = order.borrow();
    assert!(legs[0].starts_with("closest:"));
    assert!(legs[1].starts_with("setTransform:"));
    assert!(legs[2].starts_with("setOpacity:"));
    assert!(legs[3].starts_with("animateSpring:"));
}

#[test]
fn verbatim_class() {
    // P2: «.browserSidebarContainer» is VERBATIM (the class
    // selector; the probe P2 witness).
    let order = RefCell::new(Vec::new());
    run_apb(&order, 33, 44, 500.0);
    assert!(order
        .borrow()
        .contains(&"closest:33:.browserSidebarContainer".to_string()));
}

#[test]
fn scale_template_pinned() {
    // P2: the transform value «scale(0.97)» — the port formats the
    // port-owned constant into the template string (the f64
    // Display form «0.97» — no exponent).
    let order = RefCell::new(Vec::new());
    run_apb(&order, 33, 44, 500.0);
    assert!(order
        .borrow()
        .contains(&"setTransform:44:scale(0.97)".to_string()));
}

#[test]
fn constants_pinned() {
    // P2: the port-owned VERBATIM constants — the module-level
    // JS values (ZenGlanceManager.mjs:9/:10) EXACTLY.
    assert_eq!(ZEN_GLANCE_BACKGROUND_SCALE, 0.97);
    assert_eq!(ZEN_GLANCE_OPEN_BOUNCE, 0.2);
    assert_eq!(ZEN_GLANCE_BACKGROUND_SCALE.to_string(), "0.97");
    assert_eq!(ZEN_GLANCE_OPEN_BOUNCE.to_string(), "0.2");
}

#[test]
fn spring_keyframes_pinned() {
    // P2: the THREE keyframe pairs — scaleX [1, 0.97] + scaleY [1,
    // 0.97] + opacity [1, 0.3] + the options duration (parameter) +
    // bounce 0.2 (the port-owned constant).
    let order = RefCell::new(Vec::new());
    run_apb(&order, 33, 44, 500.0);
    assert!(order
        .borrow()
        .contains(&"animateSpring:44:1:0.97:1:0.97:1:0.3:500:0.2".to_string()));
}

#[test]
fn closest_result_flows() {
    // P2: the closest RESULT flows into all three subsequent legs
    // (handle 44 witness — the JS variable reuse).
    let order = RefCell::new(Vec::new());
    run_apb(&order, 33, 44, 500.0);
    let legs = order.borrow();
    assert_eq!(legs[1], "setTransform:44:scale(0.97)");
    assert_eq!(legs[2], "setOpacity:44:0.3");
    assert!(legs[3].starts_with("animateSpring:44:"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 4 legs; the literals stable (no
    // drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_apb(&order, i, i + 1, (i + 2) as f64);
        let legs = order.borrow();
        assert_eq!(legs.len(), 4, "iteration {i}");
        assert_eq!(
            legs[1],
            format!("setTransform:{}:scale(0.97)", i + 1),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; f64 extreme
    // duration 1e300 — carried verbatim by the spring seam.
    let order = RefCell::new(Vec::new());
    run_apb(&order, u64::MAX, u64::MAX, 1e300);
    let legs = order.borrow();
    assert_eq!(
        legs[0],
        format!("closest:{}:.browserSidebarContainer", u64::MAX)
    );
    assert!(legs[3].starts_with(&format!("animateSpring:{}:", u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_apb(&zero, 0, 0, 0.0);
    assert_eq!(zero.borrow().len(), 4);
}
