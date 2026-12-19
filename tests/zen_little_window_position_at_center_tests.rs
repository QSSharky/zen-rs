// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B360 (2026-12-19): backs queue Q1776 positionAtCenter — original
// src/zen/little-window/ZenLittleWindow.sys.mjs:168. Ground
// truth: probe b360_probe.js 27/27 (pins C1-C10). The trigger
// sibling (Q2246) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::little_window::chrome::{position_at_center, CenterPoint, ScreenAvail};

fn scr(left: f64, width: f64, top: f64, height: f64) -> ScreenAvail {
    ScreenAvail {
        avail_left: left,
        avail_width: width,
        avail_top: top,
        avail_height: height,
    }
}

const SCR: ScreenAvail = ScreenAvail {
    avail_left: 0.0,
    avail_width: 1000.0,
    avail_top: 0.0,
    avail_height: 800.0,
};

#[test]
fn unit_basic_placement() {
    // C1 — the basic placement: 200x100 over 1000x800 -> (400, 350).
    assert_eq!(
        position_at_center(200.0, 100.0, Some(SCR)),
        Some(CenterPoint {
            left: 400,
            top: 350
        })
    );
}

#[test]
fn unit_half_up() {
    // C2 — Math.round half-UP: (1001-200)/2 = 400.5 -> 401.
    let s = scr(0.0, 1001.0, 0.0, 0.0);
    assert_eq!(
        position_at_center(200.0, 0.0, Some(s)),
        Some(CenterPoint { left: 401, top: 0 })
    );
}

#[test]
fn behavioral_negative_half_quirk() {
    // C3 — THE JS QUIRK: -0.5 -> 0 (JS Math.round(-0.5) === -0,
    // JSON-hidden to 0; the Rust .round() half-away-from-zero
    // would answer -1 — the port mirrors JS with floor(x + 0.5),
    // the i64 carrier keeps 0).
    let s = scr(0.0, 99.0, 0.0, 800.0);
    assert_eq!(
        position_at_center(100.0, 0.0, Some(s)),
        Some(CenterPoint { left: 0, top: 400 })
    );
}

#[test]
fn unit_negative_floor() {
    // C4 — the negative floor: (97-100)/2 = -1.5 -> -1.
    let s = scr(0.0, 97.0, 0.0, 800.0);
    assert_eq!(
        position_at_center(100.0, 0.0, Some(s)),
        Some(CenterPoint { left: -1, top: 400 })
    );
}

#[test]
fn unit_null_screen() {
    // C5 — the absent screen: None rides through (the JS !screen
    // leg — an object is always truthy).
    assert_eq!(position_at_center(100.0, 100.0, None), None);
}

#[test]
fn edge_zero_dims() {
    // C6 — zero dimensions: the center of the full screen.
    assert_eq!(
        position_at_center(0.0, 0.0, Some(SCR)),
        Some(CenterPoint {
            left: 500,
            top: 400
        })
    );
}

#[test]
fn purity_deterministic() {
    // C7 — purity: identical inputs, identical outputs (x2).
    let run = || position_at_center(200.0, 100.0, Some(SCR));
    let expected = Some(CenterPoint {
        left: 400,
        top: 350,
    });
    assert_eq!(run(), expected);
    assert_eq!(run(), run());
}

#[test]
fn unit_carrier_shape() {
    // C8 — carrier shape: both fields ride (the rounded integers
    // are exact: 449.75 -> 450; 374.875 -> 375).
    let out = position_at_center(100.5, 50.25, Some(SCR)).expect("center");
    assert_eq!(out.left, 450);
    assert_eq!(out.top, 375);
}

#[test]
fn behavioral_negative_origin() {
    // C9 — the negative origin: availLeft -500 -> left -50.
    let s = scr(-500.0, 1000.0, 0.0, 800.0);
    assert_eq!(
        position_at_center(100.0, 0.0, Some(s)),
        Some(CenterPoint {
            left: -50,
            top: 400
        })
    );
}

#[test]
fn unit_fractional_width() {
    // C10 — fractional width: (1000-100.5)/2 = 449.75 -> 450.
    assert_eq!(
        position_at_center(100.5, 0.0, Some(SCR)),
        Some(CenterPoint {
            left: 450,
            top: 400
        })
    );
}
