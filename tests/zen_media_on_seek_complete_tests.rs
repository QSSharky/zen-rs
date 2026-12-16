// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSeekComplete(event)` —
// `src/zen/media/ZenMediaController.sys.mjs:371` (Q1926): the
// position computed BEFORE the guard + the seekto-gated
// seekTo+play PAIR. Pins from probe b108_probe.js P5a-P5d (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::media::on_seek_complete;
use std::cell::RefCell;

/// The controller handle (the `Option<u64>` media-module convention).
const CTRL: u64 = 1;

#[derive(Default)]
struct Harness {
    has_controller: bool,
    keys: Vec<String>,
    log: RefCell<Vec<String>>,
    keys_reads: RefCell<usize>,
}

impl Harness {
    fn run(&self, event_value: f64, duration: f64) {
        on_seek_complete(
            if self.has_controller {
                Some(CTRL)
            } else {
                None
            },
            event_value,
            duration,
            |c| {
                *self.keys_reads.borrow_mut() += 1;
                assert_eq!(c, CTRL);
                self.keys.clone()
            },
            |c, t| self.log.borrow_mut().push(format!("seekTo:{t}:{c}")),
            |c| self.log.borrow_mut().push(format!("play:{c}")),
        );
    }
}

#[test]
fn unit_seekto_pair_fires() {
    // P5a: the keys contain "seekto" → seekTo(newPosition) + play()
    // — the PAIR fires together, in order (seekTo first).
    let h = Harness {
        has_controller: true,
        keys: vec!["seekto".to_string()],
        ..Default::default()
    };
    h.run(75.0, 200.0);
    assert_eq!(
        *h.log.borrow(),
        vec!["seekTo:150:1".to_string(), "play:1".to_string()]
    );
}

#[test]
fn edge_key_absent_noop() {
    // P5b: the key absent → NOTHING (no seekTo, no play).
    let h = Harness {
        has_controller: true,
        keys: vec!["playpause".to_string()],
        ..Default::default()
    };
    h.run(75.0, 200.0);
    assert!(h.log.borrow().is_empty());
}

#[test]
fn edge_nullish_noop() {
    // P5c: the NULLISH controller → NOTHING (the `?.` short-circuit —
    // ZERO keys reads).
    let h = Harness::default();
    h.run(75.0, 200.0);
    assert!(h.log.borrow().is_empty());
    assert_eq!(*h.keys_reads.borrow(), 0);
}

#[test]
fn unit_position_formula() {
    // P5d: the position chain (75/100)*200 = 150 — the EXACT double
    // witness (the log records the argument).
    let h = Harness {
        has_controller: true,
        keys: vec!["seekto".to_string()],
        ..Default::default()
    };
    h.run(75.0, 200.0);
    assert!(h.log.borrow()[0].starts_with("seekTo:150"));
    // 7/100*300 — the INEXACT chain: 21.000000000000004 (the JS-IEEE
    // shortest-round-trip — node-probe-verified: (7/100)*300 prints
    // as "21.000000000000004"; the same double formatting in Rust).
    // (The first draft claimed 33/100*300 = 99.00000000000001 — the
    // probe disproved it: 33/100*300 = exactly 99.)
    let h2 = Harness {
        has_controller: true,
        keys: vec!["seekto".to_string()],
        ..Default::default()
    };
    h2.run(7.0, 300.0);
    assert!(h2.log.borrow()[0].starts_with("seekTo:21.000000000000004"));
}

#[test]
fn edge_nan_duration_flows_to_seekto() {
    // The PRE-GUARD computation witness: a NaN duration → the
    // position NaN → seek_to RECEIVES the NaN (the computation
    // happened before the guard) + play still fires.
    let h = Harness {
        has_controller: true,
        keys: vec!["seekto".to_string()],
        ..Default::default()
    };
    h.run(50.0, f64::NAN);
    assert_eq!(
        *h.log.borrow(),
        vec!["seekTo:NaN:1".to_string(), "play:1".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls give identical logs.
    let h = Harness {
        has_controller: true,
        keys: vec!["seekto".to_string()],
        ..Default::default()
    };
    h.run(75.0, 200.0);
    h.run(75.0, 200.0);
    let log = h.log.borrow();
    assert_eq!(log.len(), 4);
    assert_eq!(log[0], log[2]);
    assert_eq!(log[1], log[3]);
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64> + f64 + Vec<String> (keys) + seams:
    // no injection surface at the type level for the control flow;
    // hostile key strings are inert data (the equality check only);
    // determinism holds.
    let h = Harness {
        has_controller: true,
        keys: vec!["; rm -rf /".to_string(), "seekto".to_string()],
        ..Default::default()
    };
    h.run(75.0, 200.0);
    assert_eq!(h.log.borrow().len(), 2);
}
