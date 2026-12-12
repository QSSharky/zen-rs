// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{visit_key, VisitKeyParts};

/// Carrier builder — the two members `visitKey` reads (`:51`).
fn visit(guid: &str, date_ms: i64) -> VisitKeyParts {
    VisitKeyParts {
        guid: guid.to_string(),
        date_ms,
    }
}

/// Independent reference model: the template-literal composition
/// (`guid` + `-` + epoch ms) built by direct string accumulation — a
/// distinct code path from the unit's `format!`.
fn reference_key(guid: &str, date_ms: i64) -> String {
    let mut out = String::with_capacity(guid.len() + 32);
    out.push_str(guid);
    out.push('-');
    out.push_str(&date_ms.to_string());
    out
}

#[test]
fn unit_guid_and_epoch_ms_composed_with_literal_dash() {
    // The observed body is the single template literal
    // `${visit.guid}-${visit.date.getTime()}`; the unit composes the two
    // carried members with the same literal hyphen.
    assert_eq!(
        visit_key(&visit("abc-123", 1_700_000_000_000)),
        "abc-123-1700000000000"
    );
}

#[test]
fn unit_negative_epoch_ms_keeps_sign_verbatim() {
    // JS `Date.getTime()` is signed: pre-epoch dates yield negative ms;
    // the template literal renders the minus sign, so the key carries
    // separator + sign (two hyphens) — pinned, no normalization.
    assert_eq!(visit_key(&visit("g", -1)), "g--1");
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Domain sample (the members are an open string × signed-i64 domain,
    // so the corners are pinned): empty guid, zero, epoch boundary,
    // pre-epoch, both i64 extremes, guid with dash, unicode guid. The
    // unit equals the independent reference at every sample point.
    let cases: [(&str, i64); 8] = [
        ("", 0),
        ("", i64::MIN),
        ("g", i64::MAX),
        ("g", -1),
        ("guid", 0),
        ("a-b", 1_700_000_000_000),
        ("юникод", i64::MIN + 1),
        ("x", i64::MAX - 1),
    ];
    for (guid, ms) in cases {
        assert_eq!(visit_key(&visit(guid, ms)), reference_key(guid, ms));
    }
}

#[test]
fn purity_carrier_untouched_and_call_is_repeatable() {
    // The unit borrows the carrier (no mutation surface); the same
    // carrier yields the same key on repeated calls (the original is a
    // pure expression over two reads).
    let carrier = visit("abc", 42);
    let before = carrier.clone();
    let first = visit_key(&carrier);
    let second = visit_key(&carrier);
    assert_eq!(first, second);
    assert_eq!(carrier, before);
}

#[test]
fn domain_empty_guid_and_zero_ms_still_carry_separator() {
    // Both members at their empty/zero corner: the literal separator is
    // present regardless (template literals do not drop empty parts).
    assert_eq!(visit_key(&visit("", 0)), "-0");
}

#[test]
fn security_extreme_members_produce_no_panic_and_preserve_members() {
    // i64 extremes and a guid carrying separators/space/tab: no panic
    // (the composition cannot fail on &str/i64), and both member string
    // forms appear in the key verbatim (no truncation, no escaping).
    let key = visit_key(&visit("a b\tc", i64::MIN));
    assert!(key.starts_with("a b\tc-"));
    assert!(key.ends_with(&i64::MIN.to_string()));
    assert!(!key.is_empty());
}

#[test]
fn family_repeat_key_contract_distinct_visits_distinct_keys() {
    // Family pin (consumer `renderVisits` `:733` — the lit `repeat` key
    // function): the key is the visit identity inside the rendered list;
    // distinct (guid, ms) pairs in the observed domain yield distinct
    // keys, and the separator literal is `-` between the member forms.
    let a = visit_key(&visit("v1", 100));
    let b = visit_key(&visit("v2", 100));
    let c = visit_key(&visit("v1", 101));
    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_eq!(a, "v1-100");
    assert_eq!(b, "v2-100");
    assert_eq!(c, "v1-101");
}
