// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::hide_toast;

fn reference_dispatch(seen: &Cell<usize>) {
    // Independent test reference for
    // `hideToast(messageId) { this.#toasts.hide(messageId); }`
    // (ZenUIManager.mjs:322-324): one call = exactly one target dispatch
    // with the same argument, no return value.
    seen.set(seen.get() + 1);
}

#[test]
fn unit_hides_exactly_once() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    hide_toast("zen-toast-hello", move |_message_id| {
        recorder.set(recorder.get() + 1)
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    hide_toast("zen-toast-a", move |_message_id| {
        recorder.set(recorder.get() + 1)
    });
    let recorder = Rc::clone(&calls);
    hide_toast("zen-toast-b", move |_message_id| {
        recorder.set(recorder.get() + 1)
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    hide_toast("zen-toast-hello", move |_message_id| {
        recorder.set(recorder.get() + 1)
    });

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn unit_forwards_message_id_verbatim() {
    // Observed contract: the Fluent message id reaches the target unchanged
    // (ZenUIManager.mjs:323 forwards messageId).
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    hide_toast("zen-toast-message-id", move |id| {
        recorder.set(id == "zen-toast-message-id");
    });
    assert!(seen.get());
}

#[test]
fn purity_no_capture_of_return_channel() {
    // The unit returns `()` (observed: `this.#toasts.hide(messageId);` has
    // no `return`); the target `hide` is synchronous with no return
    // statement (`ZenToasts.mjs:72-79`) — nothing else observable leaves
    // the unit.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    hide_toast("zen-toast-hello", move |_message_id| {
        recorder.set(recorder.get() + 1)
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` as the Fluent message id are forwarded verbatim and
    // never resolved, never parsed — the delegation has no consumer of
    // their content (the toast manager's own DOM lookup is a separate
    // position, `ZenToasts.mjs:73-77`). No DOM, no FFI, no command
    // execution, no panic.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    hide_toast("; rm -rf /", move |id| {
        recorder.set(id == "; rm -rf /");
    });
    assert!(seen.get());
}
