// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `set_dot_pos` —
// `src/zen/boosts/ZenBoostsEditor.mjs:906` (Q0492 — size 104, SYNC,
// dom-flag): the picker-dot positioner — the seam-scan catch (the
// set_dot_pos seam of the DONE ports on_mouse_move (Q0484) /
// on_theme_picker_click (Q0491) + the NS shuffleBoost :1697 — was
// declared but NEVER registered in §9 — the B286 registry-gap
// lesson). Pins from probe b287_probe.js H1-H10 (38/38; Node v24
// host-language reimplementation; NOT original-code runs). The
// trig-derived pins were cross-checked Rust-vs-Node BIT-IDENTICAL
// on this platform (glibc libm == V8 for the pinned inputs —
// /tmp/opencode/b287_trigcheck mirror). The CHAIN-WITNESS tests
// wire the REAL on_mouse_move (Q0484 DONE) and on_theme_picker_click
// (Q0491 DONE) around the REAL port — the owner legs ride OUTSIDE
// the port legs (the B286 pattern).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{
    on_mouse_move, on_theme_picker_click, set_dot_pos, SetDotPosWritten,
};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The scenario — the host-side state.
#[derive(Debug, Clone)]
struct DotScen {
    rect: (f64, f64, f64, f64),
    pixel_x: Option<f64>,
    pixel_y: Option<f64>,
    animate: bool,
    enable_color_boost: bool,
    delta: f64,
    last_dot: (Option<f64>, Option<f64>),
}

impl DotScen {
    /// H1 — the happy: rect(100,50,300,200), pixel(300,150),
    /// animate=true, boost on, delta 55, lastDot {0,0}.
    fn happy() -> Self {
        DotScen {
            rect: (100.0, 50.0, 300.0, 200.0),
            pixel_x: Some(300.0),
            pixel_y: Some(150.0),
            animate: true,
            enable_color_boost: true,
            delta: 55.0,
            last_dot: (Some(0.0), Some(0.0)),
        }
    }
}

/// The run — the logging harness (handles: gradient=101, dot=102,
/// dotSec=103).
fn run_dot(log: &RefCell<Vec<String>>, sc: &DotScen) -> SetDotPosWritten {
    set_dot_pos(
        sc.pixel_x,
        sc.pixel_y,
        sc.animate,
        sc.enable_color_boost,
        sc.delta,
        sc.last_dot.0,
        sc.last_dot.1,
        || {
            log.borrow_mut().push("q-gradient".to_string());
            101
        },
        || {
            log.borrow_mut().push("q-dot".to_string());
            102
        },
        || {
            log.borrow_mut().push("q-dot-sec".to_string());
            103
        },
        |_| {
            log.borrow_mut().push("rect".to_string());
            sc.rect
        },
        |el, name, value| {
            log.borrow_mut()
                .push(format!("attr:{}:{}={}", el, name, value));
        },
        |el, name, value| {
            log.borrow_mut()
                .push(format!("prop:{}:{}={}", el, name, value));
        },
        |v| {
            log.borrow_mut().push(format!("toggle:{}", v));
        },
        || {
            log.borrow_mut().push("upd-btn".to_string());
        },
        || {
            log.borrow_mut().push("upd-dot".to_string());
        },
        || {
            log.borrow_mut().push("upd-circle".to_string());
        },
        || {
            log.borrow_mut().push("upd-current".to_string());
        },
    )
}

// H1 — the FULL happy sequence: 3 queries + rect + 2 attribute +
// 4 style + 4 follow-ups = 14 legs; the written state (deg 100 —
// the +100 QUIRK; dist 0.4 — the 0-1 map; the sec position from
// angleSec = 55 degrees; autoTheme Some(false) — the ELSE-branch
// write; lastDot None — animate=true skips the branch).
#[test]
fn unit_happy_full_legs() {
    let log = new_leg_log();
    let sc = DotScen::happy();
    let w = run_dot(&log, &sc);
    assert_legs(
        &log,
        &[
            "q-gradient",
            "q-dot",
            "q-dot-sec",
            "rect",
            "attr:102:animated=true",
            "prop:102:left=200px",
            "prop:102:top=100px",
            "attr:103:animated=true",
            "prop:103:left=178.67882181755232px",
            "prop:103:top=140.9576022144496px",
            "upd-btn",
            "upd-dot",
            "upd-circle",
            "upd-current",
        ],
    );
    assert_eq!(w.dot_angle_deg, 100.0, "the +100 WEIRD constant");
    assert_eq!(w.dot_distance, 0.4, "50 / 125 — the 0-1 map");
    assert_eq!(w.dot_pos, (200.0 / 300.0, 0.5));
    assert_eq!(
        w.secondary_dot_pos,
        (0.5955960727251743, 0.704788011072248),
        "the angleSec = 55-degree position (Rust==Node bit-identical)"
    );
    assert_eq!(w.auto_theme, Some(false), "the ELSE-branch write");
    assert_eq!(w.last_dot_set_pos, None, "animate=true — no write");
}

// H2 — the lastDotSetPos THRESHOLD: STRICT > 15. H2a: nDistance 50
// > 15 -> the RAW write {300, 150}; the animated=false attributes.
// H2b: nDistance 10 <= 15 -> NO write (the state untouched).
#[test]
fn unit_lastdot_threshold() {
    // H2a — the write.
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.animate = false;
    let w = run_dot(&log, &sc);
    assert_eq!(w.last_dot_set_pos, Some((Some(300.0), Some(150.0))));
    assert_eq!(log.borrow()[4], "attr:102:animated=false");
    assert_eq!(log.borrow()[7], "attr:103:animated=false");
    // H2b — the NO-write (lastDot {250,150}, pixel(260,150)).
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.animate = false;
    sc.pixel_x = Some(260.0);
    sc.last_dot = (Some(250.0), Some(150.0));
    let w = run_dot(&log, &sc);
    assert_eq!(w.last_dot_set_pos, None, "nDistance 10 <= 15");
    assert_eq!(w.dot_distance, 0.08, "10 / 125");
}

// H3 — the NULL branch (pixelX == null): BOTH dots to the CENTER,
// the ZERO data writes, autoTheme NOT touched (None), the 14 legs
// still run.
#[test]
fn branch_null_center() {
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.pixel_x = None;
    let w = run_dot(&log, &sc);
    assert_eq!(w.dot_angle_deg, 0.0);
    assert_eq!(w.dot_distance, 0.0);
    assert_eq!(w.dot_pos, (0.5, 0.5), "the center (250,150) normalized");
    assert_eq!(w.secondary_dot_pos, (0.5, 0.5));
    assert_eq!(w.auto_theme, None, "the NULL branch — NOT touched");
    assert_eq!(log.borrow().len(), 14);
    assert_eq!(log.borrow()[5], "prop:102:left=150px");
    assert_eq!(log.borrow()[8], "prop:103:left=150px");
}

// H4 — the NULL→0 COERCION quirk: !animate + pixelX=null -> the
// distance arithmetic coerces null to 0 (nDistance = 20 > 15) ->
// the RAW write carries the null (the inner None).
#[test]
fn edge_null_no_animate_coercion() {
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.animate = false;
    sc.pixel_x = None;
    sc.pixel_y = Some(20.0);
    let w = run_dot(&log, &sc);
    assert_eq!(
        w.last_dot_set_pos,
        Some((None, Some(20.0))),
        "the null pixel rides RAW into the state"
    );
    assert_eq!(w.dot_angle_deg, 0.0, "the NULL branch after");
    assert_eq!(w.auto_theme, None);
}

// H5 — the NEGATIVE angle: atan2(-50,-50) -> the ROUND-TRIP second
// atan2 -> (deg*180/PI + 100) % 360 = -35 -> the NEGATIVE WRAP
// +360 = 325. The dotDistance = sqrt(5000)/125 (the CLAMP does
// NOT fire — 70.71 < 125).
#[test]
fn behavioral_negative_wrap_plus100() {
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.pixel_x = Some(200.0);
    sc.pixel_y = Some(100.0);
    let w = run_dot(&log, &sc);
    assert_eq!(w.dot_angle_deg, 325.0, "the signed % + the wrap");
    assert_eq!(w.dot_distance, 0.565685424949238, "sqrt(5000) / 125");
}

// H6 — the Math.min CLAMP: distance 750 > radius 125 -> clamped;
// dotDistance = 125/125 = 1; the primary rides center + 125 = 375
// -> relative 275.
#[test]
fn behavioral_clamp_distance() {
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.pixel_x = Some(1000.0);
    let w = run_dot(&log, &sc);
    assert_eq!(w.dot_distance, 1.0, "the clamp");
    assert_eq!(w.dot_angle_deg, 100.0);
    assert_eq!(w.dot_pos, (275.0 / 300.0, 0.5));
    assert_eq!(log.borrow()[5], "prop:102:left=275px");
}

// H7 — the enableColorBoost=false GUARD: the onToggleDisable(false)
// leg (the Q0499 DONE host-wired) rides AFTER the rect leg, BEFORE
// the attribute writes; 15 legs total; autoTheme Some(false).
#[test]
fn behavioral_toggle_disabled() {
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.enable_color_boost = false;
    let w = run_dot(&log, &sc);
    assert_eq!(log.borrow().len(), 15);
    assert_eq!(log.borrow()[4], "toggle:false", "the guard leg");
    assert_eq!(w.auto_theme, Some(false));
}

// H8 — the delta=0 QUIRK: angleSec = angle % 2PI = angle -> the
// SECONDARY dot OVERLAPS the primary (the equal style values +
// the equal normalized positions).
#[test]
fn behavioral_zero_delta_secondary_overlaps() {
    let log = new_leg_log();
    let mut sc = DotScen::happy();
    sc.delta = 0.0;
    let w = run_dot(&log, &sc);
    assert_eq!(
        log.borrow()[8],
        "prop:103:left=200px",
        "the sec left equals the primary"
    );
    assert_eq!(log.borrow()[9], "prop:103:top=100px");
    assert_eq!(w.secondary_dot_pos, w.dot_pos);
}

// H9 — the PURITY: the SAME scenario x1000 — the written state AND
// the leg sequence both identical (the H9 pins: pixel(222,133),
// lastDot {10,10}, animate=false -> the lastDot WRITE + the
// deg 311.26... + the style strings).
#[test]
fn purity_1000_full_sequence() {
    let sc = DotScen {
        pixel_x: Some(222.0),
        pixel_y: Some(133.0),
        animate: false,
        last_dot: (Some(10.0), Some(10.0)),
        ..DotScen::happy()
    };
    let result = purity_x1000(|| {
        let log = new_leg_log();
        let w = run_dot(&log, &sc);
        (w, log.into_inner())
    });
    assert_eq!(result.0.dot_angle_deg, 311.26373169437744);
    assert_eq!(result.0.dot_distance, 0.26205342966654716);
    assert_eq!(result.0.dot_pos, (0.4066666666666667, 0.415));
    assert_eq!(
        result.0.secondary_dot_pos,
        (0.49288481511694526, 0.33656471670970217)
    );
    assert_eq!(result.0.last_dot_set_pos, Some((Some(222.0), Some(133.0))));
    assert_eq!(result.1.len(), 14, "the leg count is pure too");
    assert_eq!(result.1[5], "prop:102:left=122px");
    assert_eq!(result.1[8], "prop:103:left=147.86544453508358px");
}

// CHAIN-WITNESS 1 — the REAL on_mouse_move (Q0484 DONE) around the
// REAL port: the owner legs (was-dragging / prevent / change-made /
// upd-btn) ride OUTSIDE; the seam closure invokes the port with the
// owner's animate=false literal (:1611) -> 4 + 14 = 18 legs.
#[test]
fn chain_witness_on_mouse_move() {
    let log = new_leg_log();
    let sc = DotScen::happy();
    // mouseDown(290,145) -> client(300,150): n = sqrt(125) > 4.
    on_mouse_move(
        300.0,
        150.0,
        290.0,
        145.0,
        true,
        "other",
        "other",
        |v| log.borrow_mut().push(format!("was-dragging:{}", v)),
        || log.borrow_mut().push("prevent".to_string()),
        |v| log.borrow_mut().push(format!("change-made:{}", v)),
        || log.borrow_mut().push("upd-btn-owner".to_string()),
        |_x, _y| log.borrow_mut().push("set-sec-pos".to_string()),
        |x, y, a| {
            // The REAL port inside the seam (the animate rides the
            // owner's false literal — :1611).
            let mut sc2 = sc.clone();
            sc2.pixel_x = Some(x);
            sc2.pixel_y = Some(y);
            sc2.animate = a;
            let _written = run_dot(&log, &sc2);
        },
    );
    assert_legs(
        &log,
        &[
            "was-dragging:true",
            "prevent",
            "change-made:true",
            "upd-btn-owner",
            "q-gradient",
            "q-dot",
            "q-dot-sec",
            "rect",
            "attr:102:animated=false",
            "prop:102:left=200px",
            "prop:102:top=100px",
            "attr:103:animated=false",
            "prop:103:left=178.67882181755232px",
            "prop:103:top=140.9576022144496px",
            "upd-btn",
            "upd-dot",
            "upd-circle",
            "upd-current",
        ],
    );
}

// CHAIN-WITNESS 2 — the REAL on_theme_picker_click (Q0491 DONE)
// around the REAL port: prevent -> the port (animate =
// !wasDragging = true) -> upd-btn = 1 + 14 + 1 = 16 legs; the
// return (true, true, None) — the non-magic target.
#[test]
fn chain_witness_on_theme_picker_click() {
    let log = new_leg_log();
    let sc = DotScen::happy();
    let ret = on_theme_picker_click(
        "other-theme",
        "other",
        false,
        300.0,
        150.0,
        false,
        || log.borrow_mut().push("prevent".to_string()),
        || log.borrow_mut().push("upd-current-owner".to_string()),
        |x, y, a| {
            // The REAL port inside the seam (animate = !wasDragging).
            let mut sc2 = sc.clone();
            sc2.pixel_x = Some(x);
            sc2.pixel_y = Some(y);
            sc2.animate = a;
            let _written = run_dot(&log, &sc2);
        },
        || log.borrow_mut().push("upd-btn-owner".to_string()),
    );
    assert_eq!(ret, (true, true, None));
    assert_legs(
        &log,
        &[
            "prevent",
            "q-gradient",
            "q-dot",
            "q-dot-sec",
            "rect",
            "attr:102:animated=true",
            "prop:102:left=200px",
            "prop:102:top=100px",
            "attr:103:animated=true",
            "prop:103:left=178.67882181755232px",
            "prop:103:top=140.9576022144496px",
            "upd-btn",
            "upd-dot",
            "upd-circle",
            "upd-current",
            "upd-btn-owner",
        ],
    );
}
