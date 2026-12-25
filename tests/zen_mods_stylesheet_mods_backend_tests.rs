// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #modsBackend()` —
// `src/zen/mods/ZenMods.mjs:43` (Q2001 — size 8): the lazy
// getter — the caller-held cache design + the falsy-cached
// re-acquire DIVERGENCE (RECORDED: the JS `!` truthiness check
// vs the port None-check — XPCOM handles are truthy by
// construction). Citation: ZenMods.mjs:43 — the queue row Q2001
// (own line, exact, no range). Pins from probe b204_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code
// runs). Size 8 <= 20 — the basic floor (7 tests).
use rewritten_rust::zen::mods::mods_backend;

/// The port run — the cache holder + the acquire seam.
fn run_backend(cached: &mut Option<u64>, acquire_count: &mut u32, answer: u64) -> u64 {
    mods_backend(cached, || {
        *acquire_count += 1;
        answer
    })
}

/// Independent test reference for the original getter
/// (ZenMods.mjs:43-50): the absent leg assigns the service
/// handle; the present leg answers the cache. The port models
/// None (= null) ONLY — the falsy-cached re-acquire leg is a
/// RECORDED divergence (unreachable: XPCOM service handles are
/// objects).
fn reference_backend(cached: &mut Option<u64>, acquire_count: &mut u32, answer: u64) -> u64 {
    match cached {
        None => {
            *acquire_count += 1;
            *cached = Some(answer);
            answer
        }
        Some(handle) => *handle,
    }
}

#[test]
fn unit_empty_cache_acquires() {
    let mut cached: Option<u64> = None;
    let mut acquires = 0;
    let handle = run_backend(&mut cached, &mut acquires, 7);
    assert_eq!(handle, 7);
    assert_eq!(acquires, 1);
    assert_eq!(cached, Some(7));
}

#[test]
fn unit_populated_cache_answers() {
    let mut cached: Option<u64> = Some(42);
    let mut acquires = 0;
    let handle = run_backend(&mut cached, &mut acquires, 7);
    assert_eq!(handle, 42);
    assert_eq!(acquires, 0);
    assert_eq!(cached, Some(42));
}

#[test]
fn unit_acquire_called_once_across_calls() {
    let mut cached: Option<u64> = None;
    let mut acquires = 0;
    let first = run_backend(&mut cached, &mut acquires, 7);
    let second = run_backend(&mut cached, &mut acquires, 99);
    assert_eq!(first, 7);
    assert_eq!(second, 7);
    assert_eq!(acquires, 1);
}

#[test]
fn unit_zero_handle_recorded_divergence() {
    // The JS `!this.#_modsBackend` truthiness leg would RE-ACQUIRE
    // on a falsy cached value; the port models None ONLY — the
    // Some(0) answer rides (the DIVERGENCE recorded — the
    // unreachable XPCOM domain).
    let mut cached: Option<u64> = Some(0);
    let mut acquires = 0;
    let handle = run_backend(&mut cached, &mut acquires, 7);
    assert_eq!(handle, 0);
    assert_eq!(acquires, 0);
}

#[test]
fn unit_reference_matrix() {
    // The port answers equal the independent reference across the
    // cache states.
    for (start, answer) in [
        (None, 7u64),
        (Some(42), 7),
        (Some(0), 7),
        (Some(u64::MAX), 3),
    ] {
        let mut port_cache = start;
        let mut port_acquires = 0;
        let port = run_backend(&mut port_cache, &mut port_acquires, answer);
        let mut ref_cache = start;
        let mut ref_acquires = 0;
        let reference = reference_backend(&mut ref_cache, &mut ref_acquires, answer);
        assert_eq!(port, reference);
        assert_eq!(port_cache, ref_cache);
        assert_eq!(port_acquires, ref_acquires);
    }
}

#[test]
fn unit_cache_mutated_in_place() {
    let mut cached: Option<u64> = None;
    let mut acquires = 0;
    assert_eq!(run_backend(&mut cached, &mut acquires, 5), 5);
    // The caller's holder reflects the acquired handle (the JS
    // instance-field assignment mirrors).
    assert_eq!(cached, Some(5));
}

#[test]
fn unit_independent_caches() {
    // Two holders do not interfere (the per-instance cache
    // semantics — the JS field is per-instance).
    let mut first: Option<u64> = None;
    let mut second: Option<u64> = None;
    let mut acquires = 0;
    assert_eq!(run_backend(&mut first, &mut acquires, 1), 1);
    assert_eq!(run_backend(&mut second, &mut acquires, 2), 2);
    assert_eq!(acquires, 2);
    assert_eq!(first, Some(1));
    assert_eq!(second, Some(2));
}
