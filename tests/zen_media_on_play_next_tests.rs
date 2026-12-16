// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onPlayNext()` —
// `src/zen/media/ZenMediaController.sys.mjs:359` (Q1924): the
// supportedKeys-guarded next-track delegation (the prev/next twin —
// differs ONLY in the key + the operation). Pins from probe
// b108_probe.js P3a-P3b (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_play_next;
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
        on_play_next(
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
            |c| self.log.borrow_mut().push(format!("nextTrack:{c}")),
        );
    }
}

#[test]
fn unit_key_present_fires() {
    // P3a: the keys contain "nexttrack" → nextTrack.
    let h = Harness {
        has_controller: true,
        keys: vec!["playpause".to_string(), "nexttrack".to_string()],
        ..Default::default()
    };
    h.run();
    assert_eq!(*h.log.borrow(), vec!["nextTrack:1".to_string()]);
}

#[test]
fn edge_key_absent_noop() {
    // P3b: the key absent → nothing.
    let h = Harness {
        has_controller: true,
        keys: vec![],
        ..Default::default()
    };
    h.run();
    assert!(h.log.borrow().is_empty());
}

#[test]
fn edge_nullish_shortcircuit() {
    // The NULLISH controller — the `?.` chain short-circuits BEFORE
    // the keys read (the read-count witness: ZERO reads; the P2c
    // twin).
    let h = Harness::default();
    h.run();
    assert!(h.log.borrow().is_empty());
    assert_eq!(*h.keys_reads.borrow(), 0);
}

#[test]
fn unit_key_literal_verbatim() {
    // The "nexttrack" literal is VERBATIM and case/whitespace
    // sensitive: near-misses do NOT fire.
    for keys in [
        vec!["nexttrack ".to_string()],
        vec!["NEXTTRACK".to_string()],
        vec!["nexttrackx".to_string()],
        vec!["nextrac".to_string()],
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
        keys: vec!["nexttrack".to_string()],
        ..Default::default()
    };
    h.run();
    h.run();
    let log = h.log.borrow();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0], log[1]);
    assert_eq!(log[1], "nextTrack:1");
}

#[test]
fn family_symmetry_prev_key_no_fire() {
    // The prev/next twin: the "previoustrack" key must NOT fire next.
    let h = Harness {
        has_controller: true,
        keys: vec!["previoustrack".to_string()],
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
        keys: vec!["javascript:alert(1)".to_string(), "nexttrack".to_string()],
        ..Default::default()
    };
    h.run();
    assert_eq!(*h.log.borrow(), vec!["nextTrack:1".to_string()]);
}
