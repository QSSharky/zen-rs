// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `update_circle_radius` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1097` (Q0495 — size 24, SYNC,
// dom-flag): the circle-dot scaler + the gradient-arc refresh via
// the update_arc_fill (Q0496, B278 DONE) seam. Pins from probe
// b280_probe.js C1-C9 (Node v24 host-language reimplementation; NOT
// original-code runs). The CHAIN-WITNESS test wires the REAL
// update_arc_fill into the seam — the hsl colors computed here flow
// into the updater and the d-path lands on the arc-fill element (the
// B275-B279 D6 pattern). Citation: ZenBoostsEditor.mjs:1097 — the
// queue row Q0495 (exact line, no ranges).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{update_arc_fill, update_circle_radius};

// The scenario — the host-side state.
#[derive(Debug, Clone)]
struct CircleScen {
    rect: (f64, f64, f64, f64),
    dot_distance: f64,
    dot_angle_deg: f64,
    delta: Option<f64>,
}

impl CircleScen {
    fn happy() -> Self {
        CircleScen {
            rect: (0.0, 0.0, 200.0, 100.0),
            dot_distance: 0.5,
            dot_angle_deg: 90.0,
            delta: Some(90.0),
        }
    }
}

/// The run — the logging harness (handles: gradient=101, circle=202).
fn run_circle(log: &RefCell<Vec<String>>, sc: &CircleScen) {
    update_circle_radius(
        sc.dot_distance,
        sc.dot_angle_deg,
        sc.delta,
        || {
            log.borrow_mut().push("query-gradient".to_string());
            101
        },
        |el| {
            log.borrow_mut().push(format!("rect-for:{el}"));
            sc.rect
        },
        || {
            log.borrow_mut().push("query-circle".to_string());
            202
        },
        |el, attr, value| {
            log.borrow_mut()
                .push(format!("set-attr:{el}:{attr}:{value}"));
        },
        |el, prop, value| {
            log.borrow_mut()
                .push(format!("set-prop:{el}:{prop}:{value}"));
        },
        |cx, cy, r, c1, c2| {
            log.borrow_mut()
                .push(format!("arc-fill:{cx}:{cy}:{r}:{c1}:{c2}"));
        },
    );
}

// C1 happy: the FULL leg order — 7 legs (query ×2 + rect + set-attr
// + set-prop ×2 + arc-fill). radius = (200-50)/2 = 75; cx = 100;
// cy = 50; px = 0.5×75×2 = 75 → "75px".
#[test]
fn circle_happy_leg_order() {
    let log = RefCell::new(Vec::<String>::new());
    run_circle(&log, &CircleScen::happy());
    assert_eq!(
        *log.borrow(),
        vec![
            "query-gradient",
            "rect-for:101",
            "query-circle",
            "set-attr:202:animated:false",
            "set-prop:202:width:75px",
            "set-prop:202:height:75px",
            "arc-fill:100:50:75:hsl(90deg, 50%, 55%):hsl(180deg, 50%, 20%)",
        ]
    );
}

// C2 ?? 0: delta=None — hsl_sec = hsl(90+0 deg...) — the nullish
// coalescing PORT-SIDE.
#[test]
fn circle_nullish_zero() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = CircleScen {
        delta: None,
        ..CircleScen::happy()
    };
    run_circle(&log, &sc);
    assert_eq!(
        log.borrow()[6],
        "arc-fill:100:50:75:hsl(90deg, 50%, 55%):hsl(90deg, 50%, 20%)"
    );
}

// C3 ?? NaN: delta=Some(NaN) — ?? does NOT catch NaN — 90+NaN = NaN
// — "hsl(NaNdeg, 50%, 20%)".
#[test]
fn circle_nan_rides() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = CircleScen {
        delta: Some(f64::NAN),
        ..CircleScen::happy()
    };
    run_circle(&log, &sc);
    assert_eq!(
        log.borrow()[6],
        "arc-fill:100:50:75:hsl(90deg, 50%, 55%):hsl(NaNdeg, 50%, 20%)"
    );
}

// C4 cx/cy QUIRK: rect left=999, top=999 — cx = width/2 = 100 (NO
// left), cy = height/2 = 50 (NO top) — the left/top fields UNUSED.
#[test]
fn circle_cx_no_left() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = CircleScen {
        rect: (999.0, 999.0, 200.0, 100.0),
        ..CircleScen::happy()
    };
    run_circle(&log, &sc);
    assert_eq!(
        log.borrow()[6],
        "arc-fill:100:50:75:hsl(90deg, 50%, 55%):hsl(180deg, 50%, 20%)"
    );
}

// C5 radius from width: width=300 — radius = (300-50)/2 = 125;
// dotDistance=1 — px = 1×125×2 = 250 → "250px"; the×100 → "100%".
#[test]
fn circle_radius_from_width() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = CircleScen {
        rect: (0.0, 0.0, 300.0, 100.0),
        dot_distance: 1.0,
        ..CircleScen::happy()
    };
    run_circle(&log, &sc);
    assert_eq!(
        &log.borrow()[4..7],
        &[
            "set-prop:202:width:250px",
            "set-prop:202:height:250px",
            "arc-fill:150:50:125:hsl(90deg, 100%, 55%):hsl(180deg, 100%, 20%)",
        ]
    );
}

// C6 fractional: dotAngleDeg=45.5 — "hsl(45.5deg, 50%, 55%)" + the
// SUM 135.5 — the fractional f64 rides (shortest round-trip).
#[test]
fn circle_fractional() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = CircleScen {
        dot_angle_deg: 45.5,
        ..CircleScen::happy()
    };
    run_circle(&log, &sc);
    assert_eq!(
        log.borrow()[6],
        "arc-fill:100:50:75:hsl(45.5deg, 50%, 55%):hsl(135.5deg, 50%, 20%)"
    );
}

// C7 ORDER: set-attr BEFORE the set-prop legs; the set-props BEFORE
// the arc-fill leg (the source order :1112-1119).
#[test]
fn circle_order() {
    let log = RefCell::new(Vec::<String>::new());
    run_circle(&log, &CircleScen::happy());
    assert_eq!(
        &log.borrow()[3..7],
        &[
            "set-attr:202:animated:false",
            "set-prop:202:width:75px",
            "set-prop:202:height:75px",
            "arc-fill:100:50:75:hsl(90deg, 50%, 55%):hsl(180deg, 50%, 20%)",
        ]
    );
}

// C8 set-attr VERBATIM: "animated" / "false".
#[test]
fn circle_animated_verbatim() {
    let log = RefCell::new(Vec::<String>::new());
    run_circle(&log, &CircleScen::happy());
    assert_eq!(log.borrow()[3], "set-attr:202:animated:false");
}

// CHAIN-WITNESS (the B275-B279 D6 pattern — the picker-dot family):
// the REAL update_arc_fill (Q0496, B278 DONE) wired into the
// update_arc_fill seam. The hsl colors computed by update_circle_
// radius FLOW into the updater; the d-path lands on the arc-fill
// element. Geometry: rect (0,0,200,100) — radius=75, cx=100, cy=50;
// dot_distance=0.5, angle=90, delta=90 → the updater r=37.5,
// outerR=38.5, innerR=36.5, large=0.
#[test]
fn circle_chain_witness_real_update_arc_fill() {
    let log = RefCell::new(Vec::<String>::new());
    let svg_handle = 202u64;
    update_circle_radius(
        0.5,
        90.0,
        Some(90.0),
        || {
            log.borrow_mut().push("query-gradient".to_string());
            101
        },
        |el| {
            log.borrow_mut().push(format!("rect-for:{el}"));
            (0.0, 0.0, 200.0, 100.0)
        },
        || {
            log.borrow_mut().push("query-circle".to_string());
            202
        },
        |el, attr, value| {
            log.borrow_mut()
                .push(format!("set-attr:{el}:{attr}:{value}"));
        },
        |el, prop, value| {
            log.borrow_mut()
                .push(format!("set-prop:{el}:{prop}:{value}"));
        },
        // The REAL Q0496 port via the seam — the hsl strings flow in.
        |cx, cy, r, c1, c2| {
            log.borrow_mut()
                .push(format!("arc-fill:{cx}:{cy}:{r}:{c1}:{c2}"));
            update_arc_fill(
                cx,
                cy,
                r,
                c1,
                c2,
                90.0,
                90.0,
                0.5,
                || {
                    log.borrow_mut().push(format!("query-arc-svg:{svg_handle}"));
                    Some(svg_handle)
                },
                || {
                    log.borrow_mut().push("UNEXPECTED-init-arc-svg".to_string());
                },
                |_el, sel| {
                    log.borrow_mut().push(format!("query:{sel}"));
                    match sel {
                        "#arc-gradient" => 404,
                        "#ag-stop1" => 505,
                        "#ag-stop2" => 606,
                        ".arc-fill" => 707,
                        _ => {
                            log.borrow_mut().push(format!("query-UNEXPECTED:{sel}"));
                            0
                        }
                    }
                },
                |el, attr, value| {
                    log.borrow_mut()
                        .push(format!("set-attr:{el}:{attr}:{value}"));
                },
            );
        },
    );
    let legs = log.borrow();
    assert_eq!(legs.len(), 7 + 12, "the FULL two-phase leg count");
    // The colors computed here flow into the updater.
    assert_eq!(
        legs[6],
        "arc-fill:100:50:75:hsl(90deg, 50%, 55%):hsl(180deg, 50%, 20%)"
    );
    assert_eq!(legs[7], "query-arc-svg:202");
    assert_eq!(
        legs[10], "set-attr:505:stop-color:hsl(90deg, 50%, 55%)",
        "the FIRST hsl flows into the gradient stop"
    );
    assert_eq!(
        legs[12], "set-attr:606:stop-color:hsl(180deg, 50%, 20%)",
        "the SECOND hsl flows into the gradient stop"
    );
    // The d-path (r=37.5 — outerR=38.5, innerR=36.5, large=0).
    assert_eq!(
        legs[18],
        "set-attr:707:d:M 138.5 50 A 38.5 38.5 0 0 1 100 88.5 L 100 86.5 A 36.5 36.5 0 0 0 136.5 50 Z",
        "the d-path lands with the seam-computed geometry"
    );
    assert!(
        !legs.iter().any(|l| l == "UNEXPECTED-init-arc-svg"),
        "the recursion path NEVER rides (svg is Some)"
    );
}

// C9 purity: identical input twice — identical legs; ×1000 runs
// (the convention).
#[test]
fn circle_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    run_circle(&first, &CircleScen::happy());
    let expected = first.borrow().clone();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        run_circle(&log, &CircleScen::happy());
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
