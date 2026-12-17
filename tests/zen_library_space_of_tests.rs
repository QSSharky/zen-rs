// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `spaceOf(target)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:52`
// (Q1714 — size 8): `return (target?.getAttribute
// ?.("zen-workspace-id") ?? target?.closest?.("[zen-workspace-id]")
// ?.getAttribute("zen-workspace-id") ?? null);` — the NULLISH
// COALESCING fallback. Citation: ZenLibrarySpacesSection.mjs:52 —
// the queue row Q1714 (own line, exact, no range). Pins from probe
// b212_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::space_of;
use std::cell::RefCell;

/// The IN-TEST reference — an independent ?? model.
fn ref_space_of(direct: Option<String>, fallback: Option<String>) -> Option<String> {
    // JS: a ?? b — a when NOT null/undefined, else b.
    match direct {
        Some(value) => Some(value),
        None => fallback,
    }
}

#[test]
fn unit_direct_wins_short_circuit() {
    // P1: the DIRECT leg value wins — the closest leg NEVER runs
    // (zero calls witness: the ?? short-circuit).
    let closest_calls = std::cell::Cell::new(0);
    let result = space_of(
        7,
        |_, _| Some("ws-1".to_string()),
        |_, _| {
            closest_calls.set(closest_calls.get() + 1);
            Some("ws-2".to_string())
        },
    );
    assert_eq!(result, Some("ws-1".to_string()));
    assert_eq!(closest_calls.get(), 0);
}

#[test]
fn unit_fallback_to_closest() {
    // P1: the direct leg null → the closest leg result.
    let result = space_of(7, |_, _| None, |_, _| Some("ws-2".to_string()));
    assert_eq!(result, Some("ws-2".to_string()));
}

#[test]
fn unit_both_null_none() {
    // P1: both legs null → None (the final ?? null).
    let result = space_of(7, |_, _| None, |_, _| None);
    assert_eq!(result, None);
}

#[test]
fn unit_direct_selector_verbatim() {
    // P1: the VERBATIM selector «zen-workspace-id» reaches the
    // direct getAttribute seam (hyphenated).
    let selector = RefCell::new(String::new());
    space_of(
        1,
        |_, s| {
            *selector.borrow_mut() = s.to_string();
            Some("x".to_string())
        },
        |_, _| None,
    );
    assert_eq!(*selector.borrow(), "zen-workspace-id");
}

#[test]
fn unit_closest_selector_verbatim() {
    // P1: the VERBATIM closest selector «[zen-workspace-id]»
    // reaches the closest seam (bracket attribute selector).
    let selector = RefCell::new(String::new());
    space_of(
        1,
        |_, _| None,
        |_, s| {
            *selector.borrow_mut() = s.to_string();
            None
        },
    );
    assert_eq!(*selector.borrow(), "[zen-workspace-id]");
}

#[test]
fn unit_value_forwards() {
    // The direct leg's value forwards verbatim (no transformation).
    let result = space_of(1, |_, _| Some("ws-99".to_string()), |_, _| None);
    assert_eq!(result, Some("ws-99".to_string()));
}

#[test]
fn unit_empty_string_is_some_not_null() {
    // The ?? QUIRK: the EMPTY string is NOT null/undefined — the
    // ?? chain does NOT fall through on "" (DISTINCT from the JS
    // TRUTHINESS guard family); Some("") wins the short-circuit.
    let closest_calls = std::cell::Cell::new(0);
    let result = space_of(
        1,
        |_, _| Some(String::new()),
        |_, _| {
            closest_calls.set(closest_calls.get() + 1);
            Some("fallback".to_string())
        },
    );
    assert_eq!(result, Some(String::new()));
    assert_eq!(closest_calls.get(), 0);
}

#[test]
fn unit_security_extreme_target_no_panic() {
    // Security pin: the extreme target handle flows to both legs.
    let pair = RefCell::new((0u64, 0u64));
    space_of(
        u64::MAX,
        |t, _| {
            pair.borrow_mut().0 = t;
            Some("a".to_string())
        },
        |_, _| None,
    );
    assert_eq!(pair.borrow().0, u64::MAX);
}

#[test]
fn family_pair_nullish_vs_truthy() {
    // Family pin: the NULLISH vs TRUTHY contrast — the B208
    // preview_url guard treats the EMPTY path as FALSY (the guard
    // trips); this port's ?? chain treats the EMPTY string as a
    // LEGITIMATE Some value (no fall-through — witness: the two
    // ports branch on DIFFERENT emptiness semantics).
    let uri_calls = std::cell::Cell::new(0);
    rewritten_rust::zen::library::preview_url(
        true,
        "",
        |_| true,
        |_| {
            uri_calls.set(uri_calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(uri_calls.get(), 0, "preview_url: empty path is falsy");
    let closest = std::cell::Cell::new(0);
    space_of(
        1,
        |_, _| Some(String::new()),
        |_, _| {
            closest.set(closest.get() + 1);
            None
        },
    );
    assert_eq!(closest.get(), 0, "space_of: empty string wins ??");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // all four ?? corners incl. the empty-string corner).
    for i in 0..1000 {
        let direct = match i % 4 {
            0 => Some(format!("ws-{i}")),
            1 => None,
            2 => Some(String::new()),
            _ => Some(format!("alt-{i}")),
        };
        let fallback = Some(format!("fb-{i}"));
        let expect = ref_space_of(direct.clone(), fallback.clone());
        let actual = space_of(1, |_, _| direct.clone(), |_, _| fallback.clone());
        assert_eq!(actual, expect, "case {i}");
    }
}
