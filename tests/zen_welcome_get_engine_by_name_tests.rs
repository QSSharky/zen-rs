// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getEngineByName(aName)` —
// `src/zen/welcome/ZenWelcome.mjs:501` (Q3167): the exact-name
// reader (the find with EXACT case-SENSITIVE equality — the JS
// `==` on two strings; FIRST match wins; no match → None).
// Family import: get_engines (Q3165 — the CONTRAST sibling:
// substring + case-INSENSITIVE on the SAME list; the B128
// family-pair scheme). Pins from probe b139_probe.js P3/P4/P5/P6
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenWelcome.mjs:501 — the queue row Q3167
// (exact line, no ranges).
use rewritten_rust::zen::welcome::{get_engine_by_name, get_engines};

/// The (handle, name) engine list from (&name, handle) pairs.
fn engines_of(pairs: &[(&str, u64)]) -> Vec<(u64, String)> {
    pairs
        .iter()
        .map(|(name, handle)| (*handle, name.to_string()))
        .collect()
}

/// Independent reference (ZenWelcome.mjs:502) — the explicit
/// loop formulation of the find (first exact match wins).
fn reference(engines: &[(u64, String)], a_name: &str) -> Option<u64> {
    for (handle, name) in engines {
        if name == a_name {
            return Some(*handle);
        }
    }
    None
}

#[test]
fn unit_hit() {
    // P3a: the exact name resolves the handle.
    assert_eq!(
        get_engine_by_name(&engines_of(&[("Google", 1)]), "Google"),
        Some(1)
    );
}

#[test]
fn unit_case_sensitive() {
    // P3b: == STRICT — "google" does NOT find "Google" (the
    // contrast with the sibling's insensitive filter).
    let engines = engines_of(&[("Google", 1), ("google", 2)]);
    assert_eq!(get_engine_by_name(&engines, "google"), Some(2));
    assert_eq!(get_engine_by_name(&engines, "GOOGLE"), None);
}

#[test]
fn unit_exact_not_substring() {
    // P3c: "wiki" does NOT substring-match "wikipedia" —
    // equality is EXACT (the contrast with the sibling's
    // substring exclusion).
    assert_eq!(
        get_engine_by_name(&engines_of(&[("wikipedia", 2)]), "wiki"),
        None
    );
    assert_eq!(
        get_engine_by_name(&engines_of(&[("wikipedia", 2)]), "wikipeia"),
        None
    );
}

#[test]
fn unit_first_match_wins() {
    // P3d: find returns the FIRST match (not the last, not all).
    assert_eq!(
        get_engine_by_name(&engines_of(&[("dup", 7), ("dup", 8)]), "dup"),
        Some(7)
    );
}

#[test]
fn unit_miss_none() {
    // P3e: no match → None (undefined = None; NO panic).
    assert_eq!(
        get_engine_by_name(&engines_of(&[("Google", 1)]), "nope"),
        None
    );
    assert_eq!(get_engine_by_name(&[], "anything"), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The name matrix against the independent loop reference.
    let engines = engines_of(&[("Google", 1), ("wikipedia", 2), ("Google", 3), ("", 4)]);
    for query in ["Google", "google", "wikipedia", "wiki", "", " ", "Goog"] {
        assert_eq!(
            get_engine_by_name(&engines, query),
            reference(&engines, query),
            "query={query:?}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical result each time.
    let engines = engines_of(&[("Google", 1), ("ebay", 2)]);
    for i in 0..1000 {
        assert_eq!(get_engine_by_name(&engines, "Google"), Some(1), "i={i}");
        assert_eq!(get_engine_by_name(&engines, "Ebay"), None, "i={i}");
    }
}

#[test]
fn security_name_is_data_handle_opaque() {
    // P5a/P5b: the query name is DATA (exact comparison only —
    // never interpreted); the handles travel VERBATIM.
    assert_eq!(
        get_engine_by_name(
            &engines_of(&[(u64::MAX.to_string().as_str(), u64::MAX)]),
            "<script>"
        ),
        None
    );
    assert_eq!(
        get_engine_by_name(&engines_of(&[("<script>", u64::MAX)]), "<script>"),
        Some(u64::MAX)
    );
}

#[test]
fn family_contrast_substring_filter() {
    // P6a: the CONTRAST — get_engines uses substring +
    // case-INSENSITIVE on the SAME list: "WIKI" substring-KEEPS
    // "wiki-guide" here... the reader finds NOTHING for "wiki";
    // and the case rule DIFFERS (sensitive lookup vs
    // insensitive exclusion).
    let engines = engines_of(&[("wiki-guide", 3), ("Google", 1)]);
    // the reader: exact, case-sensitive —
    assert_eq!(get_engine_by_name(&engines, "Google"), Some(1));
    assert_eq!(get_engine_by_name(&engines, "google"), None);
    assert_eq!(get_engine_by_name(&engines, "wiki"), None);
    // the filter: substring, case-insensitive — "wiki-guide"
    // survives (no wikipedia/ebay substring) —
    assert_eq!(get_engines(&engines), vec![3, 1]);
    // and the excluded literal is found ONLY exactly:
    let excl = engines_of(&[("wikipedia", 2)]);
    assert_eq!(get_engine_by_name(&excl, "wikipedia"), Some(2));
    assert_eq!(get_engines(&excl), Vec::<u64>::new());
}
