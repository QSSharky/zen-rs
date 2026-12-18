// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `handleZapEvent(event)` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:79` (Q0663 — size
// 8): the ALL_EVENTS_SET.has(event.type) gate (the UNION of the
// TWO port-side VERBATIM literal arrays — 6 overlay + 22
// preventable, 24 unique after the Set dedup) → the overlay
// handleEvent(event, PREVENTABLE_SET.has(event.type)). Pins from
// probe b300_probe.js U2a-U2h (21/21; Node v24 host-language
// reimplementation with deterministic mocks). The event TYPE rides
// the argument (the host-side read); the event object forwards by
// identity behind the ZapEvent opaque marker (the ZapBarEntry B033
// precedent — the identity bridging is host-side).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::{handle_zap_event, ZapEvent};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the overlay seam logs (event_type, preventable).
fn run_mocked(log: &RefCell<Vec<String>>, event_type: &str) {
    handle_zap_event(&ZapEvent, event_type, |_, preventable| {
        log.borrow_mut()
            .push(format!("handle:{event_type}:{preventable}"));
    });
}

// T1 (U2a) — the overlay-only member (scroll) → ONE call with false.
#[test]
fn unit_overlay_only_event() {
    let log = new_leg_log();
    run_mocked(&log, "scroll");
    assert_legs(&log, &["handle:scroll:false"]);
}

// T2 (U2b) — the member in BOTH arrays (click) → exactly ONE call
// with true (the union dedup — NOT two calls).
#[test]
fn behavioral_shared_member_single_call() {
    let log = new_leg_log();
    run_mocked(&log, "click");
    assert_legs(&log, &["handle:click:true"]);
}

// T3 (U2c) — the preventable-only member (touchstart) → true.
#[test]
fn behavioral_preventable_only() {
    let log = new_leg_log();
    run_mocked(&log, "touchstart");
    assert_legs(&log, &["handle:touchstart:true"]);
}

// T4 (U2d) — the mouse family (mousemove) → true.
#[test]
fn behavioral_mouse_family() {
    let log = new_leg_log();
    run_mocked(&log, "mousemove");
    assert_legs(&log, &["handle:mousemove:true"]);
}

// T5 (U2e) — a NON-member (keydown) → ZERO calls.
#[test]
fn behavioral_non_member_zero_calls() {
    let log = new_leg_log();
    run_mocked(&log, "keydown");
    assert_legs(&log, &[]);
}

// T6 (U2f) — the empty type → ZERO calls.
#[test]
fn edge_empty_type() {
    let log = new_leg_log();
    run_mocked(&log, "");
    assert_legs(&log, &[]);
}

// T7 (U2g) — the FULL literal sweep: all 22 preventable members →
// one true call each; the overlay-only resize → false; the
// pointer-family members ride.
#[test]
fn unit_literal_sweep() {
    const PREVENTABLE: [&str; 22] = [
        "click",
        "pointerdown",
        "pointermove",
        "pointerup",
        "mousemove",
        "mousedown",
        "mouseup",
        "mouseenter",
        "mouseover",
        "mouseout",
        "mouseleave",
        "touchstart",
        "touchmove",
        "touchend",
        "dblclick",
        "auxclick",
        "keypress",
        "contextmenu",
        "pointerenter",
        "pointerover",
        "pointerout",
        "pointerleave",
    ];
    for t in PREVENTABLE {
        let log = new_leg_log();
        run_mocked(&log, t);
        let expected = format!("handle:{t}:true");
        assert_legs(&log, &[expected.as_str()]);
    }
    let log_resize = new_leg_log();
    run_mocked(&log_resize, "resize");
    assert_legs(&log_resize, &["handle:resize:false"]);
}

// T8 — the PURITY: the click matrix ×1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, "click");
        log.into_inner()
    });
    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0], "handle:click:true");
}
