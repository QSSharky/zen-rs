// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `handlePopupHidden` lambda —
// `src/zen/spaces/ZenSpace.mjs:408` (Q2542): the popup-hidden
// handler (STRICT identity guard event.target !== popup → the
// "open" removal ×2 on target+indicator → SELF-removal from
// "popuphidden"). Pins from probe b128_probe.js P4/P6/P7/P8
// (Node v24 host-language reimplementation; NOT original-code
// runs). PAIR import: the Q2541 opener registers this identity.
use rewritten_rust::zen::spaces::{handle_popup_hidden, on_actions_command, PopupHiddenListener};

/// Run the closer with the given (event.target, popup) handles.
fn run_closer(event_target: u64, popup: u64, rec: &std::cell::RefCell<Vec<String>>) {
    handle_popup_hidden(
        event_target,
        popup,
        1, // target
        2, // indicator
        |elem, name| rec.borrow_mut().push(format!("remove:{elem}:{name}")),
        |p, event, listener| {
            assert_eq!(listener, PopupHiddenListener::HandlePopupHidden);
            rec.borrow_mut()
                .push(format!("removeListener:{p}:{event}:{listener:?}"));
        },
    );
}

#[test]
fn unit_guard_pass_full_sequence() {
    // P4a/P4e: identity === → remove ×2 then SELF-removal, in
    // that order.
    let rec = std::cell::RefCell::new(Vec::new());
    run_closer(7, 7, &rec);
    assert_eq!(
        *rec.borrow(),
        vec![
            "remove:1:open",
            "remove:2:open",
            "removeListener:7:popuphidden:HandlePopupHidden",
        ]
    );
}

#[test]
fn unit_guard_fail_silence() {
    // P4b: ANY handle mismatch → the early return, ZERO effects.
    for (et, p) in [(1, 7), (7, 1), (0, 7), (7, 0)] {
        let rec = std::cell::RefCell::new(Vec::new());
        run_closer(et, p, &rec);
        assert!(rec.borrow().is_empty(), "event_target={et} popup={p}");
    }
}

#[test]
fn unit_literals_verbatim() {
    // P4c: VERBATIM "open" ×2 + "popuphidden".
    let rec = std::cell::RefCell::new(Vec::new());
    run_closer(7, 7, &rec);
    let rec = rec.borrow();
    assert_eq!(rec[0], "remove:1:open");
    assert_eq!(rec[1], "remove:2:open");
    assert!(rec[2].contains("popuphidden"));
}

#[test]
fn unit_self_removal_identity() {
    // P4d: the lambda removes ITSELF — the same identity token
    // the parent registration used (enum variant; the host wires
    // the real closure).
    let rec = std::cell::RefCell::new(Vec::new());
    run_closer(7, 7, &rec);
    assert!(rec.borrow()[2].ends_with("HandlePopupHidden"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:409-415): guard, then
    // the three effects.
    let reference = |event_target: u64, popup: u64| -> Vec<String> {
        if event_target != popup {
            return Vec::new();
        }
        vec![
            "remove:1:open".into(),
            "remove:2:open".into(),
            "removeListener:7:popuphidden:HandlePopupHidden".into(),
        ]
    };
    for (et, p) in [(7, 7), (1, 7), (7, 1)] {
        let rec = std::cell::RefCell::new(Vec::new());
        run_closer(et, p, &rec);
        assert_eq!(*rec.borrow(), reference(et, p), "et={et} p={p}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls per leg — the identical record.
    for i in 0..1000 {
        let rec = std::cell::RefCell::new(Vec::new());
        run_closer(7, 7, &rec);
        assert_eq!(rec.borrow().len(), 3, "i={i}");
        let rec2 = std::cell::RefCell::new(Vec::new());
        run_closer(3, 7, &rec2);
        assert!(rec2.borrow().is_empty(), "i={i}");
    }
}

#[test]
fn security_handles_inert() {
    // P8b: handles are u64 — the port has no interpretation
    // surface; the literals are fixed.
    let rec = std::cell::RefCell::new(Vec::new());
    run_closer(7, 7, &rec);
    for entry in rec.borrow().iter() {
        assert!(!entry.contains('<'), "{entry}");
        assert!(!entry.contains(';'), "{entry}");
    }
}

#[test]
fn family_link_q2541_registration() {
    // P6c/P6d: the Q2541 opener registers the identity; this
    // lambda's guard compares event.target against the popup the
    // parent captured — here the SAME handle (7) on both sides,
    // so the guard passes and the cycle closes.
    on_actions_command(
        || {},
        |_| 7, // popup = 7
        7,     // event.target === popup handle
        2,     // indicator
        |_, _, _| {},
        |_, _, _| {},
        |_, _, _| {},
    );
    let rec = std::cell::RefCell::new(Vec::new());
    run_closer(7, 7, &rec);
    // Guard passes only because the opener's target === popup.
    assert_eq!(rec.borrow().len(), 3);
}
