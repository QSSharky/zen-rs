// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::on_close_pressed;

fn reference_dispatch(close_window: &Cell<usize>) {
    // Independent test reference for
    // `onClosePressed() { this.editorWindow.close(); }`
    // (ZenBoostsEditor.mjs:1573-1575, doc :1570-1572): one close-button
    // press = exactly one window-close dispatch.
    close_window.set(close_window.get() + 1);
}

#[test]
fn unit_closes_window_exactly_once() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    on_close_pressed(move || recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn edge_repeated_presses_are_independent() {
    // No hidden state, no dedup: every press dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    on_close_pressed(move || recorder.set(recorder.get() + 1));
    let recorder = Rc::clone(&calls);
    on_close_pressed(move || recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    on_close_pressed(move || recorder.set(recorder.get() + 1));

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn security_no_string_surface_no_window_no_ffm() {
    // The parameter is `impl FnOnce()` — caller-controlled code, not data:
    // `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /` are
    // not representable as inputs. The window object (host boundary) is
    // outside the modeled domain — the injected closure is a test counter;
    // no DOM, no FFI, no command execution, no panic.
    let touched = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&touched);
    on_close_pressed(move || recorder.set(true));
    assert!(touched.get());
}
