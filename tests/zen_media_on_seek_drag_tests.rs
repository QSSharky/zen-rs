// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSeekDrag(event)` —
// `src/zen/media/ZenMediaController.sys.mjs:365` (Q1925): the
// UNCONDITIONAL pause + the newTime formula + the textContent write
// (the write fires even for a nullish controller). Pins from probe
// b108_probe.js P4a-P4c (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs). The format seam
// wires the REAL B107-fixed `ZenMediaCard::format_seconds_to_time`
// (the family integration — the same-class call mirrors directly).
use rewritten_rust::zen::media::{on_seek_drag, ZenMediaCard};
use std::cell::RefCell;

/// The controller + element handles (the `Option<u64>`/u64
/// media-module convention).
const CTRL: u64 = 1;
const TIME_EL: u64 = 2;

#[derive(Default)]
struct Harness {
    has_controller: bool,
    log: RefCell<Vec<String>>,
}

impl Harness {
    fn run(&self, event_value: f64, duration: f64) {
        let card = ZenMediaCard::new();
        on_seek_drag(
            if self.has_controller {
                Some(CTRL)
            } else {
                None
            },
            |c, src| self.log.borrow_mut().push(format!("pause:{src}:{c}")),
            event_value,
            duration,
            TIME_EL,
            |s| card.format_seconds_to_time(s),
            |el, text| self.log.borrow_mut().push(format!("text:{el}:{text}")),
        );
    }
}

#[test]
fn unit_pause_unconditional() {
    // P4a: the pause fires UNCONDITIONALLY (NO supportedKeys guard —
    // unlike onSeekComplete).
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(50.0, 200.0);
    assert_eq!(
        *h.log.borrow(),
        vec!["pause:user:1".to_string(), "text:2:1:40".to_string()]
    );
}

#[test]
fn unit_time_formula_integration() {
    // P4a: value 50, duration 200 → newTime = (50/100)*200 = 100 →
    // the REAL formatter → "1:40" (the B107-fixed output — the old
    // simplification said "01:40").
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(50.0, 200.0);
    assert_eq!(
        *h.log.borrow(),
        vec!["pause:user:1".to_string(), "text:2:1:40".to_string()]
    );
}

#[test]
fn edge_nullish_write_still_fires() {
    // P4b: the nullish controller — the pause is a NO-OP, yet the
    // textContent write STILL fires.
    let h = Harness::default();
    h.run(50.0, 200.0);
    assert_eq!(*h.log.borrow(), vec!["text:2:1:40".to_string()]);
}

#[test]
fn edge_zero_value_formats_guard() {
    // P4c: value 0 → newTime 0 → the formatter's falsy guard →
    // "0:00".
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(0.0, 200.0);
    assert_eq!(
        *h.log.borrow(),
        vec!["pause:user:1".to_string(), "text:2:0:00".to_string()]
    );
}

#[test]
fn unit_formula_arithmetic() {
    // The (value/100)*duration chain: 25/100*400 = 100 → "1:40"
    // (the exact-double witness — the probe-verified formula shape).
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(25.0, 400.0);
    assert!(h.log.borrow().contains(&"text:2:1:40".to_string()));
    // 75/100*200 = 150 → "2:30".
    let h2 = Harness {
        has_controller: true,
        ..Default::default()
    };
    h2.run(75.0, 200.0);
    assert!(h2.log.borrow().contains(&"text:2:2:30".to_string()));
}

#[test]
fn edge_nan_value_degenerate() {
    // The documented degenerate: a NaN event value → newTime NaN →
    // the formatter's NaN guard → "0:00" (no panic; IEEE mirror).
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(f64::NAN, 200.0);
    assert_eq!(
        *h.log.borrow(),
        vec!["pause:user:1".to_string(), "text:2:0:00".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls give identical logs.
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(50.0, 200.0);
    h.run(50.0, 200.0);
    let log = h.log.borrow();
    assert_eq!(log.len(), 4);
    assert_eq!(log[0], log[2]);
    assert_eq!(log[1], log[3]);
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64> + f64 + seams: no injection surface
    // at the type level for the control flow; hostile values are
    // inert floats (the formatter output is data); determinism
    // holds.
    let h = Harness {
        has_controller: true,
        ..Default::default()
    };
    h.run(f64::MAX, f64::MIN);
    h.run(f64::MAX, f64::MIN);
    // No panic on the extreme floats (the formatter handles the
    // degenerate domain — documented, not chased).
    assert!(h.log.borrow().len() >= 4);
}
