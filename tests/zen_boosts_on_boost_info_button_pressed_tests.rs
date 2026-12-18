// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onBoostInfoButtonPressed(event)` —
// `src/zen/boosts/ZenBoostReceiveDialog.mjs:146` (Q0421 — size 12, SYNC):
// the SINGLE openPopup leg with the VERBATIM literals ("end_before" +
// the offsets 4/0 — x FIRST + the two false flags) port-side; the anchor
// and the trailing event ride as handles. Pins from probe b254_probe.js
// I1–I6 (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_boost_info_button_pressed;
use std::cell::RefCell;

#[test]
fn unit_single_leg_anchor_flows() {
    // I1: the single openPopup leg; the anchor (event.currentTarget) flows.
    let seen = RefCell::new(String::new());
    on_boost_info_button_pressed(11, 99, |anchor, placement, x, y, f1, f2, event| {
        *seen.borrow_mut() = format!("{anchor}|{placement}|{x}|{y}|{f1}|{f2}|{event}");
    });
    assert_eq!(seen.borrow().as_str(), "11|end_before|4|0|false|false|99");
}

#[test]
fn unit_placement_verbatim() {
    // I2: the placement literal VERBATIM port-side — "end_before".
    let seen = RefCell::new(String::new());
    on_boost_info_button_pressed(1, 2, |_, placement, _, _, _, _, _| {
        *seen.borrow_mut() = placement.to_string()
    });
    assert_eq!(seen.borrow().as_str(), "end_before");
}

#[test]
fn unit_offsets_x_first() {
    // I3: the offsets — x=4 FIRST, y=0 SECOND (the B253 sibling's 0/4 is
    // the MIRROR — the order witness).
    let seen = RefCell::new(String::new());
    on_boost_info_button_pressed(1, 2, |_, _, x, y, _, _, _| {
        *seen.borrow_mut() = format!("{x}|{y}")
    });
    assert_eq!(seen.borrow().as_str(), "4|0");
}

#[test]
fn unit_two_false_flags() {
    // I4: the TWO false flags ride verbatim.
    let seen = RefCell::new(String::new());
    on_boost_info_button_pressed(1, 2, |_, _, _, _, f1, f2, _| {
        *seen.borrow_mut() = format!("{f1}|{f2}")
    });
    assert_eq!(seen.borrow().as_str(), "false|false");
}

#[test]
fn unit_event_last_argument() {
    // I5: the trailing event object is the LAST argument.
    let seen = RefCell::new(0);
    on_boost_info_button_pressed(1, 77, |_, _, _, _, _, _, event| *seen.borrow_mut() = event);
    assert_eq!(*seen.borrow(), 77);
}

#[test]
fn unit_exactly_one_leg() {
    // I6: exactly ONE leg — no other operations (the counter witness).
    let count = RefCell::new(0);
    on_boost_info_button_pressed(1, 2, |_, _, _, _, _, _, _| {
        *count.borrow_mut() += 1;
    });
    assert_eq!(*count.borrow(), 1);
}

#[test]
fn purity_1000_leg_matrix() {
    // Purity x1000: the leg carries the SAME literals over the spread —
    // stable answers, no drift.
    for i in 0..1000 {
        let seen = RefCell::new(String::new());
        on_boost_info_button_pressed(
            i as u64,
            (i as u64).wrapping_mul(7),
            |anchor, placement, x, y, f1, f2, event| {
                *seen.borrow_mut() = format!("{anchor}|{placement}|{x}|{y}|{f1}|{f2}|{event}");
            },
        );
        assert_eq!(
            seen.borrow().as_str(),
            format!(
                "{}|end_before|4|0|false|false|{}",
                i as u64,
                (i as u64).wrapping_mul(7)
            ),
            "case {i}"
        );
    }
}
