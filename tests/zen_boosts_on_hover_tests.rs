// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onHover(index, selector)` —
// `src/zen/boosts/ZenZapBar.mjs:65` (Q0614): sets `_hoveredIndex`
// FIRST, then sends "ZenBoost:ZapBarHover" with payload `{ selector }`.
// Probe pins (/tmp/opencode/b101_probe.js P1/P2; Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{
    on_hover, on_unhover, ZapBarState, ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE,
    ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE,
};
use std::cell::Cell;
use std::cell::RefCell;

#[test]
fn unit_state_updated_and_message_sent() {
    // Probe P1: the state field takes the index; the send seam receives
    // the hover message name and the payload.
    let mut state = ZapBarState { hovered_index: -1 };
    let sent = RefCell::new(Vec::<String>::new());
    on_hover(&mut state, 3, "my-selector", |name, payload| {
        sent.borrow_mut().push(name.to_string());
        sent.borrow_mut().push(payload.selector.to_string());
    });
    assert_eq!(state.hovered_index, 3);
    assert_eq!(
        *sent.borrow(),
        vec![
            "ZenBoost:ZapBarHover".to_string(),
            "my-selector".to_string()
        ]
    );
}

#[test]
fn unit_send_fires_and_state_updated() {
    // Probe P2 order witness (state-before-send): the FINE-GRAINED
    // in-call observation (state value AT send time) is blocked by
    // the borrow checker (&mut state outlives the closure capture) —
    // the order is instead STRUCTURALLY mirrored in the port body
    // (assignment statement precedes the send statement) and pinned
    // host-side by probe P2 (stateAtSend=[0,-1]). This test asserts
    // the joint outcome: the send seam fired AND the state field
    // holds the index.
    let mut state = ZapBarState { hovered_index: -1 };
    let fired = Cell::new(false);
    on_hover(&mut state, 7, "s", |_name, _payload| fired.set(true));
    assert!(fired.get());
    assert_eq!(state.hovered_index, 7);
}

#[test]
fn unit_payload_selector_identity() {
    // Probe P1/P2: the payload carries the selector byte-for-byte —
    // the empty string stays the empty string (no trimming, no
    // substitution).
    let mut state = ZapBarState { hovered_index: 0 };
    let seen = RefCell::new(Vec::<String>::new());
    on_hover(&mut state, 0, "", |_name, payload| {
        seen.borrow_mut().push(payload.selector.to_string());
    });
    on_hover(&mut state, 1, "a-b.c", |_name, payload| {
        seen.borrow_mut().push(payload.selector.to_string());
    });
    assert_eq!(*seen.borrow(), vec!["".to_string(), "a-b.c".to_string()]);
}

#[test]
fn edge_index_values_passthrough() {
    // Probe P2: the index passes through untouched — 0, -1, positive,
    // and large i64 values (the assignment is a plain store).
    let mut state = ZapBarState { hovered_index: 0 };
    for index in [0i64, -1, 1, i64::MAX / 2, i64::MAX] {
        on_hover(&mut state, index, "s", |_name, _payload| {});
        assert_eq!(state.hovered_index, index);
    }
}

#[test]
fn pin_message_constant() {
    // The observed literal "ZenBoost:ZapBarHover" (:67) — pinned
    // verbatim (20 chars; the sibling unhover constant is the only
    // other message name in the module).
    assert_eq!(ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE, "ZenBoost:ZapBarHover");
    assert_eq!(ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE.len(), 20);
}

#[test]
fn family_pin_hover_vs_unhover() {
    // The sibling `onUnhover` (Q0615, DONE) sends the UNHOVER
    // constant and resets the index to -1; the hover message is
    // distinct — the two names never cross.
    assert_ne!(
        ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE,
        ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE
    );
    let mut state = ZapBarState { hovered_index: 5 };
    let sent = RefCell::new(String::new());
    on_unhover(&mut state, |name| sent.borrow_mut().push_str(name));
    assert_eq!(state.hovered_index, -1);
    assert_eq!(&*sent.borrow(), "ZenBoost:ZapBarUnhover");
}

#[test]
fn purity_repeated_calls_last_index_wins() {
    // Repeated calls are stateless per call: each fires one send; the
    // final state is the LAST index (the field is overwritten).
    let mut state = ZapBarState { hovered_index: -1 };
    let sends = Cell::new(0usize);
    on_hover(&mut state, 1, "a", |_n, _p| sends.set(sends.get() + 1));
    on_hover(&mut state, 2, "b", |_n, _p| sends.set(sends.get() + 1));
    on_hover(&mut state, 3, "c", |_n, _p| sends.set(sends.get() + 1));
    assert_eq!(sends.get(), 3);
    assert_eq!(state.hovered_index, 3);
}

#[test]
fn security_thousand_calls_total() {
    // 1000 repeated calls — total, no crash, every call completes the
    // sequence (the counter witness).
    let mut state = ZapBarState { hovered_index: -1 };
    let calls = Cell::new(0usize);
    for k in 0..1000i64 {
        on_hover(&mut state, k, "s", |_n, _p| calls.set(calls.get() + 1));
    }
    assert_eq!(calls.get(), 1000);
    assert_eq!(state.hovered_index, 999);
}
