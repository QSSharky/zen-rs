// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupGlancePositioning(data)` —
// `src/zen/glance/ZenGlanceManager.mjs:678` (Q1236 — size 12):
// the f64 arithmetic (top = clientY + height/2; left = clientX +
// width/2 — IEEE 754 mirrors the JS Number ops) + the «fade-out»
// removeAttribute + the «animate» true setAttribute + the
// storeOriginalPosition + the «visible» overflow — 4 legs.
// Citation: ZenGlanceManager.mjs:678 — the queue row Q1236 (own
// line, exact, no range). Pins from probe b223_probe.js P5 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::setup_glance_positioning;
use std::cell::RefCell;

/// The IN-TEST reference — the 4-leg sequence (the arithmetic
/// mirrors the probe: top = clientY + height/2; left = clientX +
/// width/2).
fn ref_sgp(
    overlay: u64,
    wrapper: u64,
    client_x: f64,
    client_y: f64,
    width: f64,
    height: f64,
) -> Vec<String> {
    let top = client_y + height / 2.0;
    let left = client_x + width / 2.0;
    vec![
        format!("removeAttribute:{overlay}:fade-out"),
        format!("setAttribute:{wrapper}:animate:true"),
        format!("storeOriginalPosition:{top}:{left}:{width}:{height}"),
        format!("setOverflow:{overlay}:visible"),
    ]
}

#[allow(clippy::too_many_arguments)]
fn run_sgp(
    order: &RefCell<Vec<String>>,
    client_x: f64,
    client_y: f64,
    width: f64,
    height: f64,
    overlay: u64,
    wrapper: u64,
) {
    setup_glance_positioning(
        client_x,
        client_y,
        width,
        height,
        overlay,
        wrapper,
        |owner, name| {
            order
                .borrow_mut()
                .push(format!("removeAttribute:{owner}:{name}"))
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"))
        },
        |top, left, w, h| {
            order
                .borrow_mut()
                .push(format!("storeOriginalPosition:{top}:{left}:{w}:{h}"));
        },
        |owner, value| {
            order
                .borrow_mut()
                .push(format!("setOverflow:{owner}:{value}"))
        },
    );
}

#[test]
fn unit_reference_four_legs() {
    // P5: the reference 4-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 3.0, 10.0, 7.0, 4.0, 88, 99);
    assert_eq!(*order.borrow(), ref_sgp(88, 99, 3.0, 10.0, 7.0, 4.0));
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn order_exact_sequence() {
    // P5: the EXACT order — removeAttribute → setAttribute →
    // storeOriginalPosition → setOverflow.
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 3.0, 10.0, 7.0, 4.0, 88, 99);
    assert_eq!(
        *order.borrow(),
        vec![
            "removeAttribute:88:fade-out",
            "setAttribute:99:animate:true",
            "storeOriginalPosition:12:6.5:7:4",
            "setOverflow:88:visible",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P5: «fade-out»/«animate»/true/«visible» are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 0.0, 0.0, 0.0, 0.0, 1, 2);
    let legs = order.borrow();
    assert!(legs.contains(&"removeAttribute:1:fade-out".to_string()));
    assert!(legs.contains(&"setAttribute:2:animate:true".to_string()));
    assert!(legs.contains(&"setOverflow:1:visible".to_string()));
}

#[test]
fn arithmetic_top_pin() {
    // P5: the top arithmetic pin — 10 + 4/2 = 12 (the store leg
    // carries the computed top).
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 0.0, 10.0, 0.0, 4.0, 1, 2);
    assert!(order.borrow()[2].starts_with("storeOriginalPosition:12:"));
}

#[test]
fn arithmetic_left_fractional_pin() {
    // P5: the left arithmetic fractional pin — 3 + 7/2 = 6.5
    // (the exact binary half — no drift).
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 3.0, 0.0, 7.0, 0.0, 1, 2);
    assert!(order.borrow()[2].contains(":6.5:"));
}

#[test]
fn store_carries_computed_pair() {
    // P5: the store leg carries (top, left, width, height) — the
    // computed pair FIRST, the raw dims after (the JS object
    // field order).
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 1.0, 2.0, 3.0, 4.0, 5, 6);
    // top = 2 + 4/2 = 4; left = 1 + 3/2 = 2.5.
    assert_eq!(order.borrow()[2], "storeOriginalPosition:4:2.5:3:4");
}

#[test]
fn fractional_quarter_pin() {
    // P5: the 0.25-step corner (the probe P5 frac witness) —
    // 0.25 + 0.5/2 = 0.5; 0.5 + 1.5/2 = 1.25.
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 0.5, 0.25, 1.5, 0.5, 1, 2);
    assert_eq!(order.borrow()[2], "storeOriginalPosition:0.5:1.25:1.5:0.5");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 4 legs; the arithmetic stable
    // (the +1.5 shift for equal inputs).
    for i in 0..1000u64 {
        let fi = i as f64;
        let order = RefCell::new(Vec::new());
        run_sgp(&order, fi, fi, fi, fi, i, i);
        let legs = order.borrow();
        assert_eq!(legs.len(), 4, "iteration {i}");
        // top = i + i/2 = i * 1.5 (the same for left).
        assert_eq!(
            legs[2],
            format!(
                "storeOriginalPosition:{}:{}:{}:{}",
                fi * 1.5,
                fi * 1.5,
                fi,
                fi
            ),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // Zero dims — the arithmetic collapses to 0:0 (the Display
    // «0» shape).
    let order = RefCell::new(Vec::new());
    run_sgp(&order, 0.0, 0.0, 0.0, 0.0, u64::MAX, u64::MAX);
    assert_eq!(order.borrow()[2], "storeOriginalPosition:0:0:0:0");
    // Moderate large values (exact binary — 1e10 representable;
    // Display gives the full decimal form, NOT exponential).
    let big = RefCell::new(Vec::new());
    run_sgp(&big, 1e10, 2e10, 3e10, 4e10, 1, 2);
    // top = 2e10 + 4e10/2 = 4e10; left = 1e10 + 3e10/2 = 2.5e10.
    assert!(big.borrow()[2].starts_with("storeOriginalPosition:40000000000:25000000000:"));
}
