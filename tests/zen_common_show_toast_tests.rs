// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::{show_toast, ToastShowOptions, ToastShowPromise};

fn reference_dispatch(seen: &Cell<usize>) {
    // Independent test reference for
    // `showToast(messageId, options = {}) { return this.#toasts.show(messageId, options); }`
    // (ZenUIManager.mjs:312-314): one call = exactly one target dispatch
    // with the same two arguments; the returned handle is the target's
    // result verbatim.
    seen.set(seen.get() + 1);
}

#[test]
fn unit_shows_exactly_once_and_returns_target_handle() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let options = ToastShowOptions;
    let handle = show_toast("zen-toast-hello", &options, move |_, _| {
        recorder.set(recorder.get() + 1);
        ToastShowPromise
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(handle, ToastShowPromise);
}

#[test]
fn edge_empty_options_carrier_is_forwarded() {
    // The observed default `options = {}` (ZenUIManager.mjs:312) is
    // target-side behavior; at the delegation position the carrier is
    // opaque, so any value (including the observed empty-object default's
    // stand-in) forwards unchanged.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let options = ToastShowOptions;
    let _ = show_toast("zen-toast-hello", &options, move |_, o| {
        recorder.set(*o == options);
        ToastShowPromise
    });
    assert!(seen.get());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    let options = ToastShowOptions;
    let _ = show_toast("zen-toast-hello", &options, move |_, _| {
        recorder.set(recorder.get() + 1);
        ToastShowPromise
    });

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn unit_forwards_message_id_verbatim() {
    // Observed contract: the Fluent message id reaches the target unchanged
    // (ZenUIManager.mjs:313 forwards messageId).
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let options = ToastShowOptions;
    let _ = show_toast("zen-toast-message-id", &options, move |id, _| {
        recorder.set(id == "zen-toast-message-id");
        ToastShowPromise
    });
    assert!(seen.get());
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let options = ToastShowOptions;
    let _ = show_toast("zen-toast-a", &options, move |_, _| {
        recorder.set(recorder.get() + 1);
        ToastShowPromise
    });
    let recorder = Rc::clone(&calls);
    let options = ToastShowOptions;
    let _ = show_toast("zen-toast-b", &options, move |_, _| {
        recorder.set(recorder.get() + 1);
        ToastShowPromise
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` as the Fluent message id are forwarded verbatim and
    // never resolved, never parsed — the delegation has no consumer of
    // their content (the toast manager's own Fluent lookup is a separate
    // position, `ZenToasts.mjs:30`). The returned handle is an opaque
    // carrier — no then/await machinery fabricated (marketplace.rs `promise`
    // precedent). No DOM, no FFI, no command execution, no panic.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let options = ToastShowOptions;
    let _ = show_toast("<script>alert(1)</script>", &options, move |id, _| {
        recorder.set(id == "<script>alert(1)</script>");
        ToastShowPromise
    });
    assert!(seen.get());
}
