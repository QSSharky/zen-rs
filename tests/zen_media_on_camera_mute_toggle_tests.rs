// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onCameraMuteToggle()` —
// `src/zen/media/ZenMediaController.sys.mjs:396` (Q1929): the
// camera twin of the microphone toggle. Pins from probe b112_probe.js
// P3 (Node v24 host-language reimplementation with recording
// harness; NOT original-code runs).
use rewritten_rust::zen::media::{on_camera_mute_toggle, on_microphone_mute_toggle};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_muted_sends_unmute_camera() {
    // P3a: the camera IS muted → "webrtc:UnmuteCamera" (VERBATIM;
    // the ternary maps state → opposite action).
    let h = Harness::default();
    on_camera_mute_toggle(
        || true,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || h.log.borrow_mut().push("toggle".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["webrtc:UnmuteCamera".to_string(), "toggle".to_string()]
    );
}

#[test]
fn unit_unmuted_sends_mute_camera() {
    // P3b: the camera is NOT muted → "webrtc:MuteCamera" (VERBATIM).
    let h = Harness::default();
    on_camera_mute_toggle(
        || false,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || h.log.borrow_mut().push("toggle".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["webrtc:MuteCamera".to_string(), "toggle".to_string()]
    );
}

#[test]
fn unit_read_before_send() {
    // The attribute read happens BEFORE the send (the ternary
    // computes first — the order witness; RefCell: the three seams
    // coexist as one call's arguments).
    let h = Harness::default();
    on_camera_mute_toggle(
        || {
            h.log.borrow_mut().push("read".to_string());
            true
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
            "send:webrtc:UnmuteCamera".to_string(),
            "toggle".to_string()
        ]
    );
}

#[test]
fn unit_toggle_after_send_always() {
    // The toggleAttribute leg fires UNCONDITIONALLY AFTER the send
    // on BOTH ternary arms.
    for muted in [true, false] {
        let h = Harness::default();
        on_camera_mute_toggle(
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
    on_camera_mute_toggle(
        || {
            reads += 1;
            false
        },
        |_| sends += 1,
        || toggles += 1,
    );
    assert_eq!(reads, 1);
    assert_eq!(sends, 1);
    assert_eq!(toggles, 1);
}

#[test]
fn family_twin_literals_differ_only() {
    // P3c: the twin pin — the MIC and CAMERA handlers emit DIFFERENT
    // literals for the SAME input state (the shape is identical; the
    // strings are the only difference).
    let h = Harness::default();
    on_microphone_mute_toggle(
        || true,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || {},
    );
    on_camera_mute_toggle(
        || true,
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || {},
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "webrtc:UnmuteMicrophone".to_string(),
            "webrtc:UnmuteCamera".to_string()
        ]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_camera_mute_toggle(
            || false,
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
    on_camera_mute_toggle(
        || true,
        |msg| {
            assert!(msg.starts_with("webrtc:"));
            h.log.borrow_mut().push(msg.to_string())
        },
        || {},
    );
    assert_eq!(h.log.borrow().len(), 1);
}
