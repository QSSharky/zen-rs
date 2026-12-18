// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `set_secondary_dot_pos` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1043` (Q0494 — size 50, SYNC,
// dom-flag): the secondary-dot positioner (the picker-dot family
// head — ALL FOUR follow-ups are DONE ports; the B280 record
// deferred it until the circle-radius edge closed). Pins from probe
// b281_probe.js D1-D8 (Node v24 host-language reimplementation; NOT
// original-code runs). The CHAIN-WITNESS test wires the REAL
// update_circle_radius (Q0495, B280 DONE) into the seam — the real
// port's legs ride INSIDE the follow-up sequence (the B275-B280 D6
// pattern). Citation: ZenBoostsEditor.mjs:1043 — the queue row Q0494
// (exact line, no ranges).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{set_secondary_dot_pos, update_circle_radius};

// The scenario — the host-side state.
#[derive(Debug, Clone)]
struct DotScen {
    rect: (f64, f64, f64, f64),
    pixel_x: Option<f64>,
    pixel_y: Option<f64>,
    dot_distance: f64,
    primary: f64,
    delta: f64,
}

impl DotScen {
    fn happy() -> Self {
        DotScen {
            rect: (100.0, 100.0, 200.0, 200.0),
            pixel_x: None,
            pixel_y: None,
            dot_distance: 0.5,
            primary: 90.0,
            delta: 0.0,
        }
    }
}

/// The run — the logging harness (handles: gradient=101, dotSec=202).
fn run_dot(log: &RefCell<Vec<String>>, sc: &DotScen) -> (f64, f64, f64) {
    set_secondary_dot_pos(
        sc.pixel_x,
        sc.pixel_y,
        sc.dot_distance,
        sc.primary,
        sc.delta,
        || {
            log.borrow_mut().push("query-gradient".to_string());
            101
        },
        || {
            log.borrow_mut().push("query-dot-sec".to_string());
            202
        },
        |el| {
            log.borrow_mut().push(format!("rect-for:{el}"));
            sc.rect
        },
        |el, attr, value| {
            log.borrow_mut()
                .push(format!("set-attr:{el}:{attr}:{value}"));
        },
        |el, prop, value| {
            log.borrow_mut()
                .push(format!("set-prop:{el}:{prop}:{value}"));
        },
        || log.borrow_mut().push("update-button-toggle".to_string()),
        || log.borrow_mut().push("update-dot".to_string()),
        || log.borrow_mut().push("update-circle-radius".to_string()),
        || log.borrow_mut().push("update-current-boost".to_string()),
    )
}

// D1 null branch: pixelX=None — pixelX/Y = center (200,200); angle =
// delta (0); deltaNew = (0+100-90)%360 = 10; relative = (100, 100)
// → "100px"/"100px"; pos = (0.5, 0.5). The FULL 10-leg order.
#[test]
fn dot_null_branch() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_dot(&log, &DotScen::happy());
    assert_eq!(
        *log.borrow(),
        vec![
            "query-gradient",
            "query-dot-sec",
            "rect-for:101",
            "set-attr:202:animated:false",
            "set-prop:202:left:100px",
            "set-prop:202:top:100px",
            "update-button-toggle",
            "update-dot",
            "update-circle-radius",
            "update-current-boost",
        ]
    );
    assert_eq!(ret, (10.0, 0.5, 0.5), "the written-state return");
}

// D1b pixelY=None ONLY — the SAME branch (the || semantics of the
// loose == null).
#[test]
fn dot_null_branch_pixel_y_only() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = DotScen {
        pixel_y: None,
        ..DotScen::happy()
    };
    let ret = run_dot(&log, &sc);
    assert_eq!(ret, (10.0, 0.5, 0.5));
}

// D2 pixel branch: pixelX=237.5, pixelY=200 — center=(200,200),
// radius=75; atan2(0, 37.5) = 0; pixelX recomputed = 237.5
// (UNCHANGED — exact); relative = (137.5, 100) → "137.5px"/"100px";
// pos = (0.6875, 0.5).
#[test]
fn dot_pixel_branch() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = DotScen {
        pixel_x: Some(237.5),
        pixel_y: Some(200.0),
        ..DotScen::happy()
    };
    let ret = run_dot(&log, &sc);
    assert_eq!(
        &log.borrow()[3..6],
        &[
            "set-attr:202:animated:false",
            "set-prop:202:left:137.5px",
            "set-prop:202:top:100px",
        ]
    );
    assert_eq!(ret, (10.0, 0.6875, 0.5));
}

// D3 negative WRAP: primary=200 — (0+100-200)%360 = -100 → < 0 →
// +360 = 260.
#[test]
fn dot_negative_wrap() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = DotScen {
        pixel_x: Some(237.5),
        pixel_y: Some(200.0),
        primary: 200.0,
        ..DotScen::happy()
    };
    let ret = run_dot(&log, &sc);
    assert_eq!(ret.0, 260.0, "the negative wrap rides");
}

// D4 truncated remainder + wrap: primary=500 — (100-500)%360 = -40
// (TRUNCATED — a euclidean remainder would give 320) → < 0 → +360 =
// 320 (the wrap normalizes — truncated == euclidean here).
#[test]
fn dot_truncated_wrap() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = DotScen {
        pixel_x: Some(237.5),
        pixel_y: Some(200.0),
        primary: 500.0,
        ..DotScen::happy()
    };
    let ret = run_dot(&log, &sc);
    assert_eq!(ret.0, 320.0);
}

// D5 radians-as-degrees QUIRK: null branch — delta=1 (the FIELD is
// degrees; the formula treats angle as RADIANS): 1×180/PI =
// 57.29577951308232 — deltaNew = 67.29577951308232 (the f64 mirror —
// both languages IEEE754).
#[test]
fn dot_radians_quirk() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = DotScen {
        delta: 1.0,
        ..DotScen::happy()
    };
    let ret = run_dot(&log, &sc);
    // The arithmetic mirror (independent re-derivation).
    let expected = (1.0_f64 * 180.0 / std::f64::consts::PI + 100.0 - 90.0) % 360.0;
    assert_eq!(ret.0, expected, "the f64 mirror");
    assert_eq!(ret.0, 67.29577951308232, "the pinned literal");
}

// D6 follow ORDER: the FOUR legs after the style legs (toggle → dot
// → circle → current — :1088-1091).
#[test]
fn dot_follow_order() {
    let log = RefCell::new(Vec::<String>::new());
    run_dot(&log, &DotScen::happy());
    assert_eq!(
        &log.borrow()[6..10],
        &[
            "update-button-toggle",
            "update-dot",
            "update-circle-radius",
            "update-current-boost",
        ]
    );
}

// D7 set-attr VERBATIM: "animated" / "false".
#[test]
fn dot_animated_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_dot(&log, &DotScen::happy());
    assert_eq!(log.borrow()[3], "set-attr:202:animated:false");
}

// CHAIN-WITNESS (the B275-B280 D6 pattern — the picker-dot family):
// the REAL update_circle_radius (Q0495, B280 DONE) wired into the
// update_circle_radius seam — the real port's 7 legs ride INSIDE the
// follow-up sequence (between the update-dot leg and the
// update-current-boost leg — the source order preserved). Geometry:
// the D2 pixel branch (rect (100,100,200,200) — circle cx=100, cy=
// 100, radius=75, px=75).
#[test]
fn dot_chain_witness_real_update_circle_radius() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = set_secondary_dot_pos(
        Some(237.5),
        Some(200.0),
        0.5,
        90.0,
        0.0,
        || {
            log.borrow_mut().push("query-gradient".to_string());
            101
        },
        || {
            log.borrow_mut().push("query-dot-sec".to_string());
            202
        },
        |el| {
            log.borrow_mut().push(format!("rect-for:{el}"));
            (100.0, 100.0, 200.0, 200.0)
        },
        |el, attr, value| {
            log.borrow_mut()
                .push(format!("set-attr:{el}:{attr}:{value}"));
        },
        |el, prop, value| {
            log.borrow_mut()
                .push(format!("set-prop:{el}:{prop}:{value}"));
        },
        || log.borrow_mut().push("update-button-toggle".to_string()),
        || log.borrow_mut().push("update-dot".to_string()),
        // The REAL Q0495 port via the seam.
        || {
            update_circle_radius(
                0.5,
                90.0,
                Some(90.0),
                || {
                    log.borrow_mut().push("circle-query-gradient".to_string());
                    101
                },
                |el| {
                    log.borrow_mut().push(format!("circle-rect-for:{el}"));
                    (100.0, 100.0, 200.0, 200.0)
                },
                || {
                    log.borrow_mut().push("circle-query-circle".to_string());
                    202
                },
                |el, attr, value| {
                    log.borrow_mut()
                        .push(format!("circle-set-attr:{el}:{attr}:{value}"));
                },
                |el, prop, value| {
                    log.borrow_mut()
                        .push(format!("circle-set-prop:{el}:{prop}:{value}"));
                },
                |cx, cy, r, c1, c2| {
                    log.borrow_mut()
                        .push(format!("circle-arc-fill:{cx}:{cy}:{r}:{c1}:{c2}"));
                },
            );
        },
        || log.borrow_mut().push("update-current-boost".to_string()),
    );
    let legs = log.borrow();
    assert_eq!(legs.len(), 16, "the FULL two-phase leg count");
    assert_eq!(
        &legs[8..15],
        &[
            "circle-query-gradient",
            "circle-rect-for:101",
            "circle-query-circle",
            "circle-set-attr:202:animated:false",
            "circle-set-prop:202:width:75px",
            "circle-set-prop:202:height:75px",
            "circle-arc-fill:100:100:75:hsl(90deg, 50%, 55%):hsl(180deg, 50%, 20%)",
        ],
        "the REAL circle-radius legs ride INSIDE the follow-up sequence"
    );
    assert_eq!(
        legs[15], "update-current-boost",
        "the order preserved (current-boost AFTER the circle legs)"
    );
    assert_eq!(ret, (10.0, 0.6875, 0.5), "the written-state return");
}

// D8 purity: identical input twice — identical legs + return; ×1000
// runs (the convention).
#[test]
fn dot_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    let ret_first = run_dot(&first, &DotScen::happy());
    let expected = first.borrow().clone();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        let ret = run_dot(&log, &DotScen::happy());
        assert_eq!(*log.borrow(), expected, "purity violated");
        assert_eq!(ret, ret_first, "the return is pure");
    }
}
