// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#withoutUrl(container, url)` —
// src/zen/library/sections/ZenLibraryHistorySection.mjs:612-625
// (Q1618 — size 13): the container with every visit whose `url` is
// STRICTLY equal to the argument dropped; in the grouped shape the
// emptied groups drop; the result KEEPS the input shape. PURE — no
// seams. Citation: ZenLibraryHistorySection.mjs:612 — the queue row
// Q1618 (own line, exact). Pins from probe b244_probe.js U1-U6 (Node
// v24 host-language reimplementation; NOT original-code runs).
// FAMILY: the B244 History data/format helpers (contrast the sibling
// withoutClosedId — Map-only domain, the recorded quirk).
use rewritten_rust::zen::library::sections::history::{
    without_url, VisitParts, VisitsContainer, VisitsKey,
};

fn visit(url: &str) -> VisitParts {
    VisitParts {
        url: url.to_string(),
        closed_id: None,
    }
}

fn reference_without_url(container: &VisitsContainer, url: &str) -> VisitsContainer {
    // IN-TEST independent reference for the original body
    // (:612-625): string equality via the eq METHOD (not the port's
    // != operator); the shape branch re-derived explicitly.
    match container {
        VisitsContainer::Flat(list) => {
            let mut out: Vec<VisitParts> = Vec::new();
            for v in list.iter() {
                if !v.url.eq(url) {
                    out.push(v.clone());
                }
            }
            VisitsContainer::Flat(out)
        }
        VisitsContainer::Grouped(groups) => {
            let mut out: Vec<(VisitsKey, Vec<VisitParts>)> = Vec::new();
            for (key, group) in groups.iter() {
                let mut kept: Vec<VisitParts> = Vec::new();
                for v in group.iter() {
                    if !v.url.eq(url) {
                        kept.push(v.clone());
                    }
                }
                if !kept.is_empty() {
                    out.push((key.clone(), kept));
                }
            }
            VisitsContainer::Grouped(out)
        }
    }
}

#[test]
fn unit_flat_filter() {
    // U1 (probe): the Array branch (:613-615) — [a, b, a] minus a is
    // [b]; filter returns a NEW Array (the input is untouched).
    let container = VisitsContainer::Flat(vec![visit("a"), visit("b"), visit("a")]);
    let out = without_url(&container, "a");
    // Whole-value equality pins BOTH the shape (U5 — Array → Flat)
    // and the content.
    assert_eq!(out, VisitsContainer::Flat(vec![visit("b")]));
}

#[test]
fn unit_grouped_filter() {
    // U2 (probe): the Map branch (:616-624) — k1:[x1, x2] keeps x2;
    // k2:[x1] is EMPTIED and dropped (:618 truthiness).
    let container = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), vec![visit("x1"), visit("x2")]),
        (VisitsKey::Day(2), vec![visit("x1")]),
    ]);
    let out = without_url(&container, "x1");
    // Whole-value equality pins BOTH the shape (U5 — Map → Grouped)
    // and the content (k2 dropped as emptied).
    assert_eq!(
        out,
        VisitsContainer::Grouped(vec![(VisitsKey::Day(1), vec![visit("x2")])])
    );
}

#[test]
fn unit_all_removed_flat() {
    // U3 (probe): every flat visit matches — Flat([]) (the shape is
    // kept, the list emptied).
    let container = VisitsContainer::Flat(vec![visit("a")]);
    let out = without_url(&container, "a");
    assert_eq!(out, VisitsContainer::Flat(vec![]));
}

#[test]
fn unit_all_removed_grouped() {
    // U6 (probe): every group empties — Grouped([]) (the emptied
    // groups drop, :618).
    let container = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), vec![visit("z")]),
        (VisitsKey::Day(2), vec![visit("z")]),
    ]);
    let out = without_url(&container, "z");
    assert_eq!(out, VisitsContainer::Grouped(vec![]));
}

#[test]
fn unit_empty_url_strict() {
    // U4 (probe): the EMPTY-string url — strict equality drops only
    // the exact "" visit; "a" survives.
    let container = VisitsContainer::Flat(vec![visit(""), visit("a")]);
    let out = without_url(&container, "");
    assert_eq!(out, VisitsContainer::Flat(vec![visit("a")]));
}

#[test]
fn unit_shape_preservation() {
    // U5 (probe): the result KEEPS the input shape — Array → Flat
    // (filter returns an Array, :614), Map → Grouped (new Map(),
    // :619).
    let flat = VisitsContainer::Flat(vec![visit("a"), visit("b")]);
    assert!(matches!(without_url(&flat, "zz"), VisitsContainer::Flat(_)));
    let grouped = VisitsContainer::Grouped(vec![(VisitsKey::Day(1), vec![visit("a")])]);
    assert!(matches!(
        without_url(&grouped, "zz"),
        VisitsContainer::Grouped(_)
    ));
}

#[test]
fn unit_no_match_unchanged() {
    // Filtering with a non-matching url keeps EVERY visit — both
    // shapes (the groups stay, emptiness never arises).
    let flat = VisitsContainer::Flat(vec![visit("a"), visit("b")]);
    assert_eq!(without_url(&flat, "nope"), flat);
    let grouped = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(1), vec![visit("a")]),
        (VisitsKey::Site("s".to_string()), vec![visit("b")]),
    ]);
    assert_eq!(without_url(&grouped, "nope"), grouped);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference across shapes
    // and argument values (including the empty string).
    let cases = vec![
        VisitsContainer::Flat(vec![]),
        VisitsContainer::Flat(vec![visit("a"), visit("b"), visit("a")]),
        VisitsContainer::Grouped(vec![
            (VisitsKey::Day(1), vec![visit("a"), visit("")]),
            (VisitsKey::Day(2), vec![]),
            (VisitsKey::Site(String::new()), vec![visit("c")]),
        ]),
        VisitsContainer::Grouped(vec![]),
    ];
    for url in ["a", "b", "", "nope"] {
        for case in &cases {
            assert_eq!(without_url(case, url), reference_without_url(case, url));
        }
    }
}

#[test]
fn unit_purity_repeat_1000() {
    // PURE — repeated calls give the identical answer (the input is
    // never consumed; the result is fresh).
    let container = VisitsContainer::Flat(vec![visit("a"), visit("b")]);
    for _ in 0..1000 {
        assert_eq!(
            without_url(&container, "a"),
            VisitsContainer::Flat(vec![visit("b")])
        );
    }
}

#[test]
fn unit_keys_roundtrip() {
    // The grouped keys are written back UNCHANGED (Day i64 AND Site
    // string — both producer key shapes) in insertion order.
    let container = VisitsContainer::Grouped(vec![
        (VisitsKey::Day(7), vec![visit("a"), visit("b")]),
        (
            VisitsKey::Site("site.example".to_string()),
            vec![visit("c")],
        ),
    ]);
    let out = without_url(&container, "zz");
    // Whole-value equality pins the key roundtrip (Day i64 AND Site
    // string) in insertion order.
    assert_eq!(
        out,
        VisitsContainer::Grouped(vec![
            (VisitsKey::Day(7), vec![visit("a"), visit("b")]),
            (
                VisitsKey::Site("site.example".to_string()),
                vec![visit("c")]
            ),
        ])
    );
}

#[test]
fn unit_input_unmutated() {
    // The input container is UNTOUCHED after the call (the original
    // rebuilds — new Array via filter / new Map, :614/:619).
    let container =
        VisitsContainer::Grouped(vec![(VisitsKey::Day(1), vec![visit("a"), visit("b")])]);
    let before = container.clone();
    let _ = without_url(&container, "a");
    assert_eq!(container, before);
}
