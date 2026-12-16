// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `mediaQuery` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1488` (Q2448): the private
// `#mediaQuery(query)` cache wrapper (Map get → miss → matchMedia →
// set → return). Probe pins (/tmp/opencode/b089_probe.js): hit fires NO
// new matchMedia call (once per distinct query); empty-string query
// creates a list; re-hit after another query still hits. SEAM:
// caller-owned HashMap cache + match_media resolver. Expected values
// pinned by local Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{media_query, MediaQueryList};
use std::cell::Cell;
use std::collections::HashMap;

/// The probe fake's rule: matches iff the query is the mica query.
fn mica_matcher(q: &str) -> MediaQueryList {
    MediaQueryList {
        matches: q == "(-moz-windows-mica)",
    }
}

#[test]
fn unit_cache_miss_creates_and_calls_once() {
    // Probe: first isMica → mmCalls == ["(-moz-windows-mica)"] — the
    // miss branch calls match_media with the VERBATIM query.
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let seen_query = Cell::new(false);
    let counting = |q: &str| {
        calls.set(calls.get() + 1);
        seen_query.set(q == "(-moz-windows-mica)");
        mica_matcher(q)
    };
    let got = media_query(&mut cache, &counting, "(-moz-windows-mica)");
    assert_eq!(calls.get(), 1);
    assert!(seen_query.get());
    assert_eq!(got, MediaQueryList { matches: true });
    assert_eq!(cache.len(), 1);
}

#[test]
fn unit_cache_hit_no_new_call() {
    // Probe: second isMica → mmCalls count = 1 (cache hit, NO new call).
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |q: &str| {
        calls.set(calls.get() + 1);
        mica_matcher(q)
    };
    let first = media_query(&mut cache, &counting, "q1");
    let second = media_query(&mut cache, &counting, "q1");
    assert_eq!(calls.get(), 1);
    assert_eq!(first, second);
    // A third hit too.
    let third = media_query(&mut cache, &counting, "q1");
    assert_eq!(calls.get(), 1);
    assert_eq!(third, first);
}

#[test]
fn distinct_queries_separate_entries() {
    // Probe: different query → mmCalls = 2, distinct object; the mica
    // query matches, another does not (the fake's rule).
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |q: &str| {
        calls.set(calls.get() + 1);
        mica_matcher(q)
    };
    let mica = media_query(&mut cache, &counting, "(-moz-windows-mica)");
    let dark = media_query(&mut cache, &counting, "(prefers-color-scheme: dark)");
    assert_eq!(calls.get(), 2);
    assert!(mica.matches);
    assert!(!dark.matches);
    assert_eq!(cache.len(), 2);
}

#[test]
fn empty_string_query_domain() {
    // Probe: empty-string query creates a list (the `!list` guard tests
    // the LIST, not the query) — mmCalls = 3 after two real queries.
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |q: &str| {
        calls.set(calls.get() + 1);
        MediaQueryList {
            matches: q.is_empty(),
        }
    };
    media_query(&mut cache, &counting, "q1");
    media_query(&mut cache, &counting, "q2");
    let empty = media_query(&mut cache, &counting, "");
    assert_eq!(calls.get(), 3);
    assert!(empty.matches);
    // Empty query caches too: a re-hit adds no call.
    media_query(&mut cache, &counting, "");
    assert_eq!(calls.get(), 3);
}

#[test]
fn rehit_after_other_query_still_hits() {
    // Probe: re-hit after another query → SAME object again, mmCalls
    // unchanged (the cache is per-query, not last-wins).
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |q: &str| {
        calls.set(calls.get() + 1);
        mica_matcher(q)
    };
    media_query(&mut cache, &counting, "(-moz-windows-mica)");
    media_query(&mut cache, &counting, "(prefers-color-scheme: dark)");
    let rehit = media_query(&mut cache, &counting, "(-moz-windows-mica)");
    assert_eq!(calls.get(), 2); // no new call
    assert!(rehit.matches);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let mut cache = HashMap::new();
        let got = media_query(&mut cache, &mica_matcher, "q");
        assert_eq!(got, MediaQueryList { matches: false });
        assert_eq!(cache.len(), 1);
    }
}

#[test]
fn cache_invalidation_forces_new_call() {
    // The seam contract: the caller OWNS the cache — clearing it
    // (dropping entries) forces a fresh match_media call (the JS Map is
    // mutable the same way; the live-list seam limit is documented in
    // the module doc).
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |_q: &str| {
        calls.set(calls.get() + 1);
        MediaQueryList {
            matches: calls.get() == 1,
        }
    };
    let first = media_query(&mut cache, &counting, "q");
    assert!(first.matches); // call #1 → matches true
    cache.clear();
    let second = media_query(&mut cache, &counting, "q");
    assert_eq!(calls.get(), 2);
    assert!(!second.matches); // call #2 → matches false (fresh snapshot)
}
