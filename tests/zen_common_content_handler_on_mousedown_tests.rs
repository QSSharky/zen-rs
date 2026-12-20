// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_mousedown()` —
// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:141-152` (Q0704).
// Pins from probe b408_probe.js (D1-D8 — Node v24 host-language
// reimplementation; NOT original-code runs). The handler destructures the
// resolved triple for `node` ONLY, delegates to the same-module ports
// get_target_from_event (Q0702) + send_click_data_to_parent (Q0701), then
// writes the #mouseDownX/#mouseDownY state UNCONDITIONALLY.
use rewritten_rust::zen::common::{
    on_mousedown, ClickRect, ClickTarget, MouseDownFacts, MouseDownState,
    RecordLinkClickDataPayload,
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

fn facts(
    node: Option<ClickRect>,
    target: Option<ClickRect>,
    client_x: f64,
    client_y: f64,
    zoom: f64,
) -> MouseDownFacts {
    MouseDownFacts {
        resolved: ClickTarget {
            href: 111,
            node,
            principal: 222,
        },
        target,
        client_x,
        client_y,
        zoom,
    }
}

/// Run the handler with a private recorder + fresh state; return the log.
fn run(f: MouseDownFacts, state: &mut MouseDownState) -> Vec<Record> {
    let mut log: Vec<Record> = Vec::new();
    on_mousedown(f, state, |m, p| {
        log.push(Record { msg: m, payload: p });
    });
    log
}

// D1: the state carrier is written with clientX/clientY.
#[test]
fn unit_state_written_client_coords() {
    let mut state = MouseDownState::new();
    let _ = run(
        facts(
            Some(rect(1.0, 1.0, 1.0, 1.0)),
            Some(rect(0.0, 0.0, 1.0, 1.0)),
            11.0,
            22.0,
            1.0,
        ),
        &mut state,
    );
    assert_eq!(state.x, Some(11.0));
    assert_eq!(state.y, Some(22.0));
}

// D2: a present node dispatches with the node rect.
#[test]
fn unit_dispatch_node_rect() {
    let mut state = MouseDownState::new();
    let log = run(
        facts(
            Some(rect(5.0, 6.0, 7.0, 8.0)),
            Some(rect(0.0, 0.0, 1.0, 1.0)),
            0.0,
            0.0,
            1.0,
        ),
        &mut state,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 5.0);
    assert_eq!(log[0].payload.width, 7.0);
}

// D3: a null node falls back to the target in the dispatch.
#[test]
fn unit_null_node_falls_back() {
    let mut state = MouseDownState::new();
    let log = run(
        facts(None, Some(rect(9.0, 10.0, 11.0, 12.0)), 0.0, 0.0, 1.0),
        &mut state,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.client_x, 9.0);
    assert_eq!(log[0].payload.height, 12.0);
}

// D4: href/principal NEVER surface in the payload (destructure { node }
// only — the payload type carries the four rect fields alone).
#[test]
fn unit_href_principal_not_in_payload() {
    let mut state = MouseDownState::new();
    let log = run(
        facts(
            Some(rect(1.0, 1.0, 2.0, 3.0)),
            Some(rect(0.0, 0.0, 1.0, 1.0)),
            0.0,
            0.0,
            1.0,
        ),
        &mut state,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].msg, "ZenContentHandler:RecordLinkClickData");
    // The payload has exactly the four rect fields (compile-time shape).
    assert_eq!(log[0].payload.client_x, 1.0);
    assert_eq!(log[0].payload.client_y, 1.0);
    assert_eq!(log[0].payload.width, 2.0);
    assert_eq!(log[0].payload.height, 3.0);
}

// D5: exactly one dispatch per call.
#[test]
fn unit_exactly_one_dispatch() {
    let mut state = MouseDownState::new();
    let log = run(
        facts(
            Some(rect(1.0, 1.0, 2.0, 2.0)),
            Some(rect(0.0, 0.0, 1.0, 1.0)),
            0.0,
            0.0,
            1.0,
        ),
        &mut state,
    );
    assert_eq!(log.len(), 1);
}

// D6: the state is overwritten by a repeated call.
#[test]
fn unit_state_overwritten() {
    let mut state = MouseDownState::new();
    state.x = Some(1.0);
    state.y = Some(2.0);
    let _ = run(
        facts(
            Some(rect(1.0, 1.0, 1.0, 1.0)),
            Some(rect(0.0, 0.0, 1.0, 1.0)),
            33.0,
            44.0,
            1.0,
        ),
        &mut state,
    );
    assert_eq!(state.x, Some(33.0));
    assert_eq!(state.y, Some(44.0));
}

// D7: the zoom rides through to the dispatch (scaling).
#[test]
fn unit_zoom_passthrough() {
    let mut state = MouseDownState::new();
    let log = run(
        facts(
            Some(rect(2.0, 2.0, 4.0, 4.0)),
            Some(rect(0.0, 0.0, 1.0, 1.0)),
            0.0,
            0.0,
            2.0,
        ),
        &mut state,
    );
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.width, 8.0);
    assert_eq!(log[0].payload.height, 8.0);
}

// D8 (Rust shape): a nullish target with a truthy node makes the JS callee
// THROW at :87 (host contract: event.target is an Element — unreachable).
// The Rust port returns early: ZERO dispatches, but the state writes are
// UNCONDITIONAL (quirk 3) — they still fire. Recorded.
#[test]
fn unit_null_target_early_return_state_still_written() {
    let mut state = MouseDownState::new();
    let log = run(
        facts(Some(rect(1.0, 1.0, 2.0, 2.0)), None, 55.0, 66.0, 1.0),
        &mut state,
    );
    assert_eq!(log.len(), 0);
    assert_eq!(state.x, Some(55.0));
    assert_eq!(state.y, Some(66.0));
}
