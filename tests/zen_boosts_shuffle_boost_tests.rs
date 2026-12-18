// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `shuffle_boost` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1678` (Q0517 — size 29, SYNC,
// dom-flag, head #25): the RANDOM boost reshuffle — ALL THREE
// callees DONE (setDotPos B287 / updateCurrentBoost / updateAll-
// Visuals B285). Pins from probe b288_probe.js H1-H7 (25/25; Node
// v24 host-language reimplementation with deterministic random
// injection; NOT original-code runs). The RANDOM SLOT SELECTION is
// host-resolved (the font_slot parameter — the port doc (1)); the
// CHAIN-WITNESS test wires the REAL set_dot_pos (Q0492, B287 DONE)
// into the seam — the inner port's legs ride INSIDE the follow-up
// sequence (the clean centre-coordinates make the inner style pins
// round: 150px/100px).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{set_dot_pos, shuffle_boost, ShuffleBoostWritten};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The scenario — the host-side state.
#[derive(Debug, Clone)]
struct ShuffleScen {
    rect: (f64, f64, f64, f64),
    font_slot: &'static [&'static str],
    /// The SEVEN port rands IN ORDER: smart_invert, brightness,
    /// contrast, saturation, delta, dot_x, dot_y (the JS #1 slot
    /// random rides the host resolution — the port doc (2)).
    rands: [f64; 7],
    resolve_result: Option<String>,
    installed: Vec<String>,
}

impl ShuffleScen {
    /// H1 — the happy: rect(100,50,300,200), slot "helv|sans-serif",
    /// rands 0.9/0.25/0.75/0.1/0.5/0.25/0.75.
    fn happy() -> Self {
        ShuffleScen {
            rect: (100.0, 50.0, 300.0, 200.0),
            font_slot: &["helv", "sans-serif"],
            rands: [0.9, 0.25, 0.75, 0.1, 0.5, 0.25, 0.75],
            resolve_result: Some("Helvetica Neue".to_string()),
            installed: vec!["Helvetica Neue".to_string()],
        }
    }
}

/// The run — the logging harness (handles: gradient=101).
fn run_shuffle(log: &RefCell<Vec<String>>, sc: &ShuffleScen) -> ShuffleBoostWritten {
    shuffle_boost(
        sc.font_slot,
        sc.rands[0],
        sc.rands[1],
        sc.rands[2],
        sc.rands[3],
        sc.rands[4],
        sc.rands[5],
        sc.rands[6],
        || {
            log.borrow_mut().push("fetch-font-list".to_string());
            sc.installed.clone()
        },
        |slot, _installed| {
            log.borrow_mut()
                .push(format!("resolve-font-slot:{}", slot.join("|")));
            sc.resolve_result.clone()
        },
        || {
            log.borrow_mut().push("q-gradient".to_string());
            101
        },
        |_| {
            log.borrow_mut().push("rect".to_string());
            sc.rect
        },
        |x, y, a| {
            log.borrow_mut()
                .push(format!("set-dot-pos:{},{},{}", x, y, a));
        },
        || {
            log.borrow_mut().push("upd-current".to_string());
        },
        || {
            log.borrow_mut().push("upd-all".to_string());
        },
    )
}

// H1 — the FULL happy sequence: 7 legs (fetch BEFORE resolve — the
// arg evaluation order; the port doc (6)) + the written struct.
#[test]
fn unit_happy_full_legs() {
    let log = new_leg_log();
    let sc = ShuffleScen::happy();
    let w = run_shuffle(&log, &sc);
    assert_legs(
        &log,
        &[
            "fetch-font-list",
            "resolve-font-slot:helv|sans-serif",
            "q-gradient",
            "rect",
            "set-dot-pos:175,200,true",
            "upd-current",
            "upd-all",
        ],
    );
    assert_eq!(w.font_family, Some("Helvetica Neue".to_string()));
    assert_eq!(w.smart_invert, true, "0.9 > 0.5");
    assert_eq!(w.auto_theme, false, "the CONSTANT write");
    assert_eq!(w.brightness, 0.25);
    assert_eq!(w.contrast, 0.75);
    assert_eq!(w.saturation, 0.1);
    assert_eq!(w.secondary_dot_angle_deg_delta, 180.0, "0.5 * 360");
    assert_eq!(w.change_was_made, true, "the CONSTANT write");
}

// H2 — the coordinate rounding: round(100 + (1/3)*300) = 200 (the
// 199.999... case) + the exact integer case (175, 150).
#[test]
fn behavioral_coord_rounding() {
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.rands[5] = 1.0 / 3.0;
    sc.rands[6] = 0.75;
    run_shuffle(&log, &sc);
    assert_eq!(log.borrow()[4], "set-dot-pos:200,200,true");
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.rands[5] = 0.25;
    sc.rands[6] = 0.5;
    run_shuffle(&log, &sc);
    assert_eq!(log.borrow()[4], "set-dot-pos:175,150,true");
}

// H3 — the smartInvert STRICT > 0.5: the 0.5 literal -> FALSE;
// 0.500001 -> true; 0.499999 -> false.
#[test]
fn behavioral_smart_invert_boundary() {
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.rands[0] = 0.5;
    let w = run_shuffle(&log, &sc);
    assert_eq!(w.smart_invert, false, "the 0.5 literal");
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.rands[0] = 0.500001;
    let w = run_shuffle(&log, &sc);
    assert_eq!(w.smart_invert, true);
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.rands[0] = 0.499999;
    let w = run_shuffle(&log, &sc);
    assert_eq!(w.smart_invert, false);
}

// H4 — the random ORDER mapping: each written field takes ITS rand
// position (invert #2, brightness #3, contrast #4, saturation #5,
// delta #6, dot-X #7, dot-Y #8 — the port doc (2)).
#[test]
fn behavioral_random_order_mapping() {
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.rands = [0.9, 0.2, 0.3, 0.4, 0.25, 0.5, 0.75];
    let w = run_shuffle(&log, &sc);
    assert_eq!(w.smart_invert, true, "rand #2 = 0.9");
    assert_eq!(w.brightness, 0.2, "rand #3");
    assert_eq!(w.contrast, 0.3, "rand #4");
    assert_eq!(w.saturation, 0.4, "rand #5");
    assert_eq!(w.secondary_dot_angle_deg_delta, 90.0, "rand #6 * 360");
    assert_eq!(log.borrow()[4], "set-dot-pos:250,200,true", "rands #7/#8");
}

// H6 — the resolveFontSlot null -> fontFamily None (the written
// Option mirrors the JS null).
#[test]
fn edge_resolve_none() {
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.resolve_result = None;
    let w = run_shuffle(&log, &sc);
    assert_eq!(w.font_family, None);
}

// The font_slot passthrough: the port forwards the host-resolved
// slot to the resolve seam VERBATIM (the selection is host-side —
// the port doc (1)).
#[test]
fn edge_font_slot_passthrough() {
    let log = new_leg_log();
    let mut sc = ShuffleScen::happy();
    sc.font_slot = &["mono"];
    run_shuffle(&log, &sc);
    assert_eq!(log.borrow()[1], "resolve-font-slot:mono");
}

// H7 — the PURITY: the SAME scenario x1000 — the written state AND
// the leg sequence both identical (the rands are injected — the
// port is deterministic).
#[test]
fn purity_1000_full_sequence() {
    let sc = ShuffleScen::happy();
    let result = purity_x1000(|| {
        let log = new_leg_log();
        let w = run_shuffle(&log, &sc);
        (w, log.into_inner())
    });
    assert_eq!(result.0.secondary_dot_angle_deg_delta, 180.0);
    assert_eq!(result.1.len(), 7, "the leg count is pure too");
    assert_eq!(result.1[4], "set-dot-pos:175,200,true");
}

// CHAIN-WITNESS — the REAL set_dot_pos (Q0492, B287 DONE) inside
// the set_dot_pos seam: the centre coordinates (rand 0.5/0.5 ->
// pixel (250,150) = the centre -> distance 0) make the inner style
// pins ROUND (150px/100px for BOTH dots); the delta MIRRORED in
// the test closure (the port doc (5) limitation — the bare seam
// does not carry the delta). 4 owner legs + 14 inner + 2 follow =
// 20 legs.
#[test]
fn chain_witness_set_dot_pos() {
    let log = new_leg_log();
    let sc = ShuffleScen {
        rands: [0.9, 0.0, 0.0, 0.0, 0.25, 0.5, 0.5],
        ..ShuffleScen::happy()
    };
    let rect = sc.rect;
    shuffle_boost(
        sc.font_slot,
        sc.rands[0],
        sc.rands[1],
        sc.rands[2],
        sc.rands[3],
        sc.rands[4],
        sc.rands[5],
        sc.rands[6],
        || {
            log.borrow_mut().push("fetch-font-list".to_string());
            sc.installed.clone()
        },
        |slot, _installed| {
            log.borrow_mut()
                .push(format!("resolve-font-slot:{}", slot.join("|")));
            sc.resolve_result.clone()
        },
        || {
            log.borrow_mut().push("q-gradient".to_string());
            101
        },
        |_| {
            log.borrow_mut().push("rect".to_string());
            rect
        },
        |x, y, a| {
            // The REAL set_dot_pos port inside the seam — the delta
            // MIRRORED (rands[4] * 360 = 90).
            let _written = set_dot_pos(
                Some(x),
                Some(y),
                a,
                true,
                0.25 * 360.0,
                Some(0.0),
                Some(0.0),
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
                    rect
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
            );
        },
        || {
            log.borrow_mut().push("upd-current".to_string());
        },
        || {
            log.borrow_mut().push("upd-all".to_string());
        },
    );
    assert_legs(
        &log,
        &[
            "fetch-font-list",
            "resolve-font-slot:helv|sans-serif",
            "q-gradient",
            "rect",
            "q-gradient",
            "q-dot",
            "q-dot-sec",
            "rect",
            "attr:102:animated=true",
            "prop:102:left=150px",
            "prop:102:top=100px",
            "attr:103:animated=true",
            "prop:103:left=150px",
            "prop:103:top=100px",
            "upd-btn",
            "upd-dot",
            "upd-circle",
            "upd-current",
            "upd-current",
            "upd-all",
        ],
    );
}
