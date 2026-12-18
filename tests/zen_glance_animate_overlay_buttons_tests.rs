// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateOverlayButtons(container)` —
// `src/zen/glance/ZenGlanceManager.mjs:447` (Q1226 — size 19): the
// xOffset platform-тернар (20/-20 VERBATIM) + the animateSpring
// ({opacity: [0, 1]} + {x: [xOffset, 0]} + {duration: 200, delay:
// field - 200}) + the .then registration — 2 legs. Citation:
// ZenGlanceManager.mjs:447 — the queue row Q1226 (own line, exact,
// no range). Pins from probe b227_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::animate_overlay_buttons;
use std::cell::RefCell;

fn run_aob(
    order: &RefCell<Vec<String>>,
    container: u64,
    prefs_right_side: bool,
    duration: f64,
    promise_result: u64,
) {
    animate_overlay_buttons(
        container,
        prefs_right_side,
        duration,
        |el, o1, o2, x1, x2, dur, delay| {
            order.borrow_mut().push(format!(
                "animateSpring:{el}:{o1}:{o2}:{x1}:{x2}:{dur}:{delay}"
            ));
            promise_result
        },
        |promise| order.borrow_mut().push(format!("then:{promise}")),
    );
}

#[test]
fn unit_reference_right_side() {
    // P1: the reference right-side sequence (2 legs; xOffset 20;
    // duration 1200 → delay 1000).
    let order = RefCell::new(Vec::new());
    run_aob(&order, 11, true, 1200.0, 22);
    assert_eq!(
        *order.borrow(),
        vec!["animateSpring:11:0:1:20:0:200:1000", "then:22",]
    );
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — animateSpring FIRST, then the THEN
    // registration (the JS source order).
    let order = RefCell::new(Vec::new());
    run_aob(&order, 11, true, 1200.0, 22);
    let legs = order.borrow();
    assert_eq!(legs[0], "animateSpring:11:0:1:20:0:200:1000");
    assert_eq!(legs[1], "then:22");
}

#[test]
fn x_offset_ternary() {
    // P1: the platform-тернар — RIGHT → 20; LEFT → -20 (the
    // VERBATIM pair; the probe P1 witnesses).
    let right = RefCell::new(Vec::new());
    run_aob(&right, 11, true, 1200.0, 22);
    assert!(right.borrow()[0].contains(":20:0:200:"));
    let left = RefCell::new(Vec::new());
    run_aob(&left, 11, false, 1200.0, 22);
    assert!(left.borrow()[0].contains(":-20:0:200:"));
}

#[test]
fn delay_arithmetic() {
    // P1: the delay = field MINUS 200 — 1200 → 1000; 500 → 300
    // (the in-port IEEE 754 subtraction).
    let a = RefCell::new(Vec::new());
    run_aob(&a, 1, true, 1200.0, 2);
    assert!(a.borrow()[0].ends_with(":200:1000"));
    let b = RefCell::new(Vec::new());
    run_aob(&b, 1, true, 500.0, 2);
    assert!(b.borrow()[0].ends_with(":200:300"));
}

#[test]
fn verbatim_keyframe_literals() {
    // P1: the opacity pair 0:1 + the duration 200 are VERBATIM
    // (the port owns them; the seam carries them as args).
    let order = RefCell::new(Vec::new());
    run_aob(&order, 11, true, 1200.0, 22);
    let leg = &order.borrow()[0];
    let parts: Vec<&str> = leg.split(':').collect();
    assert_eq!(parts[2], "0"); // opacity from.
    assert_eq!(parts[3], "1"); // opacity to.
    assert_eq!(parts[6], "200"); // duration.
}

#[test]
fn then_receives_promise_handle() {
    // P1: the promise handle from animateSpring FLOWS into the
    // .then registration (handle 22 witness — the body is
    // host-wired async).
    let order = RefCell::new(Vec::new());
    run_aob(&order, 11, true, 1200.0, 22);
    assert_eq!(order.borrow()[1], "then:22");
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 2 legs ALWAYS (animateSpring + then).
    let order = RefCell::new(Vec::new());
    run_aob(&order, 1, true, 1200.0, 2);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("animateSpring"))
            .count(),
        1
    );
    assert_eq!(legs.iter().filter(|l| l.starts_with("then")).count(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 2 legs; the ternary + the delay
    // stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_aob(&order, i, i % 2 == 0, (i + 200) as f64, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 2, "iteration {i}");
        let x = if i % 2 == 0 { 20 } else { -20 };
        assert_eq!(
            legs[0],
            format!("animateSpring:{i}:0:1:{x}:0:200:{}", i),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX container handle — the legs carry it verbatim;
    // f64 extreme duration 1e15 (EXACT integer < 2^53) — the delay
    // subtraction 1e15 - 200 = 999999999999800 stays exact (the
    // Rust f64 Display form is the FULL decimal expansion — the
    // B225 lesson).
    let order = RefCell::new(Vec::new());
    run_aob(&order, u64::MAX, true, 1e15, u64::MAX);
    let legs = order.borrow();
    assert_eq!(
        legs[0],
        format!("animateSpring:{}:0:1:20:0:200:999999999999800", u64::MAX)
    );
    assert_eq!(legs[1], format!("then:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_aob(&zero, 0, false, 200.0, 0);
    assert_eq!(zero.borrow().len(), 2);
}
