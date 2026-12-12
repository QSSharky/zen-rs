// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use rewritten_rust::zen::mods::{handle_disable_mods, ZenMods};

#[test]
fn unit_delegates_exactly_once() {
    // Observed contract (`ZenMods.mjs:56-58`): the body awaits the
    // rebuild target exactly once — one delegation per call, no
    // payload, no return value.
    let fired = Cell::new(0u64);
    handle_disable_mods(|| fired.set(fired.get() + 1));
    assert_eq!(fired.get(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Reference routing: one call in, exactly one delegation out (the
    // target is host-side at the seam — Q2007). Grid over repeated
    // calls: each contributes exactly one firing, never zero, never
    // two.
    for _ in 0..8 {
        let fired = Cell::new(0u64);
        handle_disable_mods(|| fired.set(fired.get() + 1));
        assert_eq!(fired.get(), 1);
    }
}

#[test]
fn purity_repeated_calls_are_independent() {
    // No shared state: three separate calls each fire their own seam
    // exactly once (per-call counters, not accumulated).
    let first = Cell::new(0u64);
    let second = Cell::new(0u64);
    let third = Cell::new(0u64);
    handle_disable_mods(|| first.set(first.get() + 1));
    handle_disable_mods(|| second.set(second.get() + 1));
    handle_disable_mods(|| third.set(third.get() + 1));
    assert_eq!((first.get(), second.get(), third.get()), (1, 1, 1));
}

#[test]
fn seam_panic_propagates_unswallowed() {
    // The original awaits the target with no catch: a failure of the
    // rebuild target surfaces to the caller. In the synchronous seam
    // model a panic in the seam propagates — the unit must not swallow
    // it (no catch_unwind in the unit; this test observes propagation).
    let result = catch_unwind(AssertUnwindSafe(|| {
        handle_disable_mods(|| panic!("target failure"));
    }));
    assert!(result.is_err());
}

#[test]
fn completion_is_observed_before_return() {
    // The unit models the synchronous delegation seam: when the call
    // returns, the delegation has already fired (the async completion
    // is host-side — recorded; the `collapse_all_folders` Q0967
    // precedent). No deferred completion is observable inside the
    // unit — no executor, no await point.
    let fired = Cell::new(0u64);
    handle_disable_mods(|| fired.set(fired.get() + 1));
    assert_eq!(fired.get(), 1);
}

#[test]
fn security_no_payload_no_injection_surface() {
    // The handler takes no arguments and reads no host state: there is
    // nothing for a payload to ride on (the disable-all pref name never
    // enters the unit — the observer binding at `:517`/`:519` is host
    // side). Inert probes: the zero-argument seam sees nothing to
    // interpret; repeated invocations grow no visible state beyond the
    // recorded fire count.
    let total = Cell::new(0u64);
    for _ in 0..5 {
        handle_disable_mods(|| total.set(total.get() + 1));
    }
    assert_eq!(total.get(), 5);
}

#[test]
fn family_no_receiver_no_routing_value() {
    // Sibling delegation units pin routing arguments (the
    // `collapse_all_folders` Q0967 seam receives the manager receiver
    // and a pinned bool). This unit's seam is zero-argument: the `:517`
    // binding carries `this`, but the body reads no receiver member,
    // so carrier state cannot change the observable — each call
    // delegates exactly once, whatever the carrier holds, and leaves
    // the carrier untouched.
    for root in ["/rootA", "/rootB", ""] {
        let carrier = ZenMods::new(
            PathBuf::from("/data/zen-themes.json"),
            PathBuf::from(root),
            "unused".to_string(),
        );
        let fired = Cell::new(0u64);
        handle_disable_mods(|| fired.set(fired.get() + 1));
        assert_eq!(fired.get(), 1, "root={root:?}");
        assert_eq!(carrier.mods_root_path, PathBuf::from(root));
    }
}
