// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `createDomainEntry()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:106` (Q0530): a pure
// factory returning `{ boostEntries: new Map(), activeBoostId: null }`
// (empty boost map + null active id). Probe pins
// (/tmp/opencode/b101_probe.js P3/P3b; Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{
    create_domain_entry, BoostEntry, DomainBoostsEntry, DomainEntry,
};

#[test]
fn unit_fresh_entry_empty_members() {
    // Probe P3: a fresh entry has an EMPTY boost map (empty Vec per
    // the insertion-order convention) and a null active id (None).
    let entry = create_domain_entry();
    assert!(entry.boost_entries.is_empty());
    assert!(entry.active_boost_id.is_none());
}

#[test]
fn unit_fresh_per_call_mutation_isolation() {
    // Probe P3/P3b: every call yields an INDEPENDENT value — mutating
    // one leaves the other untouched (JS: distinct objects; Rust:
    // owned values).
    let mut first = create_domain_entry();
    let second = create_domain_entry();
    first.boost_entries.push(("a".to_string(), BoostEntry));
    first.active_boost_id = Some("x".to_string());
    assert!(second.boost_entries.is_empty());
    assert!(second.active_boost_id.is_none());
}

#[test]
fn pin_initial_values_observed_literals() {
    // The observed initial values (:108-109): `new Map()` = empty,
    // `null` = None — pinned verbatim (no fabricated content).
    let entry = create_domain_entry();
    assert_eq!(entry.boost_entries.len(), 0);
    assert_eq!(entry.active_boost_id, None);
}

#[test]
fn family_pin_matches_domain_entry_initial() {
    // The `activeBoostId` initial value matches the `DomainEntry`
    // carrier's initial null (the getActiveBoostId sibling carrier —
    // same observed `null` at :109).
    let fresh = create_domain_entry();
    let sibling = DomainEntry {
        active_boost_id: None,
    };
    assert_eq!(fresh.active_boost_id, sibling.active_boost_id);
}

#[test]
fn family_pin_boost_entries_convention() {
    // The `boostEntries` member uses the `DomainBoostsEntry`
    // insertion-order convention — a fresh Map equals an empty Vec
    // of (id, boostEntry) pairs.
    let fresh = create_domain_entry();
    let empty_map_carrier = DomainBoostsEntry {
        boost_entries: Vec::new(),
    };
    assert_eq!(fresh.boost_entries, empty_map_carrier.boost_entries);
}

#[test]
fn edge_clone_equality() {
    // The carrier is a pure value: clones compare equal; a manually
    // populated carrier differs from a fresh one (the factory does
    // not constrain the member types).
    let fresh = create_domain_entry();
    assert_eq!(fresh, create_domain_entry());
    let populated = rewritten_rust::zen::boosts::NewDomainEntry {
        boost_entries: vec![("id".to_string(), BoostEntry)],
        active_boost_id: Some("active".to_string()),
    };
    assert_ne!(fresh, populated);
}

#[test]
fn purity_and_scale_thousand_calls() {
    // Purity + security: 1000 calls — all identical empty entries
    // (the factory has no state, no side effects).
    for _ in 0..1000 {
        let entry = create_domain_entry();
        assert!(entry.boost_entries.is_empty());
        assert!(entry.active_boost_id.is_none());
    }
}
