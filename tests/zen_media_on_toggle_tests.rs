// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onToggle()` —
// `src/zen/media/ZenMediaController.sys.mjs:345` (Q1922): the
// play/pause toggle with the optional-chaining nullish mirror. Pins
// from probe b108_probe.js P1a-P1c (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_toggle;
use std::cell::RefCell;

/// The controller handle (the `Option<u64>` media-module convention).
const CTRL: u64 = 1;

#[derive(Default)]
struct Harness {
    has_controller: bool,
    is_playing: bool,
    log: RefCell<Vec<String>>,
    is_playing_calls: RefCell<usize>,
}

impl Harness {
    fn run(&self) {
        on_toggle(
            if self.has_controller {
                Some(CTRL)
            } else {
                None
            },
            |c| {
                *self.is_playing_calls.borrow_mut() += 1;
                assert_eq!(c, CTRL);
                self.is_playing
            },
            |c, src| self.log.borrow_mut().push(format!("pause:{src}:{c}")),
            |c| self.log.borrow_mut().push(format!("play:{c}")),
        );
    }
}

#[test]
fn unit_playing_pauses() {
    // P1a: controller present + isPlaying → pause("user").
    let h = Harness {
        has_controller: true,
        is_playing: true,
        ..Default::default()
    };
    h.run();
    assert_eq!(*h.log.borrow(), vec!["pause:user:1".to_string()]);
}

#[test]
fn unit_paused_plays() {
    // P1b: controller present + not playing → play.
    let h = Harness {
        has_controller: true,
        is_playing: false,
        ..Default::default()
    };
    h.run();
    assert_eq!(*h.log.borrow(), vec!["play:1".to_string()]);
}

#[test]
fn edge_nullish_controller_noop() {
    // P1c: the NULLISH controller — `?.isPlaying` is undefined
    // (falsy) → the else branch's `?.play()` is a NO-OP; the state
    // read NEVER fires (the `?.` short-circuit — the read-count
    // witness).
    let h = Harness::default();
    h.run();
    assert!(h.log.borrow().is_empty());
    assert_eq!(*h.is_playing_calls.borrow(), 0);
}

#[test]
fn unit_pause_source_verbatim() {
    // The "user" pause source is the VERBATIM literal (the log
    // records the exact argument).
    let h = Harness {
        has_controller: true,
        is_playing: true,
        ..Default::default()
    };
    h.run();
    let log = h.log.borrow();
    assert_eq!(log.len(), 1);
    assert!(log[0].starts_with("pause:user"));
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls give identical logs (the unit is
    // stateless; the controller state is caller-side).
    let h = Harness {
        has_controller: true,
        is_playing: false,
        ..Default::default()
    };
    h.run();
    h.run();
    let log = h.log.borrow();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0], log[1]);
    assert_eq!(log[1], "play:1");
}

#[test]
fn family_toggle_complementarity() {
    // The two branches are complementary: playing → pause ONLY,
    // paused → play ONLY (never both).
    let playing = Harness {
        has_controller: true,
        is_playing: true,
        ..Default::default()
    };
    playing.run();
    assert_eq!(*playing.log.borrow(), vec!["pause:user:1".to_string()]);
    let paused = Harness {
        has_controller: true,
        is_playing: false,
        ..Default::default()
    };
    paused.run();
    assert_eq!(*paused.log.borrow(), vec!["play:1".to_string()]);
}

#[test]
fn security_f64_domain_no_surface() {
    // The domain is Option<u64> + bool + seams: `<script>`,
    // `javascript:`, `; rm -rf /` are not representable as inputs
    // (type-level guarantee); no DOM/FFI; determinism holds.
    let h = Harness {
        has_controller: true,
        is_playing: true,
        ..Default::default()
    };
    h.run();
    let first = h.log.borrow().clone();
    h.run();
    assert_eq!(h.log.borrow().len(), first.len() * 2);
}
