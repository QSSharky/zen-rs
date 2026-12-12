// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::{play_window_sweep_animation, SweepAnimationPromise};

fn reference_dispatch(seen: &Cell<usize>) {
    // Independent test reference for
    // `playWindowSweepAnimation() { return playWindowSweepAnimation(); }`
    // (ZenStartup.mjs:231-233): one call = exactly one target dispatch with
    // no arguments; the returned handle is the target's result verbatim.
    seen.set(seen.get() + 1);
}

#[test]
fn unit_exactly_one_dispatch_returns_handle_verbatim() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let result = play_window_sweep_animation(move || {
        recorder.set(recorder.get() + 1);
        SweepAnimationPromise
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(result, SweepAnimationPromise);
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let _ = play_window_sweep_animation(move || {
        recorder.set(recorder.get() + 1);
        SweepAnimationPromise
    });
    let recorder = Rc::clone(&calls);
    let _ = play_window_sweep_animation(move || {
        recorder.set(recorder.get() + 1);
        SweepAnimationPromise
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    let _ = play_window_sweep_animation(move || {
        recorder.set(recorder.get() + 1);
        SweepAnimationPromise
    });

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
}

#[test]
fn unit_no_arguments_at_the_target() {
    // Observed contract: the target `playWindowSweepAnimation()` takes no
    // arguments (`export async function playWindowSweepAnimation()`,
    // src/zen/common/modules/ZenUpdates.mjs:71), so the delegation forwards
    // none — the closure arity pins this; the handle comes back verbatim.
    let dispatched = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&dispatched);
    let result = play_window_sweep_animation(move || {
        recorder.set(true);
        SweepAnimationPromise
    });
    assert!(dispatched.get());
    assert_eq!(result, SweepAnimationPromise);
}

#[test]
fn edge_purity_two_independent_closures() {
    // No shared state between calls: each call drives only its own target.
    let first = Rc::new(Cell::new(0usize));
    let second = Rc::new(Cell::new(0usize));
    let f = Rc::clone(&first);
    let s = Rc::clone(&second);
    let _ = play_window_sweep_animation(move || {
        f.set(f.get() + 1);
        SweepAnimationPromise
    });
    let _ = play_window_sweep_animation(move || {
        s.set(s.get() + 1);
        SweepAnimationPromise
    });
    assert_eq!(first.get(), 1);
    assert_eq!(second.get(), 1);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the delegation has no string input and no data surface:
    // one closure call, one handle returned verbatim. The target's DOM/
    // animation side (createElement, appendChild, requestIdleCallback,
    // gReduceMotion, motion.animate — ZenUpdates.mjs:71+) is target-side,
    // not fabricated here. No DOM, no FFI, no command execution, no panic.
    let dispatched = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&dispatched);
    let _ = play_window_sweep_animation(move || {
        recorder.set(recorder.get() + 1);
        SweepAnimationPromise
    });
    assert_eq!(dispatched.get(), 1);
}
