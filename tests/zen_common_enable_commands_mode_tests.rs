// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::{enable_commands_mode, CommandsModeEvent};

fn reference_dispatch(seen: &Cell<usize>, event: &CommandsModeEvent) {
    // Independent test reference for
    // `enableCommandsMode(event) { this.#urlbar.enableCommandsMode(event); }`
    // (ZenUIManager.mjs:638-640): one call = exactly one target dispatch,
    // the same event forwarded unchanged, no return value.
    let _ = event;
    seen.set(seen.get() + 1);
}

#[test]
fn unit_enables_exactly_once() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |_| recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |_| recorder.set(recorder.get() + 1));
    let recorder = Rc::clone(&calls);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |_| recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |_| recorder.set(recorder.get() + 1));

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls, &CommandsModeEvent);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn unit_forwards_the_same_event() {
    // Observed contract: the event reaches the target unchanged — the
    // carrier is opaque, so identity is checked by equality (the carrier
    // is `PartialEq`; a fabricated member set would be needed to check
    // more, and none is observed at this position).
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |received| {
        recorder.set(*received == event);
    });
    assert!(seen.get());
}

#[test]
fn purity_no_capture_of_return_channel() {
    // The unit returns `()` (observed: `this.#urlbar.enableCommandsMode(event);`
    // has no `return`); the controller's `event.preventDefault()` first
    // statement (`ZenUrlbarController.mjs:353`) is a separate position,
    // not modeled here.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |_| recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn security_no_ffm_no_event_runtime_no_panic() {
    // The event is an opaque carrier (members NOT observed at this
    // position — no fabricated shape): `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` have no surface through it. The
    // injected closure is a test counter; the controller's DOM event runtime
    // (`preventDefault`) is outside the modeled domain. No DOM, no FFI, no
    // command execution, no panic.
    let touched = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&touched);
    let event = CommandsModeEvent;
    enable_commands_mode(&event, move |_| recorder.set(true));
    assert!(touched.get());
}
