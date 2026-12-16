// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onClose()` —
// `src/zen/media/ZenMediaController.sys.mjs:407` (Q1930): the
// controller/sharing branch + the UNCONDITIONAL destroy. Pins from
// probe b112_probe.js P4 (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs).
use rewritten_rust::zen::media::{on_close, on_deactivated};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_controller_pauses_user_no_webrtc() {
    // P4a: the controller branch pauses with the VERBATIM "user"
    // source and sends NOTHING over WebRTC.
    let h = Harness::default();
    on_close(
        Some(7),
        |c, reason| h.log.borrow_mut().push(format!("pause:{c}:{reason}")),
        |msg| h.log.borrow_mut().push(format!("webrtc:{msg}")),
        || h.log.borrow_mut().push("destroy".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["pause:7:user".to_string(), "destroy".to_string()]
    );
}

#[test]
fn unit_sharing_unmutes_both_no_pause() {
    // P4b: the sharing (no-controller) branch sends the TWO unmute
    // messages and pauses NOTHING.
    let h = Harness::default();
    on_close(
        None,
        |c, reason| h.log.borrow_mut().push(format!("pause:{c}:{reason}")),
        |msg| h.log.borrow_mut().push(msg.to_string()),
        || h.log.borrow_mut().push("destroy".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "webrtc:UnmuteMicrophone".to_string(),
            "webrtc:UnmuteCamera".to_string(),
            "destroy".to_string()
        ]
    );
}

#[test]
fn unit_unmute_order_mic_first() {
    // P4d: the FIXED order — mic FIRST, camera SECOND (the source
    // statement order at :413-414).
    let messages = std::cell::RefCell::new(Vec::new());
    on_close(
        None,
        |_, _| panic!("pause on sharing branch"),
        |msg| messages.borrow_mut().push(msg.to_string()),
        || {},
    );
    assert_eq!(messages.borrow()[0], "webrtc:UnmuteMicrophone");
    assert_eq!(messages.borrow()[1], "webrtc:UnmuteCamera");
}

#[test]
fn unit_destroy_unconditional_last() {
    // P4c: destroy() fires UNCONDITIONALLY — the LAST entry on BOTH
    // branches (the controller branch and the sharing branch alike).
    for controller in [Some(1_u64), None] {
        let h = Harness::default();
        on_close(
            controller,
            |c, reason| h.log.borrow_mut().push(format!("pause:{c}:{reason}")),
            |msg| h.log.borrow_mut().push(msg.to_string()),
            || h.log.borrow_mut().push("destroy".to_string()),
        );
        let log = h.log.borrow();
        assert_eq!(
            log.last().map(String::as_str),
            Some("destroy"),
            "controller={controller:?}"
        );
        assert_eq!(log.iter().filter(|e| e.as_str() == "destroy").count(), 1);
    }
}

#[test]
fn unit_branches_exclusive() {
    // The branch witness: pause appears ONLY with a controller;
    // webrtc messages ONLY without (never both, never neither's
    // opposite).
    let h = Harness::default();
    on_close(
        Some(2),
        |_, _| h.log.borrow_mut().push("pause".to_string()),
        |msg| h.log.borrow_mut().push(format!("webrtc:{msg}")),
        || {},
    );
    let log = h.log.borrow();
    assert!(log.contains(&"pause".to_string()));
    assert!(!log.iter().any(|e| e.starts_with("webrtc:")));
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each fired seam runs EXACTLY once per call (one branch leg +
    // destroy).
    let mut pauses = 0;
    let sends = std::cell::Cell::new(0_usize);
    let mut destroys = 0;
    on_close(
        Some(3),
        |_, _| pauses += 1,
        |_| sends.set(sends.get() + 1),
        || destroys += 1,
    );
    assert_eq!(pauses, 1);
    assert_eq!(sends.get(), 0);
    assert_eq!(destroys, 1);
}

#[test]
fn family_on_deactivated_adapter() {
    // The family pin: `onDeactivated` (Q1906, the destroy adapter)
    // calls the SAME destroy the onClose tail calls unconditionally —
    // the card's death is the shared terminus (both fire destroy
    // exactly once).
    let h = Harness::default();
    let mut destroys = 0;
    on_close(
        None,
        |_, _| panic!("pause on sharing"),
        |_| {},
        || {
            destroys += 1;
            h.log.borrow_mut().push("destroy".to_string())
        },
    );
    on_deactivated(|| {
        destroys += 1;
        h.log.borrow_mut().push("destroy".to_string())
    });
    assert_eq!(destroys, 2); // one per path
    assert_eq!(
        *h.log.borrow(),
        vec!["destroy".to_string(), "destroy".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_close(
            None,
            |_, _| {},
            |msg| h.log.borrow_mut().push(msg.to_string()),
            || h.log.borrow_mut().push("destroy".to_string()),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 6); // 2 × (2 unmutes + destroy)
    assert_eq!(h.log.borrow()[0], h.log.borrow()[3]);
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64> + three seams: the literals are
    // fixed ("user", the two unmute messages); no injection surface;
    // the body is total (destroy always).
    let h = Harness::default();
    on_close(
        Some(u64::MAX),
        |c, reason| {
            assert_eq!(c, u64::MAX);
            assert_eq!(reason, "user");
        },
        |_| panic!("webrtc on controller branch"),
        || h.log.borrow_mut().push("done".to_string()),
    );
    assert_eq!(*h.log.borrow(), vec!["done".to_string()]);
}
