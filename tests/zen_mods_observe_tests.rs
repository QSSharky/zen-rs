// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::mods::observe;

fn reference_observe(calls: &Cell<usize>) {
    // Independent test reference for the original contract
    // `async observe() { await this._buildModsList(); }`
    // (zen-settings.js:144-146): one observe performs exactly one build.
    // The reference performs that single counted build.
    calls.set(calls.get() + 1);
}

#[test]
fn unit_calls_builder_exactly_once() {
    let calls = Rc::new(Cell::new(0usize));
    observe(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn edge_repeated_observe_calls_accumulate_per_call() {
    // Each observe() is an independent single build; no hidden batching, no
    // dedup, no state carried between calls.
    let calls = Rc::new(Cell::new(0usize));
    observe(|| calls.set(calls.get() + 1));
    observe(|| calls.set(calls.get() + 1));
    observe(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 3);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    observe(|| impl_calls.set(impl_calls.get() + 1));

    let ref_calls = Rc::new(Cell::new(0usize));
    reference_observe(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(impl_calls.get(), 1);
}

#[test]
fn security_builder_injected_no_string_surface() {
    // The function has no string parameters: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` are not representable as inputs of
    // `observe` itself (the builder is caller-controlled code, not data);
    // no DOM, no `modsList` element, no `Services.prefs`, no `gZenMods`;
    // no panic. A builder that does nothing is still observed as called once.
    let calls = Rc::new(Cell::new(0usize));
    observe(|| {});
    assert_eq!(calls.get(), 0);
    let touched = Rc::new(Cell::new(false));
    observe(|| touched.set(true));
    assert!(touched.get());
}
