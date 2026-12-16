// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onPlayPrev()` —
// `src/zen/media/ZenMediaController.sys.mjs:353` (Q1923): the
// supportedKeys-guarded prev-track delegation with the
// optional-chaining short-circuit. Pins from probe b108_probe.js
// P2a-P2c (Node v24 host-language reimplementation with recording
// harness; NOT original-code runs).
use rewritten_rust::zen::media::on_play_prev;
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
    fn run(&self) {
        on_play_prev(
            if self.has_controller {
                Some(CTRL)
            } else {
                None
            },
            |c| {
                *self.keys_reads.borrow_mut() += 1;
                assert_eq!(c, CTRL);
                self.keys.clone()
            },
            |c| self.log.borrow_mut().push(format!("prevTrack:{c}")),
        );
    }
}

#[test]
fn unit_key_present_fires() {
    // P2a: the keys contain "previoustrack" → prevTrack.
    let h = Harness {
        has_controller: true,
        keys: vec!["playpause".to_string(), "previoustrack".to_string()],
        ..Default::default()
    };
    h.run();
    assert_eq!(*h.log.borrow(), vec!["prevTrack:1".to_string()]);
}

#[test]
fn edge_key_absent_noop() {
    // P2b: the key absent → nothing.
    let h = Harness {
        has_controller: true,
        keys: vec!["playpause".to_string()],
        ..Default::default()
    };
    h.run();
    assert!(h.log.borrow().is_empty());
}

#[test]
fn edge_nullish_shortcircuit() {
    // P2c: the NULLISH controller — the `?.` chain short-circuits
    // BEFORE the keys read (the read-count witness: ZERO reads).
    let h = Harness::default();
    h.run();
    assert!(h.log.borrow().is_empty());
    assert_eq!(*h.keys_reads.borrow(), 0);
}

#[test]
fn unit_key_literal_verbatim() {
    // The "previoustrack" literal is VERBATIM and case/whitespace
    // sensitive: near-misses do NOT fire.
    for keys in [
        vec!["previoustrack ".to_string()],
        vec!["PREVIOUSTRACK".to_string()],
        vec!["previoustrackx".to_string()],
        vec!["previoustrac".to_string()],
    ] {
        let h = Harness {
            has_controller: true,
            keys,
            ..Default::default()
        };
        h.run();
        assert!(h.log.borrow().is_empty(), "near-miss fired: {:?}", h.log);
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls give identical results.
    let h = Harness {
        has_controller: true,
        keys: vec!["previoustrack".to_string()],
        ..Default::default()
    };
    h.run();
    h.run();
    let log = h.log.borrow();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0], log[1]);
    assert_eq!(log[1], "prevTrack:1");
}

#[test]
fn family_symmetry_next_key_no_fire() {
    // The prev/next pair differs ONLY in the key + the operation:
    // the "nexttrack" key must NOT fire prev.
    let h = Harness {
        has_controller: true,
        keys: vec!["nexttrack".to_string()],
        ..Default::default()
    };
    h.run();
    assert!(h.log.borrow().is_empty());
    assert_eq!(*h.keys_reads.borrow(), 1);
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64> + Vec<String> (keys) + seams: no
    // injection surface at the type level for the control flow;
    // hostile key strings are inert data (the equality check only —
    // no regex/eval); determinism holds.
    let h = Harness {
        has_controller: true,
        keys: vec![
            "<script>alert(1)</script>".to_string(),
            "previoustrack".to_string(),
        ],
        ..Default::default()
    };
    h.run();
    assert_eq!(*h.log.borrow(), vec!["prevTrack:1".to_string()]);
}
