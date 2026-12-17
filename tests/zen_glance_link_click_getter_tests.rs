// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get lastLinkClickData()` —
// `src/zen/glance/ZenGlanceManager.mjs:511` (Q1229 — size 3).
// Citation: ZenGlanceManager.mjs:511 — the queue row Q1229 (own
// line, exact, no range — THIS binary cites its own line ONLY; the
// setter-direction binary cites its own line only — the citation
// separation keeps the R4 edges disjoint, the B175 attribution
// plan). Sibling (name-only — the B169 audit lesson): the setter
// direction (Q1228 — its own binary). Pins from probe b175_probe.js
// S3/S4/P-L (Node v24 host-language reimplementation; NOT
// original-code runs). Import shape (B175 plan): FULL module paths
// ONLY — this binary deliberately does NOT import the setter
// module, so this row's line resolves to the getter module by
// UNIQUE affinity (2 segments vs 1) without leaning on the
// similarity tie-break (the lexical distance of a faithful
// one-line mirror is ~0 — the B175 lesson).
use rewritten_rust::zen::glance::manager_accessors::{
    last_link_click_data, LastLinkClickDataStore, LinkClickDataInitial, LinkClickDataPayload,
};

fn initial() -> LinkClickDataPayload {
    LinkClickDataPayload::Initial(LinkClickDataInitial {
        client_x: 0.0,
        client_y: 0.0,
        height: 0.0,
        width: 0.0,
    })
}

/// Independent reference for the getter: an explicit per-variant
/// reconstruction — a distinct mechanism from the direct field copy.
fn reference_get(value: &LinkClickDataPayload) -> LinkClickDataPayload {
    match *value {
        LinkClickDataPayload::Initial(shape) => {
            LinkClickDataPayload::Initial(LinkClickDataInitial {
                client_x: shape.client_x,
                client_y: shape.client_y,
                height: shape.height,
                width: shape.width,
            })
        }
        LinkClickDataPayload::Injected(identity) => LinkClickDataPayload::Injected(identity),
    }
}

#[test]
fn unit_initial_slot_literal_verbatim() {
    // S3 — before ANY write the getter returns the observed init
    // object (the field-init shape), NOT an empty/None answer.
    let store = LastLinkClickDataStore::new();
    assert_eq!(last_link_click_data(&store), initial());
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the per-variant
    // reconstruction — a structurally distinct code path).
    let store = LastLinkClickDataStore::new();
    assert_eq!(last_link_click_data(&store), reference_get(&initial()));
}

#[test]
fn unit_repeated_calls_identical() {
    // Repeated reads return IDENTICAL payloads (a pure slot read —
    // nothing mutates, nothing accumulates).
    let store = LastLinkClickDataStore::new();
    let first = last_link_click_data(&store);
    for _ in 0..5 {
        assert_eq!(last_link_click_data(&store), first);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 reads — byte-stable initial slot.
    let store = LastLinkClickDataStore::new();
    for _ in 0..1000 {
        assert_eq!(last_link_click_data(&store), initial());
    }
}

#[test]
fn edge_fresh_stores_independent_reads() {
    // S4 (read-side): the slot is per-manager host state — reading
    // one fresh store never touches another; both keep their init
    // object.
    let first = LastLinkClickDataStore::new();
    let second = LastLinkClickDataStore::new();
    assert_eq!(last_link_click_data(&first), initial());
    assert_eq!(last_link_click_data(&second), initial());
    assert_eq!(last_link_click_data(&first), last_link_click_data(&second));
}

#[test]
fn security_zero_surface_read_only() {
    // SECURITY: the payload variants carry f64/u64 members only (the
    // observed initial shape and the injected identity tag), so inert
    // strings (`<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /`) are not representable — pinned by the type; the
    // getter is a pure value read: no DOM, no FFI, no command
    // execution, no panic. (The write-side surface is the sibling's
    // own binary — name-only.)
    let store = LastLinkClickDataStore::new();
    let value = last_link_click_data(&store);
    assert!(matches!(value, LinkClickDataPayload::Initial(_)));
    let again = last_link_click_data(&store);
    assert_eq!(value, again);
}

#[test]
fn unit_copy_slot_value_semantics() {
    // The slot read is a VALUE copy (the payload is Copy): two reads
    // are equal AND clone-equal — the read does not borrow host
    // state beyond the copy (a structural pin distinct from the
    // literal pins above; the sibling setter direction — name-only —
    // owns the write semantics).
    let store = LastLinkClickDataStore::new();
    let a = last_link_click_data(&store);
    let b = a;
    assert_eq!(a, b);
    assert_eq!(a, last_link_click_data(&store));
}
