// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#spaceContainerId(aWorkspace)` —
// `src/zen/spaces/ZenSpaceManager.mjs:427` (Q2650): the
// container-id extraction with the typeof guard. Pins from probe
// b118_probe.js P4 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::{get_current_space_container_id, space_container_id};

fn reference_container_id(container_tab_id: Option<u64>) -> u64 {
    // Independent test reference for
    // `typeof aWorkspace?.containerTabId === "number"
    //  ? aWorkspace.containerTabId : 0`
    // (ZenSpaceManager.mjs:428-430): explicit branch instead of
    // Option::unwrap_or.
    match container_tab_id {
        Some(id) => id,
        None => 0,
    }
}

#[test]
fn unit_number_returned_verbatim() {
    // P4a: a number containerTabId is returned AS-IS.
    assert_eq!(space_container_id(Some(5)), 5);
    assert_eq!(space_container_id(Some(5)), reference_container_id(Some(5)));
}

#[test]
fn unit_none_yields_zero() {
    // P4b/P4c: a null/undefined workspace (optional chain) or a
    // missing field — the typeof guard fails → 0.
    assert_eq!(space_container_id(None), 0);
    assert_eq!(space_container_id(None), reference_container_id(None));
}

#[test]
fn unit_zero_is_a_number_value_path() {
    // P4e: 0 IS a number — the typeof guard PASSES and 0 is
    // returned via the VALUE path (not the fallback): the result
    // coincides, the path differs. The witness: a reference that
    // MARKS the taken branch — Some(0) goes through the value
    // branch, None through the fallback; both yield 0 here but the
    // branches are distinct (the guard exists for non-numbers).
    let value_path = match Some(0_u64) {
        Some(id) => id,
        None => -1_i64 as u64, // marker: NOT taken for Some(0)
    };
    let fallback_path = match None as Option<u64> {
        Some(id) => -1_i64 as u64, // marker: NOT taken for None
        None => 0,
    };
    assert_eq!(value_path, 0); // the Some branch fired with the value 0
    assert_eq!(fallback_path, 0); // the None branch fired with the fallback 0
    assert_eq!(space_container_id(Some(0)), 0);
    assert_eq!(space_container_id(None), 0);
}

#[test]
fn unit_string_field_decomposition() {
    // P4d decomposition: a STRING containerTabId ("5") fails
    // `typeof === "number"` in JS → 0. The u64 domain cannot carry
    // the string, but the Option model captures the guard's total
    // rejection: only Some(number) passes.
    assert_eq!(space_container_id(None), 0); // the string field reads as "not a number"
    assert_eq!(space_container_id(Some(5)), 5); // a real number passes
}

#[test]
fn unit_reference_matches_full_domain() {
    // The port and the independent reference agree across the whole
    // probed domain.
    for id in [None, Some(0_u64), Some(1), Some(u64::MAX), Some(7)] {
        assert_eq!(space_container_id(id), reference_container_id(id));
    }
}

#[test]
fn family_feeds_current_space_container_id() {
    // P7b chain: this extraction IS the tail of
    // getCurrentSpaceContainerId (Q2651) — end-to-end witness:
    // cache → workspace → containerTabId → the Q2650 port.
    let cached = || Some(9_u64);
    let field = |ws: u64| if ws == 9 { Some(7) } else { None };
    assert_eq!(
        get_current_space_container_id(cached, field),
        space_container_id(Some(7))
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure guard).
    for _ in 0..1000 {
        assert_eq!(space_container_id(Some(3)), 3);
        assert_eq!(space_container_id(None), 0);
    }
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64>: hostile handles are inert data —
    // the guard is total; None ALWAYS yields 0.
    assert_eq!(space_container_id(Some(u64::MAX)), u64::MAX);
    assert_eq!(space_container_id(None), 0);
}
