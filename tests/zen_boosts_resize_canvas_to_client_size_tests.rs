// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#resizeCanvasToClientSize(canvas)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:219` (Q0630 — size 14, SYNC):
// the STRICT !== disjunction guard (width-OR-height mismatch); the TWO
// writes in source order; the CONDITIONAL viewport leg (the
// #webglContext truthiness); the 0,0 literals. Pins from probe
// b260_probe.js R1–R8 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::resize_canvas_to_client_size;
use std::cell::RefCell;

fn run(
    canvas_width: u64,
    canvas_height: u64,
    inner_width: u64,
    inner_height: u64,
    webgl: Option<u64>,
    log: &RefCell<Vec<String>>,
) {
    resize_canvas_to_client_size(
        42,
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        webgl,
        |canvas, w| log.borrow_mut().push(format!("setWidth:{canvas}:{w}")),
        |canvas, h| log.borrow_mut().push(format!("setHeight:{canvas}:{h}")),
        |gl, x, y, w, h| {
            log.borrow_mut()
                .push(format!("viewport:{gl}:{x}:{y}:{w}:{h}"))
        },
    );
}

#[test]
fn unit_match_silent() {
    // R1/R7: the equal dimensions — the STRICT !== guard — SILENT no-op
    // (zero legs; 0 === 0 matches).
    let log = RefCell::new(Vec::<String>::new());
    run(100, 50, 100, 50, Some(31), &log);
    assert!(log.borrow().is_empty());
    let log = RefCell::new(Vec::<String>::new());
    run(0, 0, 0, 0, Some(31), &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_width_mismatch_three_legs() {
    // R2: the width mismatch — the THREE legs in order: setWidth →
    // setHeight → viewport.
    let log = RefCell::new(Vec::<String>::new());
    run(101, 50, 100, 50, Some(31), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "setWidth:42:100".to_string(),
            "setHeight:42:50".to_string(),
            "viewport:31:0:0:100:50".to_string(),
        ]
    );
}

#[test]
fn unit_height_mismatch_three_legs() {
    // R3: the height-ONLY mismatch — the disjunction fires the same
    // THREE legs.
    let log = RefCell::new(Vec::<String>::new());
    run(100, 51, 100, 50, Some(31), &log);
    assert_eq!(log.borrow().len(), 3);
    assert_eq!(log.borrow()[2], "viewport:31:0:0:100:50");
}

#[test]
fn unit_both_mismatch() {
    // R4: the both-dims mismatch — still the THREE legs (the
    // disjunction is not additive).
    let log = RefCell::new(Vec::<String>::new());
    run(1, 2, 100, 50, Some(31), &log);
    assert_eq!(log.borrow().len(), 3);
}

#[test]
fn unit_null_webgl_two_legs() {
    // R5: the #webglContext TRUTHINESS — None → the writes WITHOUT the
    // viewport leg.
    let log = RefCell::new(Vec::<String>::new());
    run(101, 50, 100, 50, None, &log);
    assert_eq!(
        *log.borrow(),
        vec!["setWidth:42:100".to_string(), "setHeight:42:50".to_string()]
    );
}

#[test]
fn unit_viewport_args_verbatim() {
    // R6: the viewport arguments — the 0,0 literals PORT-SIDE + the
    // inner dimensions VERBATIM.
    let log = RefCell::new(Vec::<String>::new());
    run(101, 51, 320, 240, Some(31), &log);
    assert_eq!(log.borrow()[2], "viewport:31:0:0:320:240");
}

#[test]
fn purity_1000_guard_matrix() {
    // R8 / purity x1000: the guard matrix × the webgl truthiness match
    // the independent reference over the spread — stable answers.
    for i in 0..1000 {
        let mismatch_w = i % 3 != 0;
        let mismatch_h = i % 5 == 0;
        let cw = if mismatch_w { 101 } else { 100 };
        let ch = if mismatch_h { 51 } else { 50 };
        let webgl = if i % 2 == 0 { Some(31) } else { None };
        let log = RefCell::new(Vec::<String>::new());
        run(cw, ch, 100, 50, webgl, &log);
        let mismatch = cw != 100 || ch != 50;
        let want_len = if mismatch {
            if webgl.is_some() {
                3
            } else {
                2
            }
        } else {
            0
        };
        assert_eq!(log.borrow().len(), want_len, "case {i}");
        if mismatch && webgl.is_some() {
            assert_eq!(log.borrow()[2], "viewport:31:0:0:100:50", "case {i}");
        }
    }
}
