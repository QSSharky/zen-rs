// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getEngines()` —
// `src/zen/welcome/ZenWelcome.mjs:480` (Q3165): the engine-list
// reader (the exclusion filter: substring + case-INSENSITIVE on
// the VERBATIM literals "wikipedia"/"ebay"; order preserved).
// Family import: get_engine_by_name (Q3167 — the CONTRAST
// sibling: exact case-SENSITIVE on the SAME list; the B128
// family-pair scheme). Pins from probe b139_probe.js P1/P4/P5/P6
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenWelcome.mjs:480 — the queue row Q3165
// (exact line, no ranges).
use rewritten_rust::zen::welcome::{get_engine_by_name, get_engines};

/// The (handle, name) engine list from (&name, handle) pairs.
fn engines_of(pairs: &[(&str, u64)]) -> Vec<(u64, String)> {
    pairs
        .iter()
        .map(|(name, handle)| (*handle, name.to_string()))
        .collect()
}

/// Independent reference (ZenWelcome.mjs:481-487) — the
/// flag-chain formulation with ASCII lowercasing (a DIFFERENT
/// reading of the JS toLowerCase for the ASCII domain).
fn reference(engines: &[(u64, String)]) -> Vec<u64> {
    let mut out = Vec::new();
    for (handle, name) in engines {
        let lower = name.to_ascii_lowercase();
        let mut excluded = false;
        if lower.contains("wikipedia") {
            excluded = true;
        }
        if lower.contains("ebay") {
            excluded = true;
        }
        if !excluded {
            out.push(*handle);
        }
    }
    out
}

#[test]
fn unit_wikipedia_excluded() {
    // P1a: the VERBATIM literal "wikipedia" — excluded.
    assert_eq!(
        get_engines(&engines_of(&[("wikipedia", 2)])),
        Vec::<u64>::new()
    );
    assert_eq!(
        get_engines(&engines_of(&[("Google", 1), ("wikipedia", 2)])),
        vec![1]
    );
}

#[test]
fn unit_case_insensitive() {
    // P1b: toLowerCase FIRST — ANY case excluded.
    assert_eq!(
        get_engines(&engines_of(&[("Wikipedia", 3)])),
        Vec::<u64>::new()
    );
    assert_eq!(
        get_engines(&engines_of(&[("WIKIPEDIA", 4)])),
        Vec::<u64>::new()
    );
}

#[test]
fn unit_substring_not_exact() {
    // P1c/P1g: includes is SUBSTRING — "amazon-wikipedia-search"
    // and "Ebay-Kleinanzeigen" EXCLUDED (not exact equality).
    assert_eq!(
        get_engines(&engines_of(&[("amazon-wikipedia-search", 7)])),
        Vec::<u64>::new()
    );
    assert_eq!(
        get_engines(&engines_of(&[("Ebay-Kleinanzeigen", 6)])),
        Vec::<u64>::new()
    );
    assert_eq!(
        get_engines(&engines_of(&[("my-ebay-page", 10)])),
        Vec::<u64>::new()
    );
}

#[test]
fn unit_typo_near_miss_kept() {
    // P1d: the near-miss typo "wikipeia" KEPT — the literal match
    // is exact-substring, not fuzzy.
    assert_eq!(get_engines(&engines_of(&[("wikipeia", 9)])), vec![9]);
}

#[test]
fn unit_order_preserved_and_empty() {
    // P1e/P1f: the filter PRESERVES order; empty list → empty.
    assert_eq!(
        get_engines(&engines_of(&[("x", 5), ("y", 8), ("z", 1)])),
        vec![5, 8, 1]
    );
    assert_eq!(get_engines(&[]), Vec::<u64>::new());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The name matrix against the independent flag-chain
    // reference.
    let name_sets: Vec<Vec<(&str, u64)>> = vec![
        Vec::<(&str, u64)>::new(),
        vec![("Google", 1)],
        vec![("wikipedia", 1), ("ebay", 2), ("Amazon", 3)],
        vec![
            ("Wikipedia", 1),
            ("EBAY-shop", 2),
            ("wikipeia", 3),
            ("x-ebay", 4),
        ],
        vec![("de.wikipedia.org", 1), ("Ebay", 2), ("Suchmaschine", 3)],
    ];
    for pairs in name_sets {
        let engines = engines_of(&pairs);
        assert_eq!(
            get_engines(&engines),
            reference(&engines),
            "pairs={pairs:?}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical result each time.
    let engines = engines_of(&[("Google", 1), ("wikipedia", 2), ("ebay", 3), ("Amazon", 4)]);
    for i in 0..1000 {
        assert_eq!(get_engines(&engines), vec![1, 4], "i={i}");
    }
}

#[test]
fn security_literals_fixed_handles_opaque() {
    // P5a/P5b: the exclusion literals are FIXED (the port owns
    // them); the names are DATA (only the name is inspected);
    // the handles travel VERBATIM (u64::MAX kept when the name
    // passes).
    assert_eq!(
        get_engines(&engines_of(&[(u64::MAX.to_string().as_str(), u64::MAX)])),
        vec![u64::MAX]
    );
}

#[test]
fn family_contrast_exact_reader() {
    // P6a: the CONTRAST — get_engine_by_name uses EXACT
    // case-SENSITIVE equality on the SAME list: "wiki" finds
    // NOTHING there while "wiki" SUBSTRING-excludes here; and
    // the case rule DIFFERS (here: insensitive exclusion;
    // there: sensitive lookup).
    let engines = engines_of(&[("Google", 1), ("wikipedia", 2)]);
    // the reader: exact, case-sensitive —
    assert_eq!(get_engine_by_name(&engines, "Google"), Some(1));
    assert_eq!(get_engine_by_name(&engines, "google"), None);
    assert_eq!(get_engine_by_name(&engines, "wiki"), None);
    // the filter: substring, case-insensitive exclusion —
    assert_eq!(get_engines(&engines), vec![1]);
    assert_eq!(get_engines(&engines_of(&[("WIKI-guide", 3)])), vec![3]);
}
