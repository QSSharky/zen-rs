// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onPip()` —
// `src/zen/media/ZenMediaController.sys.mjs:379` (Q1927): the
// PictureInPicture actor message. Pins from probe b112_probe.js P1
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::media::on_pip;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_message_verbatim() {
    // P1a: the message literal is VERBATIM —
    // "PictureInPicture:KeyToggle" (the pin witnesses the exact
    // string the port emits).
    let h = Harness::default();
    on_pip(|msg| h.log.borrow_mut().push(msg.to_string()));
    assert_eq!(
        *h.log.borrow(),
        vec!["PictureInPicture:KeyToggle".to_string()]
    );
}

#[test]
fn unit_exactly_one_send() {
    // Exactly ONE send per call (the single-statement body).
    let h = Harness::default();
    let mut sends = 0;
    on_pip(|_| sends += 1);
    assert_eq!(sends, 1);
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_no_other_messages() {
    // The body sends NOTHING else — the log holds exactly one entry
    // (no actor-name leak, no extra messages).
    let h = Harness::default();
    on_pip(|msg| h.log.borrow_mut().push(msg.to_string()));
    assert_eq!(h.log.borrow().len(), 1);
}

#[test]
fn unit_repeated_calls_identical() {
    // Repeated calls — identical single-entry logs.
    let h = Harness::default();
    for _ in 0..3 {
        on_pip(|msg| h.log.borrow_mut().push(msg.to_string()));
    }
    assert_eq!(h.log.borrow().len(), 3);
    assert!(h
        .log
        .borrow()
        .iter()
        .all(|m| m == "PictureInPicture:KeyToggle"));
}

#[test]
fn family_command_button_route() {
    // The family pin: onPip is reached from the card's `command`
    // listener via the `.zen-media-pip-button` route (the #initListeners
    // dispatch chain) — the handler itself is message-only; all the
    // button-matching lives caller-side.
    let h = Harness::default();
    // Simulated dispatch: button matches pip → onPip fires.
    let button_is_pip = true;
    if button_is_pip {
        on_pip(|msg| h.log.borrow_mut().push(msg.to_string()));
    }
    assert_eq!(
        *h.log.borrow(),
        vec!["PictureInPicture:KeyToggle".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical logs.
    let h = Harness::default();
    for _ in 0..1000 {
        on_pip(|msg| h.log.borrow_mut().push(msg.to_string()));
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert!(h
        .log
        .borrow()
        .iter()
        .all(|m| m == "PictureInPicture:KeyToggle"));
}

#[test]
fn security_no_surface() {
    // The domain is ONE FnOnce(&str) seam and NO input data: the
    // message is a fixed literal; no injection surface exists.
    let h = Harness::default();
    on_pip(|msg| {
        assert!(msg.starts_with("PictureInPicture:"));
        h.log.borrow_mut().push(msg.to_string())
    });
    assert_eq!(h.log.borrow().len(), 1);
}
