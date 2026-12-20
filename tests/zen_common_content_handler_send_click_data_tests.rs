// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sendClickDataToParent()` —
// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:76-102` (Q0701).
// Pins from probe b408_probe.js (C1-C10 — Node v24 host-language
// reimplementation; NOT original-code runs). The dispatch seam carries the
// VERBATIM message name + the zoom-scaled payload.
use rewritten_rust::zen::common::{
    send_click_data_to_parent, ClickRect, RecordLinkClickDataPayload,
};

#[derive(Debug, Clone, PartialEq)]
struct Record {
    msg: &'static str,
    payload: RecordLinkClickDataPayload,
}

fn rect(l: f64, t: f64, w: f64, h: f64) -> ClickRect {
    ClickRect {
        left: l,
        top: t,
        width: w,
        height: h,
    }
}

/// Run the unit with a private recorder; return the dispatch log.
fn run(node: Option<ClickRect>, target: Option<ClickRect>, zoom: f64) -> Vec<Record> {
    let mut log: Vec<Record> = Vec::new();
    send_click_data_to_parent(node, target, zoom, |m, p| {
        log.push(Record { msg: m, payload: p });
    });
    log
}

// C1: node area larger -> the node rect wins.
#[test]
fn unit_node_area_larger_wins() {
    let log = run(
        Some(rect(10.0, 20.0, 10.0, 10.0)),
        Some(rect(0.0, 0.0, 5.0, 10.0)),
        1.0,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 10.0);
    assert_eq!(log[0].payload.client_y, 20.0);
    assert_eq!(log[0].payload.width, 10.0);
    assert_eq!(log[0].payload.height, 10.0);
}

// C2: target area larger -> the target rect wins.
#[test]
fn unit_target_area_larger_wins() {
    let log = run(
        Some(rect(10.0, 20.0, 5.0, 5.0)),
        Some(rect(1.0, 2.0, 10.0, 10.0)),
        1.0,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 1.0);
    assert_eq!(log[0].payload.client_y, 2.0);
    assert_eq!(log[0].payload.width, 10.0);
    assert_eq!(log[0].payload.height, 10.0);
}

// C3: equal areas -> STRICT `>` keeps the node rect.
#[test]
fn unit_equal_area_strict_keeps_node() {
    let log = run(
        Some(rect(7.0, 8.0, 4.0, 5.0)),
        Some(rect(1.0, 2.0, 10.0, 2.0)),
        1.0,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 7.0);
    assert_eq!(log[0].payload.client_y, 8.0);
    assert_eq!(log[0].payload.width, 4.0);
    assert_eq!(log[0].payload.height, 5.0);
}

// C4: null node -> fallback to the target rect.
#[test]
fn unit_null_node_falls_back_to_target() {
    let log = run(None, Some(rect(3.0, 4.0, 6.0, 7.0)), 1.0);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 3.0);
    assert_eq!(log[0].payload.width, 6.0);
    assert_eq!(log[0].payload.height, 7.0);
}

// C5: both null -> the guard fires, ZERO dispatches.
#[test]
fn unit_both_null_no_dispatch() {
    let log = run(None, None, 1.0);
    assert_eq!(log.len(), 0);
}

// C6: zoom scales all four fields.
#[test]
fn unit_zoom_scales_all_fields() {
    let log = run(
        Some(rect(2.0, 4.0, 8.0, 10.0)),
        Some(rect(0.0, 0.0, 1.0, 1.0)),
        2.5,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 5.0);
    assert_eq!(log[0].payload.client_y, 10.0);
    assert_eq!(log[0].payload.width, 20.0);
    assert_eq!(log[0].payload.height, 25.0);
}

// C7: zoom = 0 -> all zeros (a negative left gives -0, equal to 0).
#[test]
fn unit_zoom_zero_yields_zeros() {
    let log = run(
        Some(rect(-5.0, -6.0, 7.0, 8.0)),
        Some(rect(0.0, 0.0, 1.0, 1.0)),
        0.0,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 0.0);
    assert_eq!(log[0].payload.client_y, 0.0);
    assert_eq!(log[0].payload.width, 0.0);
    assert_eq!(log[0].payload.height, 0.0);
}

// C8: the message name rides VERBATIM.
#[test]
fn unit_message_verbatim() {
    let log = run(
        Some(rect(1.0, 1.0, 1.0, 1.0)),
        Some(rect(1.0, 1.0, 1.0, 1.0)),
        1.0,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].msg, "ZenContentHandler:RecordLinkClickData");
}

// C9: negative left/top scale with the sign.
#[test]
fn unit_negative_left_top_scaled() {
    let log = run(
        Some(rect(-10.0, -20.0, 2.0, 2.0)),
        Some(rect(0.0, 0.0, 1.0, 1.0)),
        3.0,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, -30.0);
    assert_eq!(log[0].payload.client_y, -60.0);
}

// Rust-side early return (D8 family): a truthy node with a nullish target
// makes the JS callee THROW at :87 (host contract: event.target is an
// Element — unreachable). The Rust port returns early instead: ZERO
// dispatches. Recorded quirk. (The probe's C10 — a node WITHOUT
// getBoundingClientRect — is JS-only; in the facts-in model `node` is an
// Option<ClickRect>, so a method-less Element cannot be expressed.)
#[test]
fn unit_null_target_with_node_early_return() {
    let log = run(Some(rect(1.0, 1.0, 2.0, 2.0)), None, 1.0);
    assert_eq!(log.len(), 0);
}
