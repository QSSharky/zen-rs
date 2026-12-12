// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::real_element_for;
use std::collections::HashMap;

/// Carrier builder — the WeakMap as the section holds it (copy element
/// identity → real element identity, `:135`).
fn map(pairs: &[(u64, u64)]) -> HashMap<u64, u64> {
    pairs.iter().map(|&(k, v)| (k, v)).collect()
}

/// Independent reference model: manual linear scan over the entries —
/// a distinct code path from the unit's `HashMap::get`.
fn reference_lookup(entries: &[(u64, u64)], copy: u64) -> Option<u64> {
    let mut found: Option<u64> = None;
    for &(k, v) in entries {
        if k == copy {
            found = Some(v);
            break;
        }
    }
    found
}

#[test]
fn unit_hit_and_miss() {
    let elements = map(&[(10, 20), (30, 40)]);
    // Hit: the real identity the copy stands for.
    assert_eq!(real_element_for(&elements, 10), Some(20));
    assert_eq!(real_element_for(&elements, 30), Some(40));
    // Miss: no real element ⇒ None (the `undefined` of the JSDoc).
    assert_eq!(real_element_for(&elements, 99), None);
    assert_eq!(real_element_for(&elements, 0), None);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    let pairs: Vec<(u64, u64)> = vec![
        (0, 1),
        (u64::MAX, u64::MAX - 1),
        (42, 0), // real identity may itself be zero
        (7, 7),  // identity may map to itself
    ];
    let elements = map(&pairs);
    let domain: Vec<u64> = vec![0, 1, 7, 42, 8, u64::MAX, u64::MAX - 1, 99];
    for copy in domain {
        let unit = real_element_for(&elements, copy);
        let reference = reference_lookup(&pairs, copy);
        assert_eq!(unit, reference, "mismatch for copy={copy}");
    }
}

#[test]
fn purity_repeatability_and_input_untouched() {
    let elements = map(&[(10, 20), (30, 40)]);
    let before: Vec<(u64, u64)> = elements.iter().map(|(&k, &v)| (k, v)).collect();
    // Repeated lookups agree.
    assert_eq!(
        real_element_for(&elements, 10),
        real_element_for(&elements, 10)
    );
    assert_eq!(
        real_element_for(&elements, 99),
        real_element_for(&elements, 99)
    );
    // The map is unchanged — the lookup only reads.
    let after: Vec<(u64, u64)> = elements.iter().map(|(&k, &v)| (k, v)).collect();
    assert_eq!(before, after);
}

#[test]
fn edge_empty_map_and_boundary_identities() {
    // Empty WeakMap ⇒ None for every key.
    let empty: HashMap<u64, u64> = HashMap::new();
    assert_eq!(real_element_for(&empty, 0), None);
    assert_eq!(real_element_for(&empty, u64::MAX), None);
    // Boundary identities are ordinary keys — zero and u64::MAX are
    // not special-cased.
    let elements = map(&[(0, u64::MAX), (u64::MAX, 0)]);
    assert_eq!(real_element_for(&elements, 0), Some(u64::MAX));
    assert_eq!(real_element_for(&elements, u64::MAX), Some(0));
}

#[test]
fn security_large_map_and_exact_identity_match() {
    // 1000-entry map: exact identity match, no collisions, no panic.
    let pairs: Vec<(u64, u64)> = (0..1000u64).map(|i| (i * 2, i * 2 + 1)).collect();
    let elements = map(&pairs);
    for probe in [0u64, 1998, 999, 500] {
        let expected = if probe % 2 == 0 && probe / 2 < 1000 {
            Some(probe + 1)
        } else {
            None
        };
        assert_eq!(real_element_for(&elements, probe), expected);
    }
    // Odd keys never match (keys are all even) — no type confusion.
    assert_eq!(real_element_for(&elements, 1), None);
    assert_eq!(real_element_for(&elements, 1999), None);
}

#[test]
fn family_single_row_and_weakmap_modeling_pin() {
    // Family pin: the queue holds exactly one row with the name
    // `realElementFor` (Q1714) — no sisters; the port is the canonical
    // position.
    // Modeling pin: the WeakMap is carried as identity-keyed lookup —
    // exact match only (no prefix/substring/case semantics), and a
    // miss is `None`, never a fabricated fallback element.
    let elements = map(&[(123456789, 987654321)]);
    assert_eq!(real_element_for(&elements, 123456789), Some(987654321));
    assert_eq!(real_element_for(&elements, 12345678), None); // prefix
    assert_eq!(real_element_for(&elements, 1234567890), None); // superstring
    assert_eq!(real_element_for(&elements, 987654321), None); // value is not a key
}

#[test]
fn consumer_fallback_stays_consumer_side() {
    // The consumer (`ZenLibraryDragAndDrop.mjs:20`) applies its own
    // `?? element` fallback on a miss. This unit must NOT bake that
    // fallback in: a miss yields `None`, leaving the fallback to the
    // caller (pinned by reproducing the consumer's shape).
    let elements = map(&[(10, 20)]);
    let element: u64 = 99; // the drag element, not a known copy
    let resolved = real_element_for(&elements, element).unwrap_or(element);
    assert_eq!(resolved, element); // the caller's fallback, not the unit's
    let element2: u64 = 10;
    let resolved2 = real_element_for(&elements, element2).unwrap_or(element2);
    assert_eq!(resolved2, 20); // the hit passes through unchanged
}
