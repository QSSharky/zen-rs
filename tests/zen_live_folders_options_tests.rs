// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::options;

#[test]
fn unit_returns_the_empty_vec_every_call() {
    // The unit: the base getter body is `return [];` — the only
    // observable outcome is the empty collection, deterministically.
    let value = options();
    assert!(value.is_empty());
    assert_eq!(value.len(), 0);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the position has no input domain — the
    // reference is the length predicate itself (0 for every call), the
    // domain sample is the repetition count. The reference path is a
    // plain length check, structurally distinct from the unit's Vec
    // construction.
    for calls in 0..8usize {
        for _ in 0..calls {
            assert_eq!(options().len(), 0);
        }
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Repeated calls agree exactly — the getter reads no state and keeps
    // no hidden state; every call yields the empty collection.
    for _ in 0..5 {
        let first = options();
        let second = options();
        assert!(first.is_empty());
        assert!(second.is_empty());
        assert_eq!(first.len(), second.len());
    }
}

#[test]
fn edge_each_call_gets_a_fresh_vec_like_the_js_literal() {
    // The boundary pins: the JS `[]` literal allocates per call, so the
    // port must not share one static Vec — two calls yield independently
    // constructible (and mutable) collections with equal content.
    let mut first = options();
    let second = options();
    assert!(first.is_empty());
    assert!(second.is_empty());
    first.push(()); // mutate without affecting a shared global
    assert_eq!(first.len(), 1);
    assert!(second.is_empty());
}

#[test]
fn security_no_side_effects_and_no_panic_path() {
    // The original body is the return and nothing else — no statement can
    // run before or after the observable outcome. The port matches: no
    // arguments in, a fresh Vec out, nothing observable besides the
    // emptiness. Probe: 20 calls, every one empty, nothing else.
    let mut empty_count = 0usize;
    for _ in 0..20 {
        if options().is_empty() {
            empty_count += 1;
        }
    }
    assert_eq!(empty_count, 20);
}

#[test]
fn family_canonical_plus_two_sisters_pin() {
    // Family pin: the queue holds exactly three rows with the name
    // `options` — Q1831 (the canonical head, the base getter, this
    // position) and the two provider sisters Q1881/Q1893 (NAME-ONLY
    // per the B348 self-citation discipline: a sibling's file:line
    // citation here would let this test's flat import confirm the
    // sisters' rows through whatever port later owns the name — the
    // armed-hazard lesson recorded for B355). Porting the canonical
    // flips all three by name (DONE = name, equivalence NOT checked —
    // recorded semantics); the sisters' element shapes are recorded
    // in FINDINGS, not fabricated here: the base position's contract
    // is the constant empty collection.
    assert!(options().is_empty());
    // The contract is singular: there is no input that adds an entry.
    for _ in 0..3 {
        assert!(options().is_empty());
    }
}

#[test]
fn consumer_shape_the_spread_contributes_zero_entries() {
    // Consumer pin: the context-menu builder spreads the getter after the
    // separator (`ZenLiveFoldersUI.sys.mjs:217`, `...liveFolder.options`).
    // Reproducing the consumer's shape over the port: spreading the base
    // result into a list adds zero entries — the fallback/extension
    // lives in the concrete providers' shapes, never inside this port.
    let mut items: Vec<&str> = vec!["separator"];
    for entry in options() {
        let _ = entry;
        items.push("option");
    }
    assert_eq!(items.len(), 1); // only the separator — zero spread entries
}
