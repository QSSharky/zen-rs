// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#addPickerObserver()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/boosts/ZenBoostsEditor.mjs:666` (Q0478 — size 7):
// `if (this.#pickerObserverAdded) { return; }
// Services.obs.addObserver(this, "selector-picker-picked");
// this.#pickerObserverAdded = true;` — the idempotence guard.
// Citation: ZenBoostsEditor.mjs:666 — the queue row Q0478 (own
// line, exact, no range). Pins from probe b207_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::add_picker_observer;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard model.
fn ref_add(added: bool, subscribed: &mut Cell<bool>, marked: &mut Cell<bool>) {
    // JS: if (this.#pickerObserverAdded) { return; }
    if added {
        return;
    }
    // JS: Services.obs.addObserver(this, "selector-picker-picked");
    subscribed.set(true);
    // JS: this.#pickerObserverAdded = true;
    marked.set(true);
}

#[test]
fn unit_guard_added_silent() {
    // P3 witness: the observer ALREADY added (added=true) — the
    // guard holds; NEITHER leg runs (idempotence).
    let calls = Cell::new(0);
    let marked = Cell::new(false);
    add_picker_observer(true, |_| calls.set(calls.get() + 1), || marked.set(true));
    assert_eq!(calls.get(), 0);
    assert!(!marked.get());
}

#[test]
fn unit_guard_false_subscribes_and_marks() {
    // P3: the observer NOT yet added (added=false) — the guard
    // admits BOTH legs (subscribe + flag write).
    let subscribed = Cell::new(false);
    let marked = Cell::new(false);
    add_picker_observer(false, |_| subscribed.set(true), || marked.set(true));
    assert!(subscribed.get());
    assert!(marked.get());
}

#[test]
fn unit_topic_verbatim() {
    // P3: the VERBATIM topic "selector-picker-picked" reaches the
    // addObserver seam (hyphenated — the SAME topic the remove
    // mirror carries).
    let topic = std::cell::RefCell::new(String::new());
    add_picker_observer(false, |t| *topic.borrow_mut() = t.to_string(), || ());
    assert_eq!(*topic.borrow(), "selector-picker-picked");
}

#[test]
fn unit_order_subscribe_before_mark() {
    // The order witness: at mark time the subscribe leg already
    // landed (the flag write FOLLOWS the subscription).
    let subscribed = Cell::new(false);
    let mark_at = Cell::new(-1);
    add_picker_observer(
        false,
        |_| subscribed.set(true),
        || mark_at.set(if subscribed.get() { 0 } else { 1 }),
    );
    assert_eq!(mark_at.get(), 0);
}

#[test]
fn unit_each_seam_exactly_once_when_admitted() {
    // One admitted call — one subscribe + one mark (no
    // duplication).
    let calls = Cell::new(0);
    add_picker_observer(
        false,
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_idempotence_witness_state_flip() {
    // The guard models the flag transition: after an admitted add
    // the NEXT call (added=true — the flag the port just asked the
    // host to set) is silent (the witness of the state machine).
    let first_calls = Cell::new(0);
    add_picker_observer(
        false,
        |_| first_calls.set(first_calls.get() + 1),
        || first_calls.set(first_calls.get() + 1),
    );
    assert_eq!(first_calls.get(), 2);
    let second_calls = Cell::new(0);
    add_picker_observer(
        true,
        |_| second_calls.set(second_calls.get() + 1),
        || second_calls.set(second_calls.get() + 1),
    );
    assert_eq!(second_calls.get(), 0);
}

#[test]
fn unit_security_no_panic() {
    // Security pin: the port is pure guard orchestration (the
    // observer subject `this` is host-resolved) — no panic surface.
    add_picker_observer(false, |_| (), || ());
    add_picker_observer(true, |_| (), || ());
    // no panic — the port carries no input-dependent logic beyond
    // the guard.
}

#[test]
fn family_pair_mirror_remove_shape() {
    // Family pin (Q0479 — remove_picker_observer): the MIRROR —
    // remove runs on added=TRUE (the opposite guard); add on
    // added=FALSE (witness: the same input yields the opposite
    // outcome on the shared flag + the SAME topic).
    let add_on_false = Cell::new(0);
    add_picker_observer(false, |_| add_on_false.set(add_on_false.get() + 1), || ());
    assert_eq!(add_on_false.get(), 1); // add(false) -> subscribe
    let remove_on_false = Cell::new(0);
    rewritten_rust::zen::boosts::remove_picker_observer(
        false,
        |_| remove_on_false.set(remove_on_false.get() + 1),
        || (),
    );
    assert_eq!(remove_on_false.get(), 0); // remove(false) -> SILENT
    let remove_on_true = Cell::new(0);
    rewritten_rust::zen::boosts::remove_picker_observer(
        true,
        |_| remove_on_true.set(remove_on_true.get() + 1),
        || (),
    );
    assert_eq!(remove_on_true.get(), 1); // remove(true) -> unsubscribe
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every guard value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let added = i % 2 == 0;
        let mut expect_sub = Cell::new(false);
        let mut expect_mark = Cell::new(false);
        ref_add(added, &mut expect_sub, &mut expect_mark);
        let actual_sub = Cell::new(false);
        let actual_mark = Cell::new(false);
        add_picker_observer(added, |_| actual_sub.set(true), || actual_mark.set(true));
        assert_eq!(actual_sub.get(), expect_sub.get(), "case {i}");
        assert_eq!(actual_mark.get(), expect_mark.get(), "case {i}");
    }
}
