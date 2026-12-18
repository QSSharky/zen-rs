// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#countVisits(visits)` —
// src/zen/library/sections/ZenLibraryHistorySection.mjs:500-510
// (Q1611 — size 10): the visits counter — the flat-list length or
// the summed group lengths. PURE — no seams. Citation:
// ZenLibraryHistorySection.mjs:500 — the queue row Q1611 (own line,
// exact). Pins from probe b244_probe.js C1-C5 (Node v24
// host-language reimplementation; NOT original-code runs). FAMILY:
// the B244 History data/format helpers (countVisits /
// withoutClosedId / withoutUrl / formatDay — the homogeneous easy
// core; the render-family rows are deferred — the 2026-12-18
// decision 6).
use rewritten_rust::zen::library::sections::history::{
    count_visits, VisitParts, VisitsContainer, VisitsKey,
};

fn visits(n: usize) -> Vec<VisitParts> {
    (0..n)
        .map(|i| VisitParts {
            url: format!("u{i}"),
            closed_id: None,
        })
        .collect()
}

fn reference_count(visits: &VisitsContainer) -> usize {
    // IN-TEST independent reference for the original body
    // (:500-510): manual counting loops — a different algorithm than
    // the port's len()/sum().
    match visits {
        VisitsContainer::Flat(list) => {
            let mut count = 0usize;
            for _ in list.iter() {
                count += 1;
            }
            count
        }
        VisitsContainer::Grouped(groups) => {
            let mut count = 0usize;
            for (_, group) in groups.iter() {
                for _ in group.iter() {
                    count += 1;
                }
            }
            count
        }
    }
}

#[test]
fn unit_flat_array_lengths() {
    // C1/C2 (probe): the Array.isArray branch (:501-503) — the flat
    // length; the empty list is 0.
    assert_eq!(count_visits(&VisitsContainer::Flat(vec![])), 0);
    assert_eq!(count_visits(&VisitsContainer::Flat(visits(3))), 3);
}

#[test]
fn unit_grouped_sums() {
    // C3/C5 (probe): the Map-values sum (:504-508) — 2+0+1 = 3; a
    // single group of 5. Both key shapes (Day / Site) appear — the
    // counter reads neither (only the group lengths).
    let grouped = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), visits(2)),
        (VisitsKey::Day(2), vec![]),
        (VisitsKey::Day(3), visits(1)),
    ]);
    assert_eq!(count_visits(&grouped), 3);
    let single = VisitsContainer::Grouped(vec![(VisitsKey::Site("s".to_string()), visits(5))]);
    assert_eq!(count_visits(&single), 5);
}

#[test]
fn unit_empty_map_zero() {
    // C4 (probe): the empty Map — the values() loop never runs — 0.
    assert_eq!(count_visits(&VisitsContainer::Grouped(vec![])), 0);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference across shapes.
    let cases = vec![
        VisitsContainer::Flat(vec![]),
        VisitsContainer::Flat(visits(3)),
        VisitsContainer::Grouped(vec![
            (VisitsKey::Day(7), visits(2)),
            (VisitsKey::Day(8), vec![]),
            // The EMPTY site key — the tabsBySite non-http(s) case
            // (:437-441): the counter ignores keys entirely.
            (VisitsKey::Site(String::new()), visits(1)),
        ]),
        VisitsContainer::Grouped(vec![]),
    ];
    for case in &cases {
        assert_eq!(count_visits(case), reference_count(case));
    }
}

#[test]
fn unit_purity_repeat_1000() {
    // PURE — repeated calls give the identical answer (no host state,
    // no drift; the input is never consumed).
    let grouped = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), visits(4)),
        (VisitsKey::Day(2), visits(2)),
    ]);
    for _ in 0..1000 {
        assert_eq!(count_visits(&grouped), 6);
        assert_eq!(count_visits(&VisitsContainer::Flat(visits(3))), 3);
    }
}

#[test]
fn unit_large_group_no_overflow() {
    // SECURITY pin: a 1000-visit group counts exactly (usize — the
    // exhaustion caller compares against PAGE_SIZE = 100, :491).
    assert_eq!(
        count_visits(&VisitsContainer::Grouped(vec![(
            VisitsKey::Day(0),
            visits(1000)
        )])),
        1000
    );
}

#[test]
fn unit_shape_sum_invariance() {
    // The sum is shape-invariant: Flat(5) == Grouped split 2+3 (the
    // two producer shapes carry the same total).
    let flat = VisitsContainer::Flat(visits(5));
    let grouped = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), visits(2)),
        (VisitsKey::Day(2), visits(3)),
    ]);
    assert_eq!(count_visits(&flat), count_visits(&grouped));
    assert_eq!(count_visits(&flat), 5);
}

#[test]
fn unit_group_order_irrelevant() {
    // Insertion order does not change a SUM — the values() iteration
    // order is irrelevant to the total (C3 groups reordered).
    let a = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), visits(3)),
        (VisitsKey::Day(2), visits(4)),
    ]);
    let b = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(2), visits(4)),
        (VisitsKey::Day(1), visits(3)),
    ]);
    assert_eq!(count_visits(&a), 7);
    assert_eq!(count_visits(&b), 7);
}
