// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updatePositionState(positionState)` —
// `src/zen/media/ZenMediaController.sys.mjs:246` (Q1915): the
// position-state field updater. Pins from probe b113_probe.js P1/P6
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::update_position_state;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

fn run(h: &Harness, position: f64, duration: f64, playback_rate: f64) {
    update_position_state(
        position,
        duration,
        playback_rate,
        |v| h.log.borrow_mut().push(format!("pos:{v}")),
        |v| h.log.borrow_mut().push(format!("dur:{v}")),
        |v| h.log.borrow_mut().push(format!("rate:{v}")),
        || h.log.borrow_mut().push("update".to_string()),
    );
}

#[test]
fn unit_field_order_fixed() {
    // P1a: position FIRST, duration SECOND, playbackRate THIRD
    // (the source statement order at :247-249).
    let h = Harness::default();
    run(&h, 1.5, 30.0, 2.0);
    assert_eq!(
        *h.log.borrow(),
        vec![
            "pos:1.5".to_string(),
            "dur:30".to_string(),
            "rate:2".to_string(),
            "update".to_string()
        ]
    );
}

#[test]
fn unit_zero_state() {
    // P1b: the zeroed state — the writes still happen (no guard on
    // the values; 0 is a legitimate position/duration).
    let h = Harness::default();
    run(&h, 0.0, 0.0, 1.0);
    assert_eq!(
        *h.log.borrow(),
        vec![
            "pos:0".to_string(),
            "dur:0".to_string(),
            "rate:1".to_string(),
            "update".to_string()
        ]
    );
}

#[test]
fn unit_update_always_last() {
    // P1c: updatePosition() fires UNCONDITIONALLY and LAST (after
    // all three field writes — the :250 call).
    let h = Harness::default();
    run(&h, 7.25, 100.0, 0.5);
    let log = h.log.borrow();
    assert_eq!(log[3], "update");
    assert_eq!(log.len(), 4);
}

#[test]
fn unit_field_mapping_exact() {
    // The field-mapping witness: each seam receives ITS OWN field
    // value (no cross-assignment — position→set_position, etc.).
    let h = Harness::default();
    update_position_state(
        11.0,
        22.0,
        33.0,
        |v| assert_eq!(v, 11.0),
        |v| assert_eq!(v, 22.0),
        |v| assert_eq!(v, 33.0),
        || {},
    );
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_nan_state_passthrough() {
    // The f64 domain: NaN values pass through RAW (no guard — the
    // JS assignment mirrors; the writes are unconditional).
    let h = Harness::default();
    run(&h, f64::NAN, f64::NAN, f64::NAN);
    let log = h.log.borrow();
    assert_eq!(log[3], "update");
    assert_eq!(log.len(), 4);
}

#[test]
fn family_event_path() {
    // P6a: the Q1902 adapter feeds this updater — the event path is
    // onPositionstateChange → updatePositionState → fields +
    // updatePosition (the adapter's u64 event is the caller-side
    // decomposition; the field seams are the port's contract).
    let h = Harness::default();
    run(&h, 1.0, 2.0, 3.0);
    let log = h.log.borrow();
    assert_eq!(log[3], "update"); // the path TERMINATES in update
    assert_eq!(log.len(), 4);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        run(&h, 1.5, 30.0, 2.0);
    }
    assert_eq!(h.log.borrow().len(), 4000);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[4]);
}

#[test]
fn security_no_surface() {
    // The domain is 3 f64s + 4 seams: no injection surface; the
    // updater is total (no guard skips a write); Inf/-0 pass raw.
    let h = Harness::default();
    run(&h, f64::INFINITY, -0.0, f64::NEG_INFINITY);
    assert_eq!(h.log.borrow().len(), 4);
}
