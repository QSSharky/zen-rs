// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get shouldHaveWorkspaces()` —
// `src/zen/spaces/ZenSpaceManager.mjs:759` (Q2673 — the gate-pair
// half of B221; the sibling `#afterLoadInit()` (Q2636, :226) is
// covered by zen_spaces_manager_after_load_init_tests.rs). The name
// is UNIQUE on the original side — the name-match confirms the row.
// Citations: ZenSpaceManager.mjs:759 — the queue row Q2673 (own
// line, exact, no range). Pins from probe b221_probe.js P2 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 14 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// S1-S9 pins fold into 8 tests.
use rewritten_rust::zen::spaces::should_have_workspaces;
use std::cell::{Cell, RefCell};

// S1: cache UNDEFINED -> chromeFlags-шейв вызван ОДИН раз; cache
// записан обратно (holder-запись, :760-766).
#[test]
fn s1_cache_miss_computes_and_writes() {
    let calls = Cell::new(0u32);
    let mut cache: Option<i64> = None;
    let r = should_have_workspaces(
        &mut cache,
        || {
            calls.set(calls.get() + 1);
            3
        },
        1,
        2,
        |_| false,
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(cache, Some(1)); // 3 & 1 = 1 truthy -> cache = 1
    assert!(r);
}

// S2: cache DEFINED -> chromeFlags-шейв НЕ вызван (cache-once).
#[test]
fn s2_cache_hit_no_recompute() {
    let calls = Cell::new(0u32);
    let mut cache: Option<i64> = Some(1);
    let r = should_have_workspaces(
        &mut cache,
        || {
            calls.set(calls.get() + 1);
            3
        },
        1,
        2,
        |_| false,
    );
    assert_eq!(calls.get(), 0);
    assert!(r);
}

// S3: битовая маска — a truthy -> cache = a; a=0 + b truthy -> b;
// оба 0 -> 0 (:765-766 — три вычисления).
#[test]
fn s3_bitmask_computation() {
    let compute = |flags: i64, tf: i64, mf: i64| -> Option<i64> {
        let mut cache: Option<i64> = None;
        should_have_workspaces(&mut cache, move || flags, tf, mf, |_| false);
        cache
    };
    assert_eq!(compute(3, 1, 2), Some(1)); // toolbar hit wins
    assert_eq!(compute(2, 1, 2), Some(2)); // menubar fallback
    assert_eq!(compute(0, 1, 2), Some(0)); // both zero
}

// S4: cached 0 -> return FALSE; атрибут НЕ читается (&&
// short-circuit, :769-770).
#[test]
fn s4_zero_cache_false_and_attribute_not_read() {
    let attr_reads = Cell::new(0u32);
    let mut cache: Option<i64> = Some(0);
    let r = should_have_workspaces(
        &mut cache,
        || 3,
        1,
        2,
        |_| {
            attr_reads.set(attr_reads.get() + 1);
            true
        },
    );
    assert!(!r);
    assert_eq!(attr_reads.get(), 0);
}

// S5: cached truthy + taskbartab FALSE -> TRUE; имя атрибута
// VERBATIM (:770).
#[test]
fn s5_attribute_name_verbatim_and_result() {
    let name = RefCell::new(String::new());
    let mut cache: Option<i64> = Some(1);
    let r = should_have_workspaces(
        &mut cache,
        || 3,
        1,
        2,
        |n| {
            name.replace(n.to_string());
            false
        },
    );
    assert!(r);
    assert_eq!(*name.borrow(), "taskbartab");
}

// S6: cached truthy + taskbartab TRUE -> FALSE.
#[test]
fn s6_taskbartab_present_false() {
    let mut cache: Option<i64> = Some(2);
    let r = should_have_workspaces(&mut cache, || 3, 1, 2, |_| true);
    assert!(!r);
}

// S7: cache-once через два вызова — хост переносит cache; второй
// НЕ пересчитывает.
#[test]
fn s7_cache_stable_across_calls() {
    let calls = Cell::new(0u32);
    let mut host_cache: Option<i64> = None;
    should_have_workspaces(
        &mut host_cache,
        || {
            calls.set(calls.get() + 1);
            1
        },
        1,
        2,
        |_| false,
    );
    let first = host_cache;
    let r2 = should_have_workspaces(
        &mut host_cache,
        || {
            calls.set(calls.get() + 1);
            1
        },
        1,
        2,
        |_| false,
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(host_cache, first);
    assert!(r2);
}

// S8: PURE — два прогона с одинаковым cache идентичны + menubar-only
// cache=2 TRUTHY (S8+S9 пины).
#[test]
fn s8_pure_and_menubar_truthy() {
    let mut c1: Option<i64> = Some(1);
    let mut c2: Option<i64> = Some(1);
    let r1 = should_have_workspaces(&mut c1, || 9, 1, 2, |_| false);
    let r2 = should_have_workspaces(&mut c2, || 9, 1, 2, |_| false);
    assert_eq!(r1, r2);
    // menubar-only (S9): cache = 2 — truthy домейн.
    let mut c3: Option<i64> = Some(2);
    assert!(should_have_workspaces(&mut c3, || 3, 1, 2, |_| false));
}
