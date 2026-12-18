// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `update_arc_fill` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1131` (Q0496 — size 48, SYNC,
// dom-flag): the gradient-arc geometry (the to_xy Q0497 DONE port
// DIRECT same-module). Pins from probe b278_probe.js A1-A10 (Node
// v24 host-language reimplementation; NOT original-code runs). The
// RECURSION branch (!svg — init + re-query + continue) is modelled as
// ONE retry (the JS stack-overflow path NOT modelled — A3). Citation:
// ZenBoostsEditor.mjs:1131 — the queue row Q0496 (exact line, no
// ranges).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::update_arc_fill;

// The scenario — all host-side state.
#[derive(Debug, Clone)]
struct ArcScen {
    svg: Option<u64>,
    svg_after_init: Option<u64>,
    angle1: f64,
    delta: f64,
    dist: f64,
    radius: f64,
    cx: f64,
    cy: f64,
    color1: &'static str,
    color2: &'static str,
}

impl ArcScen {
    fn happy() -> Self {
        ArcScen {
            svg: Some(101),
            svg_after_init: Some(101),
            angle1: 90.0,
            delta: 90.0,
            dist: 0.5,
            radius: 100.0,
            cx: 100.0,
            cy: 100.0,
            color1: "hsl(90deg, 50%, 55%)",
            color2: "hsl(180deg, 50%, 20%)",
        }
    }
}

/// The run — the query seam distinguishes the INITIAL call from the
/// RETRY by count (the port calls it once on the happy path, twice
/// on the recursion path).
fn run_arc(sc: &ArcScen, log: &RefCell<Vec<String>>) {
    let qcount = RefCell::new(0u32);
    update_arc_fill(
        sc.cx,
        sc.cy,
        sc.radius,
        sc.color1,
        sc.color2,
        sc.angle1,
        sc.delta,
        sc.dist,
        || {
            let n = {
                let mut c = qcount.borrow_mut();
                *c += 1;
                *c
            };
            if n == 1 {
                log.borrow_mut().push(format!("query-arc-svg:{:?}", sc.svg));
                sc.svg
            } else {
                log.borrow_mut()
                    .push(format!("query-arc-svg-retry:{:?}", sc.svg_after_init));
                sc.svg_after_init
            }
        },
        || log.borrow_mut().push("init-arc-svg".to_string()),
        |_el, sel| {
            log.borrow_mut().push(format!("query:{sel}"));
            match sel {
                "#arc-gradient" => 202,
                "#ag-stop1" => 301,
                "#ag-stop2" => 302,
                ".arc-fill" => 404,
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
}

// A1 happy: the FULL leg order (12 legs) + the d-path string. r=50;
// outerR=51; innerR=49; delta=(180-90+360)%360=90 — large=0.
#[test]
fn arc_happy_leg_order() {
    let log = RefCell::new(Vec::<String>::new());
    run_arc(&ArcScen::happy(), &log);
    assert_eq!(log.borrow().len(), 12, "the FULL leg count");
    assert_eq!(
        &log.borrow()[..7],
        &[
            "query-arc-svg:Some(101)",
            "query:#arc-gradient",
            "query:#ag-stop1",
            "set-attr:301:stop-color:hsl(90deg, 50%, 55%)",
            "query:#ag-stop2",
            "set-attr:302:stop-color:hsl(180deg, 50%, 20%)",
            "set-attr:202:x1:150",
        ]
    );
    assert_eq!(
        &log.borrow()[10..],
        &[
            "query:.arc-fill",
            "set-attr:404:d:M 151 100 A 51 51 0 0 1 100 151 L 100 149 A 49 49 0 0 0 149 100 Z",
        ]
    );
}

// A2 recursion: svg NULL — init + re-query SOME — the main legs
// CONTINUE within the SAME call (14 legs: 3 recursion heads + 11).
#[test]
fn arc_recursion_continues() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = ArcScen {
        svg: None,
        ..ArcScen::happy()
    };
    run_arc(&sc, &log);
    assert_eq!(
        &log.borrow()[..3],
        &[
            "query-arc-svg:None",
            "init-arc-svg",
            "query-arc-svg-retry:Some(101)",
        ]
    );
    assert_eq!(log.borrow().len(), 14, "the main legs ride after init");
}

// A3 recursion FAILURE: svg NULL + re-query NULL — the init + the
// TWO query legs ONLY (the single retry — the JS infinite-recursion
// stack-overflow path is NOT modelled — the divergence documented).
#[test]
fn arc_recursion_fail_single_retry() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = ArcScen {
        svg: None,
        svg_after_init: None,
        ..ArcScen::happy()
    };
    run_arc(&sc, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "query-arc-svg:None",
            "init-arc-svg",
            "query-arc-svg-retry:None",
        ],
        "the single retry — NO main legs"
    );
}

// A4 large-arc: delta=270 — (270+360)%360=270 — large=1 — the path
// carries " 0 1 1 " (the outer arc) + " 0 1 0 " (the inner arc).
#[test]
fn arc_large_arc_flag() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = ArcScen {
        delta: 270.0,
        ..ArcScen::happy()
    };
    run_arc(&sc, &log);
    let d_leg = log
        .borrow()
        .iter()
        .find(|l| l.starts_with("set-attr:404:d:"))
        .expect("the d leg")
        .clone();
    assert!(d_leg.contains(" 0 1 1 "), "the outer arc carries large=1");
    assert!(d_leg.contains(" 0 1 0 "), "the inner arc carries large=1");
}

// A5 negative delta: angle1=0, delta=-400 — angle2=-400;
// (-400-0+360)%360 = (-40)%360 = -40 (the TRUNCATED remainder — the
// Rust % operator matches the JS % — the NEGATIVE delta PASSES
// THROUGH); large = (-40 > 180) = 0 — the path carries " 0 0 1 "
// (a euclidean remainder would give 320 — large=1 — the pin fails).
#[test]
fn arc_negative_delta_truncated() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = ArcScen {
        angle1: 0.0,
        delta: -400.0,
        ..ArcScen::happy()
    };
    run_arc(&sc, &log);
    let d_leg = log
        .borrow()
        .iter()
        .find(|l| l.starts_with("set-attr:404:d:"))
        .expect("the d leg")
        .clone();
    assert!(
        d_leg.contains(" 0 0 1 "),
        "the negative delta PASSES THROUGH (large=0 — NOT euclidean)"
    );
}

// A6 innerR floor: dist=0.01, radius=100 — r=1; innerR =
// Math.max(1-1, 1) = 1 — the FLOOR rides (the path carries "A 2 2 0"
// for the outer + "A 1 1 0" for the inner).
#[test]
fn arc_inner_floor() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = ArcScen {
        dist: 0.01,
        ..ArcScen::happy()
    };
    run_arc(&sc, &log);
    let d_leg = log
        .borrow()
        .iter()
        .find(|l| l.starts_with("set-attr:404:d:"))
        .expect("the d leg")
        .clone();
    assert!(d_leg.contains("A 2 2 0"), "the outer arc (r+1=2)");
    assert!(d_leg.contains("A 1 1 0"), "the inner arc FLOORS at 1");
}

// A7 NaN poisoning: delta=NaN (the undefined secondaryDotAngleDelta —
// the host coerces) — angle2=NaN — x2/y2 NaN — the grad legs carry
// "NaN"; the path carries NaN (ox2/oy2/ix2/iy2).
#[test]
fn arc_nan_poisoning() {
    let log = RefCell::new(Vec::<String>::new());
    let sc = ArcScen {
        delta: f64::NAN,
        ..ArcScen::happy()
    };
    run_arc(&sc, &log);
    assert!(
        log.borrow().iter().any(|l| l == "set-attr:202:x2:NaN"),
        "x2 NaN"
    );
    assert!(
        log.borrow().iter().any(|l| l == "set-attr:202:y2:NaN"),
        "y2 NaN"
    );
    assert!(
        log.borrow()
            .iter()
            .any(|l| l.starts_with("set-attr:404:d:") && l.contains("NaN")),
        "the path carries NaN"
    );
}

// A8 thickness constant: outerR = r + 1; innerR = r - 1 (floored) —
// r=50 — the path carries "A 51 51 0" + "A 49 49 0".
#[test]
fn arc_thickness_constant() {
    let log = RefCell::new(Vec::<String>::new());
    run_arc(&ArcScen::happy(), &log);
    let d_leg = log
        .borrow()
        .iter()
        .find(|l| l.starts_with("set-attr:404:d:"))
        .expect("the d leg")
        .clone();
    assert!(d_leg.contains("A 51 51 0"), "the outer radius r+1");
    assert!(d_leg.contains("A 49 49 0"), "the inner radius r-1");
}

// A10 purity: identical input twice — identical legs; ×1000 runs
// (the convention).
#[test]
fn arc_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    run_arc(&ArcScen::happy(), &first);
    let expected = first.borrow().clone();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        run_arc(&ArcScen::happy(), &log);
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
