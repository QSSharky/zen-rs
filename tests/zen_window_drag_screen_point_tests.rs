// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B358 (2026-12-19): backs queue Q3202 screenPoint — original
// src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:92. Ground
// truth: probe b358_probe.js 23/23 (pins P1-P10). The predicate
// sibling (Q3210) is name-only (the B348 self-citation discipline);
// the scaffolding struct methods are cited by name only.
#![forbid(unsafe_code)]

use rewritten_rust::zen::window_drag::actors::child::{screen_point, ScreenPoint};

#[test]
fn unit_basic_scale() {
    // P1 — the basic scaling: dpr 2 over (10, 20) -> (20, 40).
    assert_eq!(
        screen_point(2.0, 10.0, 20.0),
        ScreenPoint {
            screen_x: 20,
            screen_y: 40,
        }
    );
}

#[test]
fn unit_half_up() {
    // P2 — Math.round half-UP: 2.5 -> 3 (JS Math.round(2.5) === 3;
    // the floor(x + 0.5) leg — Rust .round() would also answer 3
    // here, but the -0.5 edge below separates them).
    assert_eq!(screen_point(1.0, 2.5, 0.0).screen_x, 3);
}

#[test]
fn behavioral_negative_half_quirk() {
    // P3 — THE JS QUIRK: -0.5 -> 0 (JS Math.round(-0.5) === -0,
    // JSON-hidden to 0; the Rust .round() half-away-from-zero
    // would answer -1 — the port mirrors JS with floor(x + 0.5),
    // the i64 carrier keeps 0).
    assert_eq!(screen_point(1.0, -0.5, 0.0).screen_x, 0);
}

#[test]
fn unit_negative_floor() {
    // P4 — the negative floor: -1.5 -> -1 (JS Math.round(-1.5)
    // === -1; floor(-1.0) === -1).
    assert_eq!(screen_point(1.0, -1.5, 0.0).screen_x, -1);
}

#[test]
fn edge_dpr_zero() {
    // P5 — dpr 0: everything collapses to 0.
    assert_eq!(
        screen_point(0.0, 10.0, 20.0),
        ScreenPoint {
            screen_x: 0,
            screen_y: 0,
        }
    );
}

#[test]
fn unit_fractional_dpr() {
    // P6 — fractional dpr: 1.5 x 3 = 4.5 -> 5 (JS Math.round(4.5)
    // === 5).
    assert_eq!(screen_point(1.5, 3.0, 0.0).screen_x, 5);
}

#[test]
fn purity_deterministic() {
    // P7 — identical inputs, identical outputs (x2).
    let run = || screen_point(2.0, 10.4, 20.6);
    assert_eq!(
        run(),
        ScreenPoint {
            screen_x: 21,
            screen_y: 41,
        }
    );
    assert_eq!(run(), run());
}

#[test]
fn behavioral_axis_independence() {
    // P8 — axis independence: swapping x/y swaps the fields.
    let a = screen_point(1.0, 1.0, 2.0);
    let b = screen_point(1.0, 2.0, 1.0);
    assert_eq!((a.screen_x, a.screen_y), (b.screen_y, b.screen_x));
}

#[test]
fn edge_large_value() {
    // P9 — the large-value edge (i64 domain): 1e6 survives.
    assert_eq!(screen_point(1.0, 1e6, 0.0).screen_x, 1_000_000);
}

#[test]
fn unit_carrier_shape() {
    // P10 — carrier shape: both fields ride (the carrier is a
    // plain two-field struct — the integers are exact).
    let out = screen_point(1.0, 1.2, 2.7);
    assert_eq!(out.screen_x, 1);
    assert_eq!(out.screen_y, 3);
}
