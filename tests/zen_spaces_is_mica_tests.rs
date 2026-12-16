// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isMica` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1497` (Q2449): the getter
// `return this.#mediaQuery("(-moz-windows-mica)").matches;`. Probe pins
// (/tmp/opencode/b089_probe.js): the query VERBATIM; matches extracted
// (true AND false); cache HIT shared with media_query (match_media
// fires once per query). Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{is_mica, media_query, MediaQueryList, K_MICA_QUERY};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[test]
fn unit_true_variant() {
    // Probe: first isMica = true (fake matches the mica query).
    let mut cache = HashMap::new();
    let matcher = |q: &str| MediaQueryList {
        matches: q == K_MICA_QUERY,
    };
    assert!(is_mica(&mut cache, &matcher));
}

#[test]
fn unit_false_variant() {
    // Probe: isMica with matches=false → false (the second fake block).
    let mut cache = HashMap::new();
    let matcher = |_q: &str| MediaQueryList { matches: false };
    assert!(!is_mica(&mut cache, &matcher));
}

#[test]
fn query_verbatim() {
    // Probe: query verbatim check — the ported constant equals the
    // original string exactly.
    assert_eq!(K_MICA_QUERY, "(-moz-windows-mica)");
    let mut cache = HashMap::new();
    let seen = RefCell::new(String::new());
    let spy = |q: &str| {
        *seen.borrow_mut() = q.to_string();
        MediaQueryList { matches: true }
    };
    is_mica(&mut cache, &spy);
    assert_eq!(*seen.borrow(), "(-moz-windows-mica)");
}

#[test]
fn cache_shared_with_media_query() {
    // Probe: the cache HIT semantics are SHARED — isMica then a direct
    // media_query with the same query → match_media fires ONCE total.
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |_q: &str| {
        calls.set(calls.get() + 1);
        MediaQueryList { matches: true }
    };
    assert!(is_mica(&mut cache, &counting));
    let direct = media_query(&mut cache, &counting, K_MICA_QUERY);
    assert_eq!(calls.get(), 1); // shared cache — no second call
    assert!(direct.matches);
}

#[test]
fn repeated_calls_hit_cache() {
    // Probe: repeated isMica → match_media fires once (cache hit).
    let mut cache = HashMap::new();
    let calls = Cell::new(0usize);
    let counting = |_q: &str| {
        calls.set(calls.get() + 1);
        MediaQueryList { matches: true }
    };
    for _ in 0..5 {
        assert!(is_mica(&mut cache, &counting));
    }
    assert_eq!(calls.get(), 1);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let mut cache = HashMap::new();
        let matcher = |_q: &str| MediaQueryList { matches: false };
        assert!(!is_mica(&mut cache, &matcher));
        let mut cache2 = HashMap::new();
        let matcher2 = |_q: &str| MediaQueryList { matches: true };
        assert!(is_mica(&mut cache2, &matcher2));
    }
}

#[test]
fn composition_equals_media_query_matches() {
    // The getter IS the composition: is_mica result ≡
    // media_query(K_MICA_QUERY).matches on the same cache state.
    let mut cache_a = HashMap::new();
    let mut cache_b = HashMap::new();
    let matcher = |q: &str| MediaQueryList {
        matches: q.len() > 5, // domain discriminator
    };
    let via_getter = is_mica(&mut cache_a, &matcher);
    let via_composition = media_query(&mut cache_b, &matcher, K_MICA_QUERY).matches;
    assert_eq!(via_getter, via_composition);
    assert!(via_getter); // "(-moz-windows-mica)".len() > 5
}
