// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onKey` (the key handler lambda of
// `#watchNewTabPasteModifier`) — `src/zen/spaces/ZenSpace.mjs:644`
// (Q2557): offer(getModifierState("Accel")). Pins from probe
// b126_probe.js P2/P6/P7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::on_key;

#[test]
fn unit_accel_literal_verbatim() {
    // P2a: the "Accel" modifier literal — VERBATIM, in the port.
    let mut asked = String::new();
    on_key(
        |key| {
            asked = key.to_string();
            true
        },
        |_| {},
    );
    assert_eq!(asked, "Accel");
    assert_eq!(asked, "Accel");
}

#[test]
fn unit_true_state_offers_true() {
    // P2b: the modifier state true passes through to the offer.
    let offered = std::cell::Cell::new(false);
    on_key(|_| true, |v| offered.set(v));
    assert!(offered.get());
}

#[test]
fn unit_false_state_offers_false() {
    // P2c: the modifier state false — the offer(false) leg.
    let offered = std::cell::Cell::new(true);
    on_key(|_| false, |v| offered.set(v));
    assert!(!offered.get());
}

#[test]
fn unit_seam_order_modifier_then_offer() {
    // The modifier read happens BEFORE the offer fires.
    let order = std::cell::RefCell::new(Vec::new());
    on_key(
        |_| {
            order.borrow_mut().push("modifier");
            true
        },
        |_| order.borrow_mut().push("offer"),
    );
    assert_eq!(*order.borrow(), vec!["modifier", "offer"]);
}

#[test]
fn unit_single_fire_each_seam() {
    // Each seam fires EXACTLY once per call.
    let mods = std::cell::Cell::new(0_usize);
    let offers = std::cell::Cell::new(0_usize);
    on_key(
        |_| {
            mods.set(mods.get() + 1);
            false
        },
        |_| offers.set(offers.get() + 1),
    );
    assert_eq!(mods.get(), 1);
    assert_eq!(offers.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:645): the offer receives
    // the modifier state — modeled as identity composition.
    let reference = |state: bool| -> bool { state };
    for state in [false, true] {
        let mut got = None;
        on_key(|_| state, |v| got = Some(v));
        assert_eq!(got, Some(reference(state)));
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical outcome per state.
    for i in 0..1000 {
        let state = i % 2 == 0;
        let mut got = None;
        on_key(|_| state, |v| got = Some(v));
        assert_eq!(got, Some(state), "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The "Accel" literal is FIXED in the port; the state is a
    // pure bool — no interpretation surface.
    let mut asked = String::new();
    on_key(
        |key| {
            asked = key.to_string();
            false
        },
        |_| {},
    );
    assert_eq!(asked, "Accel");
    assert!(!asked.contains("<"));
}

#[test]
fn family_link_q2556_q2559() {
    // P6d: the Q2556 row (:636 — deferred batch) registers this
    // lambda for keydown+keyup; the offer seam IS the Q2559 port.
    // The lambda identity pin: the literal "Accel" + the pass-through.
    let mut offered_state = None;
    on_key(|_| true, |v| offered_state = Some(v));
    assert_eq!(offered_state, Some(true));
}
