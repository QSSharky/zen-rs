// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateParentBackgroundClose
// (browserSidebarContainer)` — `src/zen/glance/ZenGlanceManager.mjs
// :1267` (Q1262 — size 19): the animateSpring (the REVERSED
// keyframe pairs {scaleX: [0.97, 1]} + {scaleY: [0.97, 1]} +
// {opacity: [0.3, 1]} + the options {duration: field / 1.5} — the
// division in-port) + the .then registration (the
// clearContainerStyles body host-wired) + the browserWrapper
// opacity = 1 LAST — 3 legs. Citation: ZenGlanceManager.mjs:1267 —
// the queue row Q1262 (own line, exact, no range). Pins from probe
// b227_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::animate_parent_background_close;
use std::cell::RefCell;

fn run_apbc(
    order: &RefCell<Vec<String>>,
    container: u64,
    wrapper: u64,
    duration: f64,
    promise_result: u64,
) {
    animate_parent_background_close(
        container,
        wrapper,
        duration,
        |el, sx1, sx2, sy1, sy2, o1, o2, dur| {
            order.borrow_mut().push(format!(
                "animateSpring:{el}:{sx1}:{sx2}:{sy1}:{sy2}:{o1}:{o2}:{dur}"
            ));
            promise_result
        },
        |promise| order.borrow_mut().push(format!("then:{promise}")),
        |el, value| order.borrow_mut().push(format!("setOpacity:{el}:{value}")),
    );
}

#[test]
fn unit_reference() {
    // P4: the reference 3-leg sequence (duration 1200 → 800).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, 11, 22, 1200.0, 33);
    assert_eq!(
        *order.borrow(),
        vec![
            "animateSpring:11:0.97:1:0.97:1:0.3:1:800",
            "then:33",
            "setOpacity:22:1",
        ]
    );
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT order — animateSpring → then → setOpacity LAST
    // (the synchronous opacity write runs BEFORE the then-callback
    // fires — the FINDINGS quirk).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, 11, 22, 1200.0, 33);
    let legs = order.borrow();
    assert!(legs[0].starts_with("animateSpring:"));
    assert_eq!(legs[1], "then:33");
    assert_eq!(legs[2], "setOpacity:22:1");
}

#[test]
fn reversed_keyframes() {
    // P4: the REVERSED pairs (0.97 → 1 — the close mirrors the
    // open) + the opacity [0.3, 1] — DISTINCT от animateParent-
    // Background's open pairs (1 → 0.97).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, 11, 22, 1200.0, 33);
    assert!(order.borrow()[0].contains(":0.97:1:0.97:1:0.3:1:"));
}

#[test]
fn division_arithmetic() {
    // P4: the duration division by 1.5 — 1200 → 800; 900 → 600
    // (the in-port IEEE 754 division; binary-exact).
    let a = RefCell::new(Vec::new());
    run_apbc(&a, 1, 2, 1200.0, 3);
    assert!(a.borrow()[0].ends_with(":800"));
    let b = RefCell::new(Vec::new());
    run_apbc(&b, 1, 2, 900.0, 3);
    assert!(b.borrow()[0].ends_with(":600"));
}

#[test]
fn last_opacity_write() {
    // P4: the browserWrapper opacity = 1 is the LAST leg (after
    // the then-registration — the synchronous write; handle 22 =
    // the WRAPPER, not the container 11).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, 11, 22, 1200.0, 33);
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[2], "setOpacity:22:1");
}

#[test]
fn verbatim_constants() {
    // P4: the port-owned VERBATIM constant 0.97 (the reversed
    // pairs) + the literals 0.3/1.0/1.5 (the division divisor —
    // the probe P4 witness).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, 11, 22, 1200.0, 33);
    let leg = &order.borrow()[0];
    let parts: Vec<&str> = leg.split(':').collect();
    assert_eq!(parts[2], "0.97"); // scaleX from.
    assert_eq!(parts[3], "1"); // scaleX to.
    assert_eq!(parts[6], "0.3"); // opacity from.
    assert_eq!(parts[7], "1"); // opacity to.
}

#[test]
fn then_receives_promise_handle() {
    // P4: the promise handle from animateSpring FLOWS into the
    // .then registration (handle 33 witness — the
    // clearContainerStyles body is host-wired async).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, 11, 22, 1200.0, 33);
    assert_eq!(order.borrow()[1], "then:33");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 3 legs; the division stable (no
    // drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_apbc(&order, i, i + 1, (2 * i) as f64, i + 2);
        let legs = order.borrow();
        assert_eq!(legs.len(), 3, "iteration {i}");
        assert_eq!(legs[2], format!("setOpacity:{}:1", i + 1), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; f64 extreme
    // duration 1e300 — the division by 1.5 stays finite (≈6.67e299
    // — no overflow; the exact value is the IEEE result).
    let order = RefCell::new(Vec::new());
    run_apbc(&order, u64::MAX, u64::MAX, 1e300, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[1], format!("then:{}", u64::MAX));
    assert_eq!(legs[2], format!("setOpacity:{}:1", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_apbc(&zero, 0, 0, 0.0, 0);
    assert_eq!(zero.borrow().len(), 3);
}
