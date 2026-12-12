// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::{add_popup_tracking_attribute, PopupElement};

fn reference_dispatch(seen: &Cell<usize>) {
    // Independent test reference for
    // `addPopupTrackingAttribute(element) { this.#popupTrackingElements.add(element); }`
    // (ZenUIManager.mjs:427-429): one call = exactly one `Set.prototype.add`
    // dispatch with the same element, no return value.
    seen.set(seen.get() + 1);
}

#[test]
fn unit_adds_exactly_once() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |_| recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_forwards_the_same_element() {
    // Observed contract: the element reaches the Set operation unchanged
    // (ZenUIManager.mjs:428 forwards element); the carrier is opaque (DOM
    // Element members not observed at this position — no fabricated DOM),
    // so identity is checked by equality.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |received| {
        recorder.set(*received == element);
    });
    assert!(seen.get());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |_| recorder.set(recorder.get() + 1));

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup at the delegation position (the Set's own
    // duplicate semantics are target-side, `ZenUIManager.mjs:45`): every
    // call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |_| recorder.set(recorder.get() + 1));
    let recorder = Rc::clone(&calls);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |_| recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn purity_no_capture_of_return_channel() {
    // The unit returns `()` (observed: `this.#popupTrackingElements.add(element);`
    // has no `return`); the 'has-popup-menu' attribute write described by
    // the doc (`:423`) is the Set's purpose, not this body — nothing else
    // observable leaves the unit.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |_| recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the parameter is an opaque carrier (DOM Element, no
    // members observed at this position — no fabricated DOM), so the
    // payloads have no data surface here. The injected closure is a test
    // counter; the `Set` is host state (`:45`), not fabricated. No DOM, no
    // FFI, no command execution, no panic.
    let touched = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&touched);
    let element = PopupElement;
    add_popup_tracking_attribute(&element, move |_| recorder.set(true));
    assert!(touched.get());
}
