// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onPlaybackstateChange()` —
// `src/zen/media/ZenMediaController.sys.mjs:138` (Q1903): the
// playback-state class toggle + position refresh. Pins from probe
// b111_probe.js P2 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_playbackstate_change;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_playing_adds_class() {
    // P2a: isPlaying=true → classList.toggle("playing", true) — the
    // seam receives force=true (ADD).
    let h = Harness::default();
    on_playbackstate_change(
        true,
        |force| {
            h.log
                .borrow_mut()
                .push(format!("toggle:{}", if force { "add" } else { "remove" }))
        },
        || h.log.borrow_mut().push("updatePosition".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle:add".to_string(), "updatePosition".to_string()]
    );
}

#[test]
fn unit_stopped_removes_class() {
    // P2b: isPlaying=false → toggle with force=false REMOVES the
    // class (the force value passes through raw).
    let h = Harness::default();
    on_playbackstate_change(
        false,
        |force| {
            h.log
                .borrow_mut()
                .push(format!("toggle:{}", if force { "add" } else { "remove" }))
        },
        || h.log.borrow_mut().push("updatePosition".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle:remove".to_string(), "updatePosition".to_string()]
    );
}

#[test]
fn unit_update_position_always_fires() {
    // P2c: the second leg fires UNCONDITIONALLY — no early return
    // on either force value.
    for is_playing in [true, false] {
        let h = Harness::default();
        let mut updates = 0;
        on_playbackstate_change(is_playing, |_| {}, || updates += 1);
        assert_eq!(updates, 1, "updatePosition skipped for {is_playing}");
    }
}

#[test]
fn unit_leg_order_exact() {
    // The order witness: toggle FIRST, updatePosition SECOND (the
    // source order at :139-140).
    let h = Harness::default();
    on_playbackstate_change(
        true,
        |_| h.log.borrow_mut().push("toggle".to_string()),
        || h.log.borrow_mut().push("update".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle".to_string(), "update".to_string()]
    );
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each seam fires EXACTLY once per call (the two-leg body).
    let h = Harness::default();
    let mut toggles = 0;
    let mut updates = 0;
    on_playbackstate_change(true, |_| toggles += 1, || updates += 1);
    assert_eq!(toggles, 1);
    assert_eq!(updates, 1);
    assert!(h.log.borrow().is_empty());
}

#[test]
fn family_force_value_passthrough() {
    // The force-argument semantics family pin: the seam receives the
    // RAW bool (true → add, false → remove — the DOM classList
    // semantics mirrored by the recording harness).
    let h = Harness::default();
    on_playbackstate_change(true, |f| h.log.borrow_mut().push(f.to_string()), || {});
    on_playbackstate_change(false, |f| h.log.borrow_mut().push(f.to_string()), || {});
    assert_eq!(
        *h.log.borrow(),
        vec!["true".to_string(), "false".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_playbackstate_change(
            true,
            |force| {
                h.log
                    .borrow_mut()
                    .push(format!("toggle:{}", if force { "add" } else { "remove" }))
            },
            || h.log.borrow_mut().push("updatePosition".to_string()),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is one bool + two FnOnce seams: no injection
    // surface; the body is total; determinism holds.
    let h = Harness::default();
    on_playbackstate_change(
        false,
        |f| assert!(!f),
        || h.log.borrow_mut().push("done".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["done".to_string()]);
}
