// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#removePickerObserver()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/boosts/ZenBoostsEditor.mjs:674` (Q0479 — size 7):
// `if (!this.#pickerObserverAdded) { return; }
// Services.obs.removeObserver(this, "selector-picker-picked");
// this.#pickerObserverAdded = false;` — the EXACT MIRROR guard of
// add_picker_observer. Citation: ZenBoostsEditor.mjs:674 — the
// queue row Q0479 (own line, exact, no range). Pins from probe
// b207_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::remove_picker_observer;
use std::cell::Cell;

/// The IN-TEST reference — an independent mirror-guard model.
fn ref_remove(added: bool, unsubscribed: &mut Cell<bool>, marked: &mut Cell<bool>) {
    // JS: if (!this.#pickerObserverAdded) { return; }
    if !added {
        return;
    }
    // JS: Services.obs.removeObserver(this, "selector-picker-picked");
    unsubscribed.set(true);
    // JS: this.#pickerObserverAdded = false;
    marked.set(true);
}

#[test]
fn unit_guard_not_added_silent() {
    // P4 witness: the observer NEVER added (added=false) — the
    // mirror guard holds; NEITHER leg runs (no spurious removal).
    let calls = Cell::new(0);
    let marked = Cell::new(false);
    remove_picker_observer(false, |_| calls.set(calls.get() + 1), || marked.set(true));
    assert_eq!(calls.get(), 0);
    assert!(!marked.get());
}

#[test]
fn unit_guard_added_unsubscribes_and_marks() {
    // P4: the observer IS added (added=true) — the mirror guard
    // admits BOTH legs (unsubscribe + flag write).
    let unsubscribed = Cell::new(false);
    let marked = Cell::new(false);
    remove_picker_observer(true, |_| unsubscribed.set(true), || marked.set(true));
    assert!(unsubscribed.get());
    assert!(marked.get());
}

#[test]
fn unit_topic_verbatim_same_as_add() {
    // P4: the VERBATIM topic "selector-picker-picked" reaches the
    // removeObserver seam — the SAME literal the add mirror
    // subscribes with (no topic drift).
    let topic = std::cell::RefCell::new(String::new());
    remove_picker_observer(true, |t| *topic.borrow_mut() = t.to_string(), || ());
    assert_eq!(*topic.borrow(), "selector-picker-picked");
}

#[test]
fn unit_order_unsubscribe_before_mark() {
    // The order witness: at mark time the unsubscribe leg already
    // landed (the flag write FOLLOWS the unsubscription).
    let unsubscribed = Cell::new(false);
    let mark_at = Cell::new(-1);
    remove_picker_observer(
        true,
        |_| unsubscribed.set(true),
        || mark_at.set(if unsubscribed.get() { 0 } else { 1 }),
    );
    assert_eq!(mark_at.get(), 0);
}

#[test]
fn unit_each_seam_exactly_once_when_admitted() {
    // One admitted call — one unsubscribe + one mark (no
    // duplication).
    let calls = Cell::new(0);
    remove_picker_observer(
        true,
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_security_no_panic() {
    // Security pin: the port is pure guard orchestration (the
    // observer subject `this` is host-resolved) — no panic surface.
    remove_picker_observer(true, |_| (), || ());
    remove_picker_observer(false, |_| (), || ());
    // no panic — the port carries no input-dependent logic beyond
    // the guard.
}

#[test]
fn family_pair_mirror_add_shape() {
    // Family pin (Q0478 — add_picker_observer): the MIRROR — add
    // runs on added=FALSE (the opposite guard); remove on
    // added=TRUE (witness: the same input yields the opposite
    // outcome on the shared flag).
    let remove_on_true = Cell::new(0);
    remove_picker_observer(
        true,
        |_| remove_on_true.set(remove_on_true.get() + 1),
        || (),
    );
    assert_eq!(remove_on_true.get(), 1); // remove(true) -> unsubscribe
    let add_on_true = Cell::new(0);
    rewritten_rust::zen::boosts::add_picker_observer(
        true,
        |_| add_on_true.set(add_on_true.get() + 1),
        || (),
    );
    assert_eq!(add_on_true.get(), 0); // add(true) -> SILENT
    let add_on_false = Cell::new(0);
    rewritten_rust::zen::boosts::add_picker_observer(
        false,
        |_| add_on_false.set(add_on_false.get() + 1),
        || (),
    );
    assert_eq!(add_on_false.get(), 1); // add(false) -> subscribe
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every guard value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let added = i % 2 == 0;
        let mut expect_unsub = Cell::new(false);
        let mut expect_mark = Cell::new(false);
        ref_remove(added, &mut expect_unsub, &mut expect_mark);
        let actual_unsub = Cell::new(false);
        let actual_mark = Cell::new(false);
        remove_picker_observer(added, |_| actual_unsub.set(true), || actual_mark.set(true));
        assert_eq!(actual_unsub.get(), expect_unsub.get(), "case {i}");
        assert_eq!(actual_mark.get(), expect_mark.get(), "case {i}");
    }
}
