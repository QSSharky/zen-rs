// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{data_without_cloning, ZenSidebarObject, ZenSidebarState};

fn object(identity: u64) -> ZenSidebarObject {
    ZenSidebarObject::new(ZenSidebarState { identity })
}

/// Independent reference for the as-is contract: destructure the injected
/// slot value and answer over its full identity domain (the getter returns
/// the `#sidebar` slot contents as-is — `ZenSessionManager.sys.mjs:72-74`).
fn reference_data_without_cloning(state: ZenSidebarState) -> ZenSidebarState {
    let ZenSidebarState { identity } = state;
    ZenSidebarState { identity }
}

#[test]
fn unit_answers_the_slot_contents_as_is() {
    // Observed contract (`:72-74`): `return this.#sidebar;` — the slot
    // value answers unchanged (no clone; the sibling `data` getter `:68-70`
    // clones via `Cu.cloneInto` — a separate position).
    assert_eq!(
        data_without_cloning(&object(42)),
        ZenSidebarState { identity: 42 }
    );
}

#[test]
fn edge_extreme_identity_tags() {
    // The stored object's identity domain is unobserved at this position
    // (the shape of the session state is opaque); the as-is contract holds
    // for every tag, including the extremes.
    for identity in [0u64, 1, u64::MAX / 2, u64::MAX] {
        assert_eq!(
            data_without_cloning(&object(identity)),
            ZenSidebarState { identity },
            "identity={identity}"
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of slot identities through the destructure reference.
    for identity in [0u64, 7, 42, u64::MAX] {
        let state = ZenSidebarState { identity };
        assert_eq!(
            data_without_cloning(&object(identity)),
            reference_data_without_cloning(state),
            "identity={identity}"
        );
    }
}

#[test]
fn as_is_pin_not_a_constant_and_untouched_receiver() {
    // Not-a-constant pin: distinct tags answer distinctly (the getter is a
    // real member read, not a fixed value).
    let low = data_without_cloning(&object(0));
    let high = data_without_cloning(&object(u64::MAX));
    assert_ne!(low, high);
    // As-is pin: repeated reads answer the same slot value, and the
    // carrier is untouched by the read (immutable receiver).
    let carrier = object(99);
    let first = data_without_cloning(&carrier);
    let second = data_without_cloning(&carrier);
    assert_eq!(first, second);
    assert_eq!(first, ZenSidebarState { identity: 99 });
}

#[test]
fn purity_repeated_reads_are_stable() {
    // No hidden state: repeated reads over the same and distinct carriers
    // agree.
    for _ in 0..3 {
        assert_eq!(
            data_without_cloning(&object(5)),
            ZenSidebarState { identity: 5 }
        );
    }
    assert_ne!(
        data_without_cloning(&object(0)),
        data_without_cloning(&object(u64::MAX))
    );
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque slot value (a u64 identity
    // tag; inert strings are not representable, pinned by the type); the
    // getter reads no DOM, no FFI, no command execution, no panic. The
    // strict-tag pin: the typed binding fixes the carrier type and the
    // assertion the value.
    let strict: ZenSidebarState = data_without_cloning(&object(u64::MAX));
    assert_eq!(strict.identity, u64::MAX);
    let strict_low: ZenSidebarState = data_without_cloning(&object(0));
    assert_eq!(strict_low.identity, 0);
}
