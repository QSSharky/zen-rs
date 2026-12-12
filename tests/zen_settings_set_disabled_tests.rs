// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::set_disabled;
use std::cell::Cell;

#[test]
fn unit_write_effect_forwards_the_value() {
    // Observed contract (`ZenSettingsGeneral.mjs:346-348`): the
    // closure forwards its argument to the `list.disabled` write
    // — the ported unit forwards the value to the injected effect
    // handle verbatim (the DOM write itself is host-side).
    let written = Cell::new(false);
    set_disabled(true, |value| written.set(value));
    assert!(written.get());
    let written2 = Cell::new(true);
    set_disabled(false, |value| written2.set(value));
    assert!(!written2.get());
}

#[test]
fn contract_pinned_three_observed_call_shapes() {
    // Pin the three observed call sites verbatim:
    // `:349` `setDisabled(true)` (initial lock),
    // `:357` `setDisabled(isLocked)` (inside `render`, where
    // `isLocked` `:343-345` is `bool || bool`),
    // `:361` `setDisabled(true)` (inside the `command` listener).
    let state = Cell::new(false);
    set_disabled(true, |v| state.set(v));
    assert!(state.get()); // :349 shape
    let locked = false || true; // isLocked witness (:343-345)
    set_disabled(locked, |v| state.set(v));
    assert!(state.get()); // :357 shape
    let unlocked = false || false;
    set_disabled(unlocked, |v| state.set(v));
    assert!(!state.get()); // :357 shape, unlocked branch
    set_disabled(true, |v| state.set(v));
    assert!(state.get()); // :361 shape
}

#[test]
fn edge_case_bool_boundary_and_coercion_quirk() {
    // Edge: the Rust boundary is `bool` — exact. The original
    // write `list.disabled = disabled` applies IDL boolean
    // coercion at assignment; every observed call site passes a
    // boolean expression, so the coercion is unobservable
    // (recorded quirk, not fabricated). Witness: both boundary
    // values forward verbatim, and the closure receives exactly
    // what the caller passed (no re-coercion possible).
    let seen_true = Cell::new(false);
    set_disabled(true, |v| seen_true.set(v));
    assert!(seen_true.get());
    let seen_false = Cell::new(true);
    set_disabled(false, |v| seen_false.set(v));
    assert!(!seen_false.get());
    // The handle receives the value unchanged:
    let captured = Cell::new(false);
    set_disabled(true, |v| captured.set(v));
    assert!(captured.get());
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: the unit is a pure
    // forward — repeated calls with the same value yield the same
    // effect, and each call invokes the handle exactly once.
    let total = Cell::new(0u32);
    for _ in 0..5 {
        let per_call = Cell::new(0u32);
        set_disabled(true, |_| per_call.set(per_call.get() + 1));
        assert_eq!(per_call.get(), 1); // exactly once per invocation
        total.set(total.get() + 1);
    }
    assert_eq!(total.get(), 5);
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // `#initUpdates` flow — initial `setDisabled(true)` (`:349`),
    // then `render` ends with `setDisabled(isLocked)` (`:357`),
    // and the `command` listener starts with `setDisabled(true)`
    // (`:361`) before the async write. Model the sequence and pin
    // the observed final states.
    let disabled = Cell::new(false);
    set_disabled(true, |v| disabled.set(v)); // :349 initial lock
    assert!(disabled.get());
    let is_locked = true || false; // UpdateUtils locked
    set_disabled(is_locked, |v| disabled.set(v)); // :357 render tail
    assert!(disabled.get());
    set_disabled(true, |v| disabled.set(v)); // :361 command listener head
    assert!(disabled.get());
    set_disabled(false, |v| disabled.set(v)); // render after unlock
    assert!(!disabled.get());
}

#[test]
fn family_pin_singleton_closure_and_handle_shape() {
    // Family pin: `setDisabled` has no siblings — it is a
    // single-use local closure (observed: defined once at `:346`,
    // consumed at `:349`/`:357`/`:361`, no other definitions in
    // the file). Handle shape pin: exactly one call per
    // invocation, argument forwarded unchanged. Contrast with the
    // two-handle injection precedent (`mods_update.rs`
    // `trigger_build_update_without_rebuild`: flag set + dispatch)
    // — the shape differs because the original body has one write.
    let arg = Cell::new(false);
    let count = Cell::new(0u32);
    set_disabled(true, |v| {
        arg.set(v);
        count.set(count.get() + 1);
    });
    assert!(arg.get());
    assert_eq!(count.get(), 1);
    set_disabled(false, |v| {
        arg.set(v);
        count.set(count.get() + 1);
    });
    assert!(!arg.get());
    assert_eq!(count.get(), 2);
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: the unit is total over the bool domain — 10 000
    // alternating invocations with fresh handles, effect counted,
    // no panic; a handle that ignores its argument cannot corrupt
    // the unit (the value is forwarded, not interpreted).
    let count = Cell::new(0u32);
    for i in 0..10_000 {
        set_disabled(i % 2 == 0, |v| {
            let _ = v; // ignored on purpose
            count.set(count.get() + 1);
        });
    }
    assert_eq!(count.get(), 10_000);
    // Alternating values still forward verbatim:
    let last = Cell::new(false);
    for i in 0..100 {
        set_disabled(i % 2 == 0, |v| last.set(v));
        assert_eq!(last.get(), i % 2 == 0);
    }
}
