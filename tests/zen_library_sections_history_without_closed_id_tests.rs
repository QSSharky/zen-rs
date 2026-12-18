// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#withoutClosedId(container, closedId)`
// — src/zen/library/sections/ZenLibraryHistorySection.mjs:601-611
// (Q1617 — size 10): the Map container with every group's tabs whose
// `closedId` is STRICTLY equal to the argument dropped; emptied groups
// dropped. PURE — no seams. Citation: ZenLibraryHistorySection.mjs:601
// — the queue row Q1617 (own line, exact). Pins from probe
// b244_probe.js W1-W6 (Node v24 host-language reimplementation; NOT
// original-code runs). QUIRK (recorded in the port doc): the function
// has NO Array.isArray branch — an Array container throws a TypeError
// in the original (probe W5); the port's input domain IS the grouped
// shape. FAMILY: the B244 History data/format helpers.
use rewritten_rust::zen::library::sections::history::{without_closed_id, VisitParts, VisitsKey};

fn tab(closed_id: Option<i64>) -> VisitParts {
    VisitParts {
        url: "u".to_string(),
        closed_id,
    }
}

fn reference_without_closed_id(
    groups: &[(VisitsKey, Vec<VisitParts>)],
    closed_id: Option<i64>,
) -> Vec<(VisitsKey, Vec<VisitParts>)> {
    // IN-TEST independent reference for the original body
    // (:601-611): the strict-inequality semantics re-derived via an
    // explicit match (not the port's Option !=).
    let mut out: Vec<(VisitsKey, Vec<VisitParts>)> = Vec::new();
    for (key, tabs) in groups.iter() {
        let mut kept: Vec<VisitParts> = Vec::new();
        for t in tabs.iter() {
            let same = match (&t.closed_id, &closed_id) {
                (None, None) => true,
                (Some(a), Some(b)) => a == b,
                _ => false,
            };
            if !same {
                kept.push(t.clone());
            }
        }
        if !kept.is_empty() {
            out.push((key.clone(), kept));
        }
    }
    out
}

#[test]
fn unit_filtered_groups() {
    // W1 (probe): groups d1:[1, 2] and d2:[1], argument 1 — d2 is
    // EMPTIED and dropped; d1 keeps the tab with closedId 2.
    let groups = vec![
        (VisitsKey::Day(10), vec![tab(Some(1)), tab(Some(2))]),
        (VisitsKey::Day(20), vec![tab(Some(1))]),
    ];
    let out = without_closed_id(&groups, Some(1));
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].0, VisitsKey::Day(10));
    assert_eq!(out[0].1, vec![tab(Some(2))]);
}

#[test]
fn unit_all_dropped_empty_result() {
    // W2 (probe): every tab matches the argument — the result is the
    // EMPTY Map shape (`new Map()`, :602 — always Map).
    let groups = vec![(VisitsKey::Day(5), vec![tab(Some(5))])];
    let out = without_closed_id(&groups, Some(5));
    assert!(out.is_empty());
}

#[test]
fn unit_undefined_equality() {
    // W3 (probe): the absent member (None = JS undefined) STRICTLY
    // equals an undefined argument — both tabs drop, group empties.
    let groups = vec![(VisitsKey::Day(1), vec![tab(None), tab(None)])];
    let out = without_closed_id(&groups, None);
    assert!(out.is_empty());
}

#[test]
fn unit_empty_groups_dropped() {
    // W4 (probe): an ALREADY-empty group — `left.length` 0 → FALSY →
    // the group is dropped even without any filtering (:604).
    let groups = vec![
        (VisitsKey::Day(1), vec![]),
        (VisitsKey::Day(2), vec![tab(Some(9))]),
    ];
    let out = without_closed_id(&groups, Some(1));
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].0, VisitsKey::Day(2));
}

#[test]
fn unit_distinct_values_kept() {
    // Strict inequality keeps everything that differs: None against
    // Some(5), Some(7) against Some(5). The null-vs-undefined third
    // value (probe W6) is OUT of the modeled domain (the port doc —
    // no reachable source produces null).
    let groups = vec![(
        VisitsKey::Day(1),
        vec![tab(None), tab(Some(7)), tab(Some(5))],
    )];
    let out = without_closed_id(&groups, Some(5));
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].1, vec![tab(None), tab(Some(7))]);
}

#[test]
fn unit_extreme_ids_no_overflow() {
    // SECURITY pin: i64 extremes — the comparison never overflows;
    // only equality is read (:603).
    let groups = vec![(
        VisitsKey::Day(1),
        vec![tab(Some(i64::MIN)), tab(Some(i64::MAX)), tab(Some(0))],
    )];
    let out_min = without_closed_id(&groups, Some(i64::MIN));
    assert_eq!(out_min[0].1, vec![tab(Some(i64::MAX)), tab(Some(0))]);
    let out_max = without_closed_id(&groups, Some(i64::MAX));
    assert_eq!(out_max[0].1, vec![tab(Some(i64::MIN)), tab(Some(0))]);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference across the
    // argument domain (Some/None × present/absent members).
    let groups = vec![
        (
            VisitsKey::Day(1),
            vec![tab(Some(1)), tab(None), tab(Some(3))],
        ),
        (
            VisitsKey::Site("s".to_string()),
            vec![tab(None), tab(Some(2))],
        ),
        (VisitsKey::Day(3), vec![]),
    ];
    for argument in [Some(1), Some(2), Some(3), None] {
        assert_eq!(
            without_closed_id(&groups, argument),
            reference_without_closed_id(&groups, argument)
        );
    }
}

#[test]
fn unit_purity_repeat_1000() {
    // PURE — repeated calls give the identical answer (the input is
    // never consumed; the result is a fresh vector).
    let groups = vec![(VisitsKey::Day(1), vec![tab(Some(1)), tab(Some(2))])];
    for _ in 0..1000 {
        let out = without_closed_id(&groups, Some(1));
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].1, vec![tab(Some(2))]);
    }
}

#[test]
fn unit_keys_roundtrip() {
    // The keys are written back UNCHANGED (Day i64 AND Site string —
    // both producer key shapes, :603/:605) in insertion order.
    let groups = vec![
        (VisitsKey::Day(42), vec![tab(Some(1)), tab(Some(2))]),
        (
            VisitsKey::Site("example.com".to_string()),
            vec![tab(Some(3)), tab(Some(4))],
        ),
    ];
    let out = without_closed_id(&groups, Some(99));
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].0, VisitsKey::Day(42));
    assert_eq!(out[1].0, VisitsKey::Site("example.com".to_string()));
    assert_eq!(out[0].1.len(), 2);
    assert_eq!(out[1].1.len(), 2);
}

#[test]
fn unit_input_unmutated() {
    // The input groups are UNTOUCHED after the call (the result is a
    // fresh vector — the original rebuilds a new Map, :602).
    let groups = vec![(VisitsKey::Day(1), vec![tab(Some(1)), tab(Some(2))])];
    let before = groups.clone();
    let _ = without_closed_id(&groups, Some(1));
    assert_eq!(groups, before);
}
