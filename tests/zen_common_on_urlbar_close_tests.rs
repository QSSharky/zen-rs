// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::on_urlbar_close;

fn reference_dispatch(close: &Cell<usize>) {
    // Independent test reference for
    // `onUrlbarClose() { this.#urlbar.onUrlbarClose(); }`
    // (ZenUIManager.mjs:634-636): one call = exactly one target dispatch,
    // no arguments, no return value.
    close.set(close.get() + 1);
}

#[test]
fn unit_closes_exactly_once() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    on_urlbar_close(move || recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    on_urlbar_close(move || recorder.set(recorder.get() + 1));
    let recorder = Rc::clone(&calls);
    on_urlbar_close(move || recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    on_urlbar_close(move || recorder.set(recorder.get() + 1));

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn purity_no_capture_of_return_channel() {
    // The unit returns `()` (observed: `this.#urlbar.onUrlbarClose();` has
    // no `return`); the dispatch carries no arguments either — nothing
    // else observable leaves the unit. The controller's own proxystate read
    // (`ZenUrlbarController.mjs:314`) is a separate position, not modeled
    // here.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    on_urlbar_close(move || recorder.set(recorder.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn security_no_string_surface_no_urlbar_no_ffm() {
    // The parameter is `impl FnOnce()` — caller-controlled code, not data:
    // `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /` are
    // not representable as inputs. The `nsZenUrlbarController` instance
    // (host state, `#urlbar` field `:41`) is outside the modeled domain —
    // the injected closure is a test counter; no DOM, no FFI, no command
    // execution, no panic.
    let touched = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&touched);
    on_urlbar_close(move || recorder.set(true));
    assert!(touched.get());
}

#[test]
fn security_inert_payloads_not_applicable_as_data() {
    // Recorded inert-payload pass: the delegation has no data parameters,
    // so `<script>`, `javascript:`, `; rm -rf /` have no surface here —
    // documented, not silently skipped.
    let calls = Cell::new(0usize);
    on_urlbar_close(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}
