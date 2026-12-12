// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::{matches_close_token, CloseToken, UrlbarClosedEvent};

fn reference_dispatch(seen: &Cell<usize>) {
    // Independent test reference for
    // `matchesCloseToken(closeToken, event) { return
    //   this.#urlbar.matchesCloseToken(closeToken, event); }`
    // (ZenUIManager.mjs:618-620): one call = exactly one target dispatch
    // with the same two arguments; the returned bool is the target's result
    // verbatim.
    seen.set(seen.get() + 1);
}

#[test]
fn unit_matches_exactly_once_and_returns_target_result() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let result = matches_close_token(&close_token, &event, move |_, _| {
        recorder.set(recorder.get() + 1);
        true
    });
    assert_eq!(calls.get(), 1);
    assert!(result);
}

#[test]
fn edge_false_result_is_returned_verbatim() {
    // The target's `false` result (controller `@returns {boolean}`,
    // ZenUrlbarController.mjs:173) flows through unchanged.
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let result = matches_close_token(&close_token, &event, |_, _| false);
    assert!(!result);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let result = matches_close_token(&close_token, &event, move |_, _| {
        recorder.set(recorder.get() + 1);
        true
    });

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
    assert!(result);
}

#[test]
fn unit_forwards_both_arguments_verbatim() {
    // Observed contract: closeToken and event reach the target unchanged
    // (ZenUIManager.mjs:619 forwards both); both carriers are opaque (no
    // members observed at this position), so identity is checked by equality.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let _ = matches_close_token(&close_token, &event, move |c, e| {
        recorder.set(*c == close_token && *e == event);
        true
    });
    assert!(seen.get());
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let _ = matches_close_token(&close_token, &event, move |_, _| {
        recorder.set(recorder.get() + 1);
        true
    });
    let recorder = Rc::clone(&calls);
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let _ = matches_close_token(&close_token, &event, move |_, _| {
        recorder.set(recorder.get() + 1);
        true
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — both parameters are opaque carriers (closeToken:
    // object, event: CustomEvent — no members observed at this position,
    // no fabricated DOM), so the payloads have no data surface here. The
    // injected closure is a test counter; the controller's own token
    // matching (`ZenUrlbarController.mjs:175`, separate position Q2106) is
    // outside the modeled domain. No DOM, no FFI, no command execution, no
    // panic.
    let touched = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&touched);
    let close_token = CloseToken;
    let event = UrlbarClosedEvent;
    let _ = matches_close_token(&close_token, &event, move |_, _| {
        recorder.set(true);
        true
    });
    assert!(touched.get());
}
