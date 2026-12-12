// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{render_visits, visit_key, VisitKeyParts};
use std::cell::RefCell;

/// Carrier builder — the two members the bound key function reads (`:51`).
fn visit(guid: &str, date_ms: i64) -> VisitKeyParts {
    VisitKeyParts {
        guid: guid.to_string(),
        date_ms,
    }
}

/// The render seam — an opaque stand-in for the single-visit renderer
/// (Q1593, DOM/FFI-heavy, not ported); modeled as `String` output.
fn seam(v: &VisitKeyParts) -> String {
    format!("rendered:{}", v.guid)
}

/// Independent reference model: manual while-loop accumulation with the
/// key built by direct string concatenation — a distinct code path from
/// the unit's iter + map + collect.
fn reference_render(visits: &[VisitKeyParts]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < visits.len() {
        let v = &visits[i];
        let mut key = String::new();
        key.push_str(&v.guid);
        key.push('-');
        key.push_str(&v.date_ms.to_string());
        out.push((key, format!("rendered:{}", v.guid)));
        i += 1;
    }
    out
}

#[test]
fn unit_ordered_key_render_pairs() {
    let visits = vec![visit("a", 1), visit("b", 2), visit("c", 3)];
    let out = render_visits(&visits, seam);
    assert_eq!(
        out,
        vec![
            ("a-1".to_string(), "rendered:a".to_string()),
            ("b-2".to_string(), "rendered:b".to_string()),
            ("c-3".to_string(), "rendered:c".to_string()),
        ]
    );
}

#[test]
fn unit_key_output_equals_direct_visit_key_binding() {
    // The original binds `visitKey` at this position (the key function
    // is not injected): the ported key must equal a direct `visit_key`
    // call — the B040 composition pinned verbatim, including corners.
    let visits = vec![visit("a", 1), visit("日", -1), visit("", i64::MIN)];
    let out = render_visits(&visits, seam);
    for (i, v) in visits.iter().enumerate() {
        assert_eq!(out[i].0, visit_key(v));
    }
    assert_eq!(out[1].0, "日--1"); // negative-ms sign, two hyphens
    assert_eq!(out[2].0, "--9223372036854775808"); // empty guid + i64::MIN
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    let samples: Vec<Vec<VisitKeyParts>> = vec![
        vec![],
        vec![visit("g", 0)],
        vec![
            visit("g--1", -1),
            visit("日", i64::MIN),
            visit("", i64::MAX),
        ],
        (0..64)
            .map(|i| visit(&format!("guid-{}", i), i * 86_400_000))
            .collect(),
        vec![visit("dup", 1), visit("dup", 1)],
    ];
    for visits in &samples {
        assert_eq!(
            render_visits(visits, seam),
            reference_render(visits),
            "sample len {}",
            visits.len()
        );
    }
}

#[test]
fn purity_input_untouched_seam_once_per_item_in_order() {
    let visits = vec![visit("a", 1), visit("b", 2), visit("c", 3)];
    let before = visits.clone();
    let calls = RefCell::new(0usize);
    let seen = RefCell::new(Vec::<String>::new());
    let out = render_visits(&visits, |v| {
        *calls.borrow_mut() += 1;
        seen.borrow_mut().push(v.guid.clone());
        format!("rendered:{}", v.guid)
    });
    assert_eq!(*calls.borrow(), 3); // exactly one seam call per item
    assert_eq!(
        *seen.borrow(),
        vec!["a".to_string(), "b".to_string(), "c".to_string()] // in order
    );
    assert_eq!(out, reference_render(&visits));
    assert_eq!(visits, before); // input slice untouched
    assert_eq!(render_visits(&visits, seam), render_visits(&visits, seam)); // repeatable
}

#[test]
fn edge_empty_input_yields_empty_output() {
    // `repeat` over an empty iterable yields nothing — the empty-input
    // edge kept verbatim.
    assert!(render_visits(&[], seam).is_empty());
    // Single visit: one pair, key composition intact.
    let out = render_visits(&[visit("solo", 0)], seam);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0], ("solo-0".to_string(), "rendered:solo".to_string()));
}

#[test]
fn security_large_input_and_inert_payloads_no_panic() {
    let payload = "payload-<script>\"&'";
    let visits: Vec<VisitKeyParts> = (0..1000).map(|_| visit(payload, 7)).collect();
    let out = render_visits(&visits, |v| format!("<b>{}</b>", v.guid));
    assert_eq!(out.len(), 1000); // no panic, no truncation
                                 // Inert payloads pass through verbatim — no escaping at this position
                                 // (quirk of the original, recorded, not fixed).
    assert_eq!(out[0].1, "<b>payload-<script>\"&'</b>");
    assert_eq!(out[999].0, "payload-<script>\"&'-7");
}

#[test]
fn family_duplicate_visits_duplicate_keys_no_dedup() {
    // lit reconciliation does not enforce key uniqueness at the
    // pure-logic level: duplicate visits ⇒ duplicate (key, rendered)
    // pairs pass through — no dedup, no error (quirk pinned).
    let visits = vec![visit("dup", 7), visit("dup", 7), visit("other", 8)];
    let out = render_visits(&visits, seam);
    assert_eq!(out[0], out[1]);
    assert_eq!(out.len(), 3);
    assert_eq!(out[2].0, "other-8");
}
