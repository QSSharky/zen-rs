// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{boost_key, BoostKeyParts};

/// Carrier builder — the two members `boostKey` reads (`:16`).
fn boost(domain: &str, id: &str) -> BoostKeyParts {
    BoostKeyParts {
        domain: domain.to_string(),
        id: id.to_string(),
    }
}

/// Independent reference model: the template-literal composition
/// (`domain` + `/` + `id`) built by direct string accumulation — a
/// distinct code path from the unit's `format!`.
fn reference_key(domain: &str, id: &str) -> String {
    let mut out = String::with_capacity(domain.len() + id.len() + 1);
    out.push_str(domain);
    out.push('/');
    out.push_str(id);
    out
}

#[test]
fn unit_domain_and_id_composed_with_literal_slash() {
    // The observed body is the single template literal
    // `${boost.domain}/${boost.id}`; the unit composes the two carried
    // members with the same literal slash.
    assert_eq!(boost_key(&boost("zen", "42")), "zen/42");
}

#[test]
fn domain_empty_members_still_carry_separator() {
    // Every empty corner of the two-member domain: the literal separator
    // is present regardless (template literals do not drop empty parts).
    assert_eq!(boost_key(&boost("", "")), "/");
    assert_eq!(boost_key(&boost("zen", "")), "zen/");
    assert_eq!(boost_key(&boost("", "42")), "/42");
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Domain sample (open string × string domain — the corners and the
    // raw-slash cases are pinned). The unit equals the independent
    // reference at every sample point.
    let cases: [(&str, &str); 7] = [
        ("", ""),
        ("zen", "42"),
        ("a/b", "c"),
        ("d", "e/f"),
        ("домен", "ид"),
        ("x", ""),
        ("", "y"),
    ];
    for (domain, id) in cases {
        assert_eq!(boost_key(&boost(domain, id)), reference_key(domain, id));
    }
}

#[test]
fn purity_carrier_untouched_and_call_is_repeatable() {
    // The unit borrows the carrier (no mutation surface); the same
    // carrier yields the same key on repeated calls (the original is a
    // pure expression over two reads).
    let carrier = boost("zen", "7");
    let before = carrier.clone();
    assert_eq!(boost_key(&carrier), boost_key(&carrier));
    assert_eq!(carrier, before);
}

#[test]
fn edge_members_with_slash_pass_through_without_escaping() {
    // Template literals are raw: a `/` inside a member is not escaped —
    // the composed key is ambiguous by construction (a quirk of the
    // original, pinned, not fixed).
    assert_eq!(boost_key(&boost("a/b", "c")), "a/b/c");
}

#[test]
fn security_long_and_unicode_members_produce_no_panic() {
    // A very long member and unicode members: no panic (the composition
    // cannot fail on &str), both member forms appear verbatim, and the
    // key length is exactly the two member lengths plus the separator.
    let long = "z".repeat(10_000);
    let key = boost_key(&boost(&long, "ид"));
    assert!(key.starts_with(&long));
    assert!(key.contains("ид"));
    assert_eq!(key.chars().count(), long.chars().count() + 1 + 2);
}

#[test]
fn family_repeat_key_contract_distinct_boosts_distinct_keys() {
    // Family pin (consumer `:293` — the lit `repeat` key function): the
    // key is the boost identity inside the rendered list; distinct
    // (domain, id) pairs yield distinct keys, and the separator literal
    // is `/` between the member forms.
    let a = boost_key(&boost("zen", "1"));
    let b = boost_key(&boost("other", "1"));
    let c = boost_key(&boost("zen", "2"));
    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_eq!(a, "zen/1");
}
