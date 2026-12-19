// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `ofProfile` predicate —
// `src/zen/migration/ZenMigrationUtils.sys.mjs:407` (Q1974 — concise
// arrow, size -1): `(entry.profile ?? kArcDefaultProfile) ===
// profileId`. The JS `??` substitutes the default for null/undefined
// ONLY — the empty string is NOT replaced (the ?? vs || distinction).
// The closure captures `profileId` (the filterArcPlan scope) — ported
// as the free-function parameter. Pins from probe b345_probe.js
// OP1–OP8 (Node host-language reimplementation; NOT original-code
// runs). Family: B345 ZenMigrationUtils helpers (the in-family leg of
// `filter_arc_plan` Q1973).
use rewritten_rust::zen::migration::lib::of_profile;

/// The shared run-helper — the signature mirrors the port
/// argument-for-argument (the B270 class: the helper's argument order
/// is structurally guaranteed).
fn run_of_profile(entry_profile: Option<&str>, profile_id: &str) -> bool {
    of_profile(entry_profile, profile_id)
}

// OP1: the profile matches the id.
#[test]
fn unit_main_behavior() {
    assert!(run_of_profile(Some("Default"), "Default"));
}

// OP2/OP7: the profile is absent (null/undefined) — the ?? nullish
// substitution brings in the default, which then matches "Default".
#[test]
fn unit_nullish_substitution_default() {
    assert!(run_of_profile(None, "Default"));
}

// OP3: the profile is absent but the id is OTHER — the substituted
// default does not match (no match).
#[test]
fn behavioral_domain_reference_concrete() {
    assert!(run_of_profile(Some("P1"), "P1"));
    assert!(!run_of_profile(Some("P1"), "P2"));
}

// OP3 (absent side): the substituted default vs an other id — no
// match.
#[test]
fn behavioral_domain_reference_nullish() {
    assert!(!run_of_profile(None, "Other"));
}

// OP6 — the ?? QUIRK: the EMPTY string is NOT replaced (only
// null/undefined are); "" === "Default" is FALSE (the ?? vs ||
// distinction — with || the empty string would have been substituted
// and the call would have returned true).
#[test]
fn edge_nullish_empty_not_replaced() {
    assert!(!run_of_profile(Some(""), "Default"));
}

// OP6-contrast: the empty string stays empty and matches an EMPTY
// profileId — the substitution did not fire.
#[test]
fn edge_falsy_empty() {
    assert!(run_of_profile(Some(""), ""));
}

// Family contrast: a concrete profile does not match the default.
#[test]
fn family_contrast() {
    assert!(!run_of_profile(Some("P1"), "Default"));
}

// OP8: purity — 1000 deterministic calls over the whole profile
// domain (no hidden state).
#[test]
fn purity_1000_calls() {
    for i in 0..1000 {
        let profiles: [Option<&str>; 5] = [None, Some(""), Some("Default"), Some("P1"), None];
        let p = profiles[i % 5];
        let first = run_of_profile(p, "Default");
        let second = run_of_profile(p, "Default");
        assert_eq!(first, second);
    }
}
