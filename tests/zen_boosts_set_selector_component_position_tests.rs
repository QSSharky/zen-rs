// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `set_selector_component_position` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:388` (Q0593 — size
// 45, SYNC, dom-flag). Pins from probe b276_probe.js P1–P10 (Node
// v24 host-language reimplementation; NOT original-code runs). The
// CHAIN-WITNESS test wires the REAL port into the handle_page_change
// (Q0595) seam — the §9 seam this batch CLOSES (the B275 witness
// pattern completed). Handles: selected-element=505, component=101,
// style=606.
use rewritten_rust::zen::boosts::selector_ops::{
    handle_page_change, set_selector_component_position, STATE_SELECTED,
};
use std::cell::RefCell;

// The scenario: bounds/compRect/safe/inner — the witness closures
// ride the SAME log.
struct PosScenario {
    bounds: (f64, f64, f64, f64),
    comp_rect: (f64, f64, f64, f64),
    safe: (f64, f64, f64, f64),
    inner: (f64, f64),
}

impl PosScenario {
    fn happy() -> Self {
        PosScenario {
            bounds: (100.0, 50.0, 800.0, 600.0),
            comp_rect: (0.0, 0.0, 400.0, 300.0),
            safe: (20.0, 30.0, 40.0, 50.0),
            inner: (1920.0, 1080.0),
        }
    }
}

fn run_pos(sc: &PosScenario, log: &RefCell<Vec<String>>) {
    set_selector_component_position(
        505,
        101,
        sc.safe.0,
        sc.safe.1,
        sc.safe.2,
        sc.safe.3,
        sc.inner.0,
        sc.inner.1,
        |_| {
            log.borrow_mut().push("selected-rect:505".to_string());
            sc.bounds
        },
        |_| {
            log.borrow_mut().push("component-rect:101".to_string());
            sc.comp_rect
        },
        |comp| {
            log.borrow_mut().push(format!("get-style:{comp}"));
            606
        },
        |style, pair| {
            log.borrow_mut().push(format!(
                "assign-style:[{}]",
                pair.iter()
                    .map(|(k, v)| format!("{k}:{v}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ))
        },
        |comp, value| log.borrow_mut().push(format!("transform-origin:{value}")),
    );
}

// P1 happy: top = 50+600+8 = 658 (inside [30, 740]); left =
// (1920-400)/2 = 760 (inside [50, 1460]); originX = clamp(500-760,
// 0, 400) = 0; originY = clamp(650-658, 0, 300) = 0. The FULL chain
// + the bounds read ONCE.
#[test]
fn pos_happy_full_chain() {
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&PosScenario::happy(), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "selected-rect:505",
            "component-rect:101",
            "get-style:101",
            "assign-style:[top:658px,left:760px]",
            "transform-origin:0px 0px",
        ]
    );
}

// P2: the top clamped to MAX — 1000+50+8 = 1058 > 740 → top = 740.
#[test]
fn pos_top_clamped_max() {
    let sc = PosScenario {
        bounds: (0.0, 1000.0, 100.0, 50.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(
        log.borrow()[3],
        "assign-style:[top:740px,left:760px]",
        "top = the MAX bound (innerH - compH - padding - safe.bottom)"
    );
}

// P3: the top clamped to MIN — 0+0+8 = 8 < 30 → top = 30.
#[test]
fn pos_top_clamped_min() {
    let sc = PosScenario {
        bounds: (0.0, 0.0, 100.0, 0.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(
        log.borrow()[3],
        "assign-style:[top:30px,left:760px]",
        "top = the MIN bound (padding + safe.top)"
    );
}

// P4: the left centering + MIN clamp — safe.left=60/safe.right=10 →
// min=70; compW=1800 → (1920-1800)/2 = 60 < 70 → left = 70 (max =
// 100 ≥ 70 — non-degenerate); originX = clamp(500-70, 0, 1800) = 430.
#[test]
fn pos_left_centering_min_clamp() {
    let sc = PosScenario {
        comp_rect: (0.0, 0.0, 1800.0, 300.0),
        safe: (20.0, 30.0, 60.0, 10.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(log.borrow()[3], "assign-style:[top:658px,left:70px]");
    assert_eq!(log.borrow()[4], "transform-origin:430px 0px");
}

// P4c: the DEGENERATE clamp (min > max) — compW=1900 → min = 50,
// max = 1920-1900-10-50 = -40 → js_min(js_max(10, 50), -40) = -40 —
// the OUTER min WINS (the clamp degenerates to MAX — quirk, NOT fixed).
#[test]
fn pos_degenerate_clamp_resolves_max() {
    let sc = PosScenario {
        comp_rect: (0.0, 0.0, 1900.0, 300.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(
        log.borrow()[3],
        "assign-style:[top:658px,left:-40px]",
        "min > max → the outer js_min WINS (left = max = -40)"
    );
}

// P5/P6: the origin clamps — originX MAX (P5: targetCenterX - left >
// compW → compW) + originY MAX (P6: targetBottomY - top > compH →
// compH).
#[test]
fn pos_origin_clamps_max() {
    // P5: bounds.left=1800 width=100 → center 1850; left=760 →
    // 1090 > 400 → originX = 400.
    let sc = PosScenario {
        bounds: (1800.0, 50.0, 100.0, 600.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(log.borrow()[4], "transform-origin:400px 0px");

    // P6: compH=50 → top max = 990; bounds [0,1000,100,50] → top =
    // 990; targetBottomY = 1050; 1050-990 = 60 > 50 → originY = 50.
    let sc = PosScenario {
        bounds: (0.0, 1000.0, 100.0, 50.0),
        comp_rect: (0.0, 0.0, 400.0, 50.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(log.borrow()[4], "transform-origin:0px 50px");
}

// P7: the «{}px» format with a FRACTIONAL left — compW=401 →
// (1920-401)/2 = 759.5 → "759.5px" (Rust Display).
#[test]
fn pos_fractional_px_format() {
    let sc = PosScenario {
        comp_rect: (0.0, 0.0, 401.0, 300.0),
        ..PosScenario::happy()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&sc, &log);
    assert_eq!(log.borrow()[3], "assign-style:[top:658px,left:759.5px]");
}

// P8: the bounds read ONCE — the selected-rect leg appears EXACTLY
// ONCE (bounds shared by the top computation AND targetBottomY — no
// re-read).
#[test]
fn pos_bounds_read_once() {
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&PosScenario::happy(), &log);
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|l| l.starts_with("selected-rect:"))
            .count(),
        1,
        "the bounds rect is read ONCE"
    );
}

// P9: the key order (top BEFORE left in the assign pair) + the
// transform-origin is the LAST leg (the SEPARATE write after the
// assign).
#[test]
fn pos_key_order_and_separate_origin() {
    let log = RefCell::new(Vec::<String>::new());
    run_pos(&PosScenario::happy(), &log);
    let legs = log.borrow();
    let assign = &legs[3];
    assert!(
        assign.find("top:") < assign.find("left:"),
        "top BEFORE left in the assign pair"
    );
    assert!(
        legs[4].starts_with("transform-origin:"),
        "the transform-origin write is LAST (separate)"
    );
}

// CHAIN-WITNESS (the B275 D6 pattern completed): the
// handle_page_change (Q0595) seam wired to the REAL
// set_selector_component_position (Q0593 — the §9 seam this batch
// CLOSES). Sub-run 1: the state guard PASSES (STATE_SELECTED) →
// update-highlight THEN the REAL position legs ride. Sub-run 2: the
// guard FAILS («other») → the REAL port is SILENT (no legs).
#[test]
fn pos_chain_witness_real_handle_page_change() {
    let sc = PosScenario::happy();
    // Sub-run 1: the guard PASSES.
    let log = RefCell::new(Vec::<String>::new());
    handle_page_change(
        STATE_SELECTED,
        || log.borrow_mut().push("update-highlight".to_string()),
        || {
            set_selector_component_position(
                505,
                101,
                sc.safe.0,
                sc.safe.1,
                sc.safe.2,
                sc.safe.3,
                sc.inner.0,
                sc.inner.1,
                |_| {
                    log.borrow_mut().push("selected-rect:505".to_string());
                    sc.bounds
                },
                |_| {
                    log.borrow_mut().push("component-rect:101".to_string());
                    sc.comp_rect
                },
                |comp| {
                    log.borrow_mut().push(format!("get-style:{comp}"));
                    606
                },
                |style, pair| {
                    log.borrow_mut().push(format!(
                        "assign-style:[{}]",
                        pair.iter()
                            .map(|(k, v)| format!("{k}:{v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    ))
                },
                |comp, value| log.borrow_mut().push(format!("transform-origin:{value}")),
            );
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "update-highlight",
            "selected-rect:505",
            "component-rect:101",
            "get-style:101",
            "assign-style:[top:658px,left:760px]",
            "transform-origin:0px 0px",
        ],
        "the REAL position legs ride through the handle_page_change seam"
    );

    // Sub-run 2: the guard FAILS — the REAL port is SILENT.
    let log = RefCell::new(Vec::<String>::new());
    handle_page_change(
        "other",
        || {
            log.borrow_mut()
                .push("UNEXPECTED-update-highlight".to_string())
        },
        || log.borrow_mut().push("UNEXPECTED-position".to_string()),
    );
    assert!(
        log.borrow().is_empty(),
        "the state guard FAILS → handle_page_change SILENT (no UNEXPECTED legs)"
    );
}

// P10: purity — identical input twice → identical legs; ×1000 runs
// (the convention).
#[test]
fn pos_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    run_pos(&PosScenario::happy(), &first);
    let expected = first.into_inner();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        run_pos(&PosScenario::happy(), &log);
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
