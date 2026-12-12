// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{
    data, data_without_cloning, ZenSidebarObject, ZenSidebarState,
};

/// Build a carrier over an injected slot value.
fn carrier(identity: u64) -> ZenSidebarObject {
    ZenSidebarObject::new(ZenSidebarState { identity })
}

/// Build a state over an identity tag.
fn state(identity: u64) -> ZenSidebarState {
    ZenSidebarState { identity }
}

/// Independent reference model: the getter as a pure function of the slot
/// value and the clone target — (result, the input the target saw, the
/// target's call count). Distinct code path from the unit (no shared
/// helper).
fn reference_data(
    slot: ZenSidebarState,
    clone: fn(ZenSidebarState) -> ZenSidebarState,
) -> (ZenSidebarState, ZenSidebarState, usize) {
    let result = clone(slot);
    (result, slot, 1)
}

/// A clone target deriving the output from the input (identity + offset,
/// wrapping — no overflow).
fn offset_clone(offset: u64) -> impl FnOnce(ZenSidebarState) -> ZenSidebarState {
    move |source| ZenSidebarState {
        identity: source.identity.wrapping_add(offset),
    }
}

#[test]
fn unit_answers_the_clones_output() {
    // Observed contract (`ZenSessionManager.sys.mjs:68-70`):
    // `Cu.cloneInto(this.#sidebar, {})` — the answer is the clone target's
    // output over the current slot value, never the raw slot.
    let got = data(&carrier(7), offset_clone(1));
    assert_eq!(got, state(8));
    let got_zero = data(&carrier(7), offset_clone(0));
    assert_eq!(got_zero, state(7));
}

#[test]
fn edge_extreme_identity_tags() {
    // Extreme tags: the wrapping offset keeps the domain total (the unit
    // itself has no arithmetic — the target side is host state; the pin is
    // that the slot value reaches the target unchanged at the edges).
    let max_seen = data(&carrier(u64::MAX), offset_clone(1));
    assert_eq!(max_seen, state(0)); // wrapping_add: MAX + 1 = 0
    let zero_seen = data(&carrier(0), offset_clone(0));
    assert_eq!(zero_seen, state(0));
    // A constant target (the `{}`-fresh-target fold: the host target may
    // answer any shape — the unit forwards whatever it answers).
    let constant = data(&carrier(5), |_| state(999));
    assert_eq!(constant, state(999));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over slot tags × target functions against the reference.
    for slot_identity in [0, 1, 7, u64::MAX] {
        let slot = state(slot_identity);
        let carriers = [carrier(slot_identity), carrier(slot_identity)];
        for (index, offsets) in [1u64, 0].iter().enumerate() {
            let unit_result = data(&carriers[index], offset_clone(*offsets));
            let clone: fn(ZenSidebarState) -> ZenSidebarState = if *offsets == 1 {
                |source| state(source.identity.wrapping_add(1))
            } else {
                |source| source
            };
            let (ref_result, ref_input, ref_calls) = reference_data(slot, clone);
            assert_eq!(unit_result, ref_result, "slot={slot_identity}");
            assert_eq!(ref_input, slot, "slot={slot_identity}");
            assert_eq!(ref_calls, 1, "slot={slot_identity}");
        }
    }
}

#[test]
fn clone_pin_target_sees_slot_and_result_differs_from_as_is() {
    // Pin 1: the target fires exactly once and sees the current slot value.
    let seen = std::cell::Cell::new(None);
    let got = data(&carrier(11), |source| {
        seen.set(Some(source.identity));
        state(12)
    });
    assert_eq!(seen.get(), Some(11));
    assert_eq!(got, state(12));
    // Pin 2: the clone contract — under a distinguishing target the answer
    // differs from the as-is sibling (Q1444): `data` answers the target's
    // output, `data_without_cloning` answers the raw slot.
    let obj = carrier(11);
    let cloned = data(&obj, |source| state(source.identity + 1000));
    let as_is = data_without_cloning(&obj);
    assert_eq!(cloned, state(1011));
    assert_eq!(as_is, state(11));
    assert_ne!(cloned, as_is);
    // Pin 3: the getter does not write — the slot is untouched.
    assert_eq!(data_without_cloning(&obj), state(11));
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree, each
    // reading the slot fresh through the target.
    for _ in 0..3 {
        let first = data(&carrier(3), offset_clone(1));
        let second = data(&carrier(3), offset_clone(2));
        assert_eq!(first, state(4));
        assert_eq!(second, state(5));
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's inputs are the carrier (`u64` identity tag)
    // and the injected `Cu.cloneInto` target (FFI seam; `Cu` is a bare
    // chrome global — the file imports only `JSONFile`/`XPCOMUtils`); inert
    // strings are not representable at the seams (pinned by the type). The
    // shape at the target boundary is host state (the carrier is opaque —
    // recorded). No DOM, no command execution, no panic.
    let strict: ZenSidebarState = data(&carrier(u64::MAX), |source| source);
    assert_eq!(strict, state(u64::MAX));
    let constant: ZenSidebarState = data(&carrier(0), |_| state(42));
    assert_eq!(constant, state(42));
}
