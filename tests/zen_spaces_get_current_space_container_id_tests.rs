// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getCurrentSpaceContainerId()` —
// `src/zen/spaces/ZenSpaceManager.mjs:433` (Q2651): the delegation
// chain cache → workspace → containerTabId → typeof-guard. Pins
// from probe b118_probe.js P5 (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::{get_current_space_container_id, space_container_id};

#[test]
fn unit_cached_workspace_yields_id() {
    // P5a: the cache returns a workspace whose containerTabId is a
    // number — the id comes back verbatim.
    let got = get_current_space_container_id(
        || Some(4_u64),
        |ws| {
            if ws == 4 {
                Some(7)
            } else {
                None
            }
        },
    );
    assert_eq!(got, 7);
}

#[test]
fn unit_null_cache_yields_zero() {
    // P5b: getActiveWorkspaceFromCache → null — the optional chain
    // in #spaceContainerId yields undefined → the guard fails → 0.
    let got = get_current_space_container_id(|| None, |ws| Some(ws));
    assert_eq!(got, 0);
}

#[test]
fn unit_workspace_without_id_yields_zero() {
    // The workspace exists but the containerTabId field is missing
    // (undefined) — the guard fails → 0.
    let got = get_current_space_container_id(|| Some(5_u64), |_| None);
    assert_eq!(got, 0);
}

#[test]
fn unit_zero_id_value_path() {
    // containerTabId === 0 — a number: the guard PASSES, 0 returns
    // via the value path (the P4e witness through the chain).
    let got = get_current_space_container_id(
        || Some(6_u64),
        |ws| {
            if ws == 6 {
                Some(0)
            } else {
                None
            }
        },
    );
    assert_eq!(got, 0);
}

#[test]
fn unit_seam_counts_exactly_once() {
    // The cache is read EXACTLY once and the field read happens
    // exactly once per cached workspace (no double lookup).
    let cache_reads = std::cell::Cell::new(0_usize);
    let field_reads = std::cell::Cell::new(0_usize);
    let got = get_current_space_container_id(
        || {
            cache_reads.set(cache_reads.get() + 1);
            Some(1_u64)
        },
        |ws| {
            field_reads.set(field_reads.get() + 1);
            Some(ws)
        },
    );
    assert_eq!(got, 1);
    assert_eq!(cache_reads.get(), 1);
    assert_eq!(field_reads.get(), 1);
    // The null-cache path: the field read NEVER happens.
    let null_field_reads = std::cell::Cell::new(0_usize);
    get_current_space_container_id(
        || None,
        |ws| {
            null_field_reads.set(null_field_reads.get() + 1);
            Some(ws)
        },
    );
    assert_eq!(null_field_reads.get(), 0);
}

#[test]
fn family_chains_the_container_id_port() {
    // P7b chain: the typeof-guard/fallback step IS the Q2650 port —
    // end-to-end witness: the chain result equals the standalone
    // extraction applied to the same field value.
    let cached = || Some(2_u64);
    let field = |ws: u64| if ws == 2 { Some(9) } else { None };
    assert_eq!(
        get_current_space_container_id(cached, field),
        space_container_id(Some(9))
    );
    // The null-cache path equals the standalone None extraction.
    assert_eq!(
        get_current_space_container_id(|| None, |ws| Some(ws)),
        space_container_id(None)
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure chain).
    for _ in 0..1000 {
        assert_eq!(
            get_current_space_container_id(|| Some(3_u64), |ws| Some(ws)),
            3
        );
        assert_eq!(get_current_space_container_id(|| None, |ws| Some(ws)), 0);
    }
}

#[test]
fn security_no_surface() {
    // The domain is Option/u64 seams: hostile handles are inert
    // data; the chain is total; every path yields a defined id.
    assert_eq!(
        get_current_space_container_id(|| Some(u64::MAX), |ws| Some(ws)),
        u64::MAX
    );
    assert_eq!(
        get_current_space_container_id(|| None, |_| Some(u64::MAX)),
        0
    );
}
