// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init_captured_site` — `src/zen/boosts/
// ZenBoostShareDialog.mjs:161` (Q0426 — size 27, ASYNC): the
// disjunctive canvas/windowGlobal guard (SILENT early return), the
// `devicePixelRatio || 1` scale (0/NaN/nullish -> 1), the canvas
// dimension writes, the HOST-SIDE await drawSnapshot(null, scale,
// "rgb(255,255,255)"), the catch -> console.error + RETURN, the success
// legs IN ORDER (unload listener + hasScreenshot + view triple +
// drawScreenshot + initScreenshotFraming) + the snapshot written-state
// return. Pins from probe b402_probe.mjs C1-C5.
use rewritten_rust::zen::boosts::init_captured_site;
use std::cell::RefCell;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The FIXED handles: canvas=201, window_global=202, win=203; the
// snapshot handle yielded by the draw_snapshot seam = 301.
const CANVAS_EL: u64 = 201;
const WINDOW_GLOBAL_EL: u64 = 202;
const WIN_EL: u64 = 203;
const SNAPSHOT_HANDLE: u64 = 301;
const CLIENT_WIDTH: f64 = 100.0;
const CLIENT_HEIGHT: f64 = 50.0;

/// The run — ALL witness seams onto ONE shared log (order witness). The
/// draw_snapshot seam logs the FOUR arguments (the null FIRST arg rides
/// as the explicit None carrier, Debug-formatted) and delivers the
/// RESOLVED await result (the B205 precedent — the await is HOST-SIDE).
fn run(
    log: &RefCell<Vec<String>>,
    canvas: Option<u64>,
    window_global: Option<u64>,
    dpr: Option<f64>,
    snapshot_result: Result<u64, String>,
) -> Option<u64> {
    init_captured_site(
        canvas,
        window_global,
        dpr,
        CLIENT_WIDTH,
        CLIENT_HEIGHT,
        WIN_EL,
        {
            move |el: u64, width: f64| {
                log.borrow_mut().push(format!("canvas-width:{el}={width}"));
            }
        },
        {
            move |el: u64, height: f64| {
                log.borrow_mut()
                    .push(format!("canvas-height:{el}={height}"));
            }
        },
        {
            move |wg: u64, first: Option<u64>, scale: f64, bg: &str| {
                log.borrow_mut()
                    .push(format!("draw-snapshot:{wg}:{first:?}:{scale}:{bg}"));
                snapshot_result.clone()
            }
        },
        {
            move |msg: &str, ex: String| {
                log.borrow_mut().push(format!("log-error:{msg}:{ex}"));
            }
        },
        {
            move |el: u64, event: &str| {
                log.borrow_mut().push(format!("listener:{el}:{event}"));
            }
        },
        {
            move |value: bool| {
                log.borrow_mut().push(format!("has-screenshot:{value}"));
            }
        },
        {
            move |zoom: f64, x: f64, y: f64| {
                log.borrow_mut().push(format!("view:{zoom}:{x}:{y}"));
            }
        },
        {
            move || {
                log.borrow_mut().push("draw-screenshot".to_string());
            }
        },
        {
            move |canvas_arg: u64| {
                log.borrow_mut().push(format!("init-framing:{canvas_arg}"));
            }
        },
    )
}

#[test]
fn unit_canvas_null_guard_silent() {
    // C1: the nullish canvas -> the DISJUNCTIVE guard fires SILENTLY
    // (the B249 precedent): ZERO legs, None result.
    let log = new_leg_log();
    let result = run(
        &log,
        None,
        Some(WINDOW_GLOBAL_EL),
        Some(2.0),
        Ok(SNAPSHOT_HANDLE),
    );
    assert_legs(&log, &[]);
    assert_eq!(result, None);
}

#[test]
fn unit_window_global_null_guard_silent() {
    // C2: the nullish windowGlobal -> the SAME silent guard (the
    // disjunctive `!canvas || !windowGlobal`).
    let log = new_leg_log();
    let result = run(&log, Some(CANVAS_EL), None, Some(2.0), Ok(SNAPSHOT_HANDLE));
    assert_legs(&log, &[]);
    assert_eq!(result, None);
}

#[test]
fn unit_dpr_scales_dimensions() {
    // C3: devicePixelRatio 2 -> the dimension writes are the client
    // dimensions × 2 (width FIRST, height SECOND — C3a/C3b).
    let log = new_leg_log();
    run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        Some(2.0),
        Ok(SNAPSHOT_HANDLE),
    );
    let legs = log.borrow();
    assert_eq!(legs[0], "canvas-width:201=200");
    assert_eq!(legs[1], "canvas-height:201=100");
}

#[test]
fn unit_dpr_zero_falls_back_to_one() {
    // C3-QUIRK (recorded, not fixed): the JS `||` FALSY semantics —
    // dpr 0 is falsy -> scale 1 (dimensions UNCHANGED).
    let log = new_leg_log();
    run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        Some(0.0),
        Ok(SNAPSHOT_HANDLE),
    );
    let legs = log.borrow();
    assert_eq!(legs[0], "canvas-width:201=100");
    assert_eq!(legs[1], "canvas-height:201=50");
}

#[test]
fn unit_dpr_none_falls_back_to_one() {
    // C3-QUIRK sibling: the nullish dpr -> scale 1 (dimensions
    // UNCHANGED — the `|| 1` fallback).
    let log = new_leg_log();
    run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        None,
        Ok(SNAPSHOT_HANDLE),
    );
    let legs = log.borrow();
    assert_eq!(legs[0], "canvas-width:201=100");
    assert_eq!(legs[1], "canvas-height:201=50");
}

#[test]
fn unit_draw_snapshot_args_verbatim() {
    // C3c: the await arguments — the windowGlobal handle, the null
    // FIRST arg (the explicit None carrier), the scale, the VERBATIM
    // background literal «rgb(255,255,255)».
    let log = new_leg_log();
    run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        Some(1.0),
        Ok(SNAPSHOT_HANDLE),
    );
    assert!(log
        .borrow()
        .contains(&"draw-snapshot:202:None:1:rgb(255,255,255)".to_string()));
}

#[test]
fn unit_snapshot_error_logs_and_returns_none() {
    // C5: the await THROWS -> the TWO-arg console.error seam + RETURN
    // (NO unload/hasScreenshot/view/draw/framing legs).
    let log = new_leg_log();
    let result = run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        Some(1.0),
        Err("boom".to_string()),
    );
    assert_legs(
        &log,
        &[
            "canvas-width:201=100",
            "canvas-height:201=50",
            "draw-snapshot:202:None:1:rgb(255,255,255)",
            "log-error:ZenBoostShare: could not capture the page::boom",
        ],
    );
    assert_eq!(result, None);
}

#[test]
fn unit_success_leg_order_full_chain() {
    // C4: the success legs IN ORDER — the unload listener (the
    // registration-only port; the `snapshot?.close()` body + the
    // once-flag HOST-WIRED), hasScreenshot true, the view triple
    // {1, 0, 0} VERBATIM, drawScreenshot (the Q0427 DONE delegate),
    // initScreenshotFraming (the Q0428 same-batch delegate — the canvas
    // handle flows).
    let log = new_leg_log();
    let result = run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        Some(1.0),
        Ok(SNAPSHOT_HANDLE),
    );
    assert_legs(
        &log,
        &[
            "canvas-width:201=100",
            "canvas-height:201=50",
            "draw-snapshot:202:None:1:rgb(255,255,255)",
            "listener:203:unload",
            "has-screenshot:true",
            "view:1:0:0",
            "draw-screenshot",
            "init-framing:201",
        ],
    );
    assert_eq!(result, Some(SNAPSHOT_HANDLE));
}

#[test]
fn unit_returns_snapshot_written_state() {
    // C4/B251: the snapshot handle rides the written-state return
    // (Some = written; None = the early-return paths above).
    let log = new_leg_log();
    let result = run(
        &log,
        Some(CANVAS_EL),
        Some(WINDOW_GLOBAL_EL),
        Some(3.0),
        Ok(302),
    );
    assert_eq!(result, Some(302));
}

#[test]
fn purity_1000_full_chain() {
    // The leg chain is stable across 1000 calls (dpr 2, success path).
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        let result = run(
            &log,
            Some(CANVAS_EL),
            Some(WINDOW_GLOBAL_EL),
            Some(2.0),
            Ok(SNAPSHOT_HANDLE),
        );
        assert_eq!(result, Some(SNAPSHOT_HANDLE));
        log.into_inner()
    });
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[0], "canvas-width:201=200");
    assert_eq!(legs[7], "init-framing:201");
}
