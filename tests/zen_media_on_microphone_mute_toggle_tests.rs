// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onMicrophoneMuteToggle()` —
// `src/zen/media/ZenMediaController.sys.mjs:385` (Q1928): the
// ternary mute/unmute message + attribute toggle. Pins from probe
// b112_probe.js P2 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_microphone_mute_toggle;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_muted_sends_unmute() {
    // P2a: the mic IS muted → "webrtc:UnmuteMicrophone" (the ternary
    // maps the current state to the OPPOSITE action; VERBATIM).
    let h = Harness::default();
    on_microphone_mute_toggle(
        || true,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || h.log.borrow_mut().push("toggle".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["webrtc:UnmuteMicrophone".to_string(), "toggle".to_string()]
    );
}

#[test]
fn unit_unmuted_sends_mute() {
    // P2b: the mic is NOT muted → "webrtc:MuteMicrophone" (VERBATIM).
    let h = Harness::default();
    on_microphone_mute_toggle(
        || false,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || h.log.borrow_mut().push("toggle".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["webrtc:MuteMicrophone".to_string(), "toggle".to_string()]
    );
}

#[test]
fn unit_read_before_send() {
    // The attribute read happens BEFORE the send (the ternary
    // computes first — the order witness; RefCell: the three seams
    // coexist as one call's arguments).
    let h = Harness::default();
    on_microphone_mute_toggle(
        || {
            h.log.borrow_mut().push("read".to_string());
            false
        },
        |msg| {
            h.log.borrow_mut().push(format!("send:{msg}"));
        },
        || h.log.borrow_mut().push("toggle".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "read".to_string(),
            "send:webrtc:MuteMicrophone".to_string(),
            "toggle".to_string()
        ]
    );
}

#[test]
fn unit_toggle_after_send_always() {
    // P2c: the toggleAttribute leg fires UNCONDITIONALLY AFTER the
    // send on BOTH ternary arms.
    for muted in [true, false] {
        let h = Harness::default();
        on_microphone_mute_toggle(
            || muted,
            |_| {},
            || h.log.borrow_mut().push("toggle".to_string()),
        );
        assert_eq!(*h.log.borrow(), vec!["toggle".to_string()], "arm {muted}");
    }
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each seam fires EXACTLY once per call.
    let mut reads = 0;
    let mut sends = 0;
    let mut toggles = 0;
    on_microphone_mute_toggle(
        || {
            reads += 1;
            true
        },
        |_| sends += 1,
        || toggles += 1,
    );
    assert_eq!(reads, 1);
    assert_eq!(sends, 1);
    assert_eq!(toggles, 1);
}

#[test]
fn unit_toggle_is_flip_not_force() {
    // The toggleAttribute call carries NO force argument (a flip) —
    // the seam receives NOTHING (unlike the B111 force-seams); the
    // harness witnesses the arity.
    let h = Harness::default();
    on_microphone_mute_toggle(
        || true,
        |_| {},
        || h.log.borrow_mut().push("toggled-no-force".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["toggled-no-force".to_string()]);
}

#[test]
fn family_camera_twin_difference() {
    // The family pin: the camera twin (Q1929) differs ONLY in the
    // literals — the mic uses UnmuteMicrophone/MuteMicrophone; the
    // shape (ternary + send + toggle) is identical.
    let h = Harness::default();
    on_microphone_mute_toggle(
        || true,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || {},
    );
    assert_eq!(*h.log.borrow(), vec!["webrtc:UnmuteMicrophone".to_string()]);
    // The camera arm would emit "webrtc:UnmuteCamera" — pinned in
    // the camera twin's own bin.
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_microphone_mute_toggle(
            || true,
            |msg| h.log.borrow_mut().push(msg.to_string()),
            || h.log.borrow_mut().push("toggle".to_string()),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is one read-seam + two send/toggle seams: the
    // messages are fixed literals; no injection surface exists.
    let h = Harness::default();
    on_microphone_mute_toggle(
        || false,
        |msg| {
            assert!(msg.starts_with("webrtc:"));
            h.log.borrow_mut().push(msg.to_string())
        },
        || {},
    );
    assert_eq!(h.log.borrow().len(), 1);
}
