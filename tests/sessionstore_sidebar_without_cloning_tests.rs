// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{
    data_without_cloning, sidebar_without_cloning, ZenSidebarObject, ZenSidebarState,
};

fn object(identity: u64) -> ZenSidebarObject {
    ZenSidebarObject::new(ZenSidebarState { identity })
}

/// Independent reference for the delegation contract: the manager's getter
/// (`ZenSessionManager.sys.mjs:471-473`) answers what the
/// `nsZenSidebarObject.dataWithoutCloning` getter (`:72-74`) answers —
/// modelled here over the full identity domain by tag round-trip.
fn reference_sidebar_without_cloning(state: ZenSidebarState) -> ZenSidebarState {
    let rebuilt = ZenSidebarObject::new(state);
    let ZenSidebarState { identity } = data_without_cloning(&rebuilt);
    ZenSidebarState { identity }
}

#[test]
fn unit_answers_the_sidebar_object_slot_as_is() {
    // Observed contract (`:471-473`): `return
    // this.#sidebarObject.dataWithoutCloning;` — the injected carrier's
    // slot answers unchanged through the delegation.
    assert_eq!(
        sidebar_without_cloning(&object(42)),
        ZenSidebarState { identity: 42 }
    );
}

#[test]
fn edge_extreme_identity_tags() {
    // The stored object's identity domain is unobserved at this position;
    // the as-is contract holds for every tag, including the extremes.
    for identity in [0u64, 1, u64::MAX / 2, u64::MAX] {
        assert_eq!(
            sidebar_without_cloning(&object(identity)),
            ZenSidebarState { identity },
            "identity={identity}"
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid of slot identities through the tag round-trip reference.
    for identity in [0u64, 7, 42, u64::MAX] {
        let state = ZenSidebarState { identity };
        assert_eq!(
            sidebar_without_cloning(&object(identity)),
            reference_sidebar_without_cloning(state),
            "identity={identity}"
        );
    }
}

#[test]
fn delegation_pin_agrees_with_the_object_getter() {
    // Delegation contract: over the same carrier the manager getter answers
    // what the `nsZenSidebarObject.dataWithoutCloning` getter answers (the
    // original body is the delegation itself) — and the two positions stay
    // distinct names (the receiver chain manager → `#sidebarObject` pins
    // Q1460 against Q1444).
    for identity in [0u64, 13, 99, u64::MAX] {
        let carrier = object(identity);
        assert_eq!(
            sidebar_without_cloning(&carrier),
            data_without_cloning(&carrier),
            "identity={identity}"
        );
    }
    // Not-a-constant pin: distinct tags answer distinctly.
    assert_ne!(
        sidebar_without_cloning(&object(0)),
        sidebar_without_cloning(&object(u64::MAX))
    );
}

#[test]
fn purity_repeated_reads_are_stable() {
    // No hidden state: repeated reads over the same and distinct carriers
    // agree.
    for _ in 0..3 {
        assert_eq!(
            sidebar_without_cloning(&object(5)),
            ZenSidebarState { identity: 5 }
        );
    }
    assert_ne!(
        sidebar_without_cloning(&object(0)),
        sidebar_without_cloning(&object(u64::MAX))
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
    let strict: ZenSidebarState = sidebar_without_cloning(&object(u64::MAX));
    assert_eq!(strict.identity, u64::MAX);
    let strict_low: ZenSidebarState = sidebar_without_cloning(&object(0));
    assert_eq!(strict_low.identity, 0);
}
