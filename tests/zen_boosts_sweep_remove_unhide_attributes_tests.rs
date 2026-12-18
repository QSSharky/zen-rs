// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: the OUTER `forEach` statement of
// `tempHideZappedElement` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:376` (Q0684 — size 5): the NESTED double
// loop over the HOST-SIDE temp-shown selector list; the inner
// statement is Q0685's own row. Pins from probe b303_probe.js
// U3a-U3c (18/18; Node v24 host-language reimplementation with
// deterministic mocks). The Q2727 forEach-STATEMENT precedent:
// the loops live inside the port; u64 element handles; the
// document HOST-SIDE.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::sweep_remove_unhide_attributes;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the query seam logs per selector and returns
/// a per-selector element list; the remove_attribute seam logs
/// (element, attr — ONE argument, the set-side differential).
fn run_mocked(log: &RefCell<Vec<String>>, selectors: &[&str]) {
    sweep_remove_unhide_attributes(
        selectors,
        |s| {
            log.borrow_mut().push(format!("query:{s}"));
            match s {
                ".a" => vec![1, 10],
                ".b" => vec![2, 10],
                _ => vec![],
            }
        },
        |e, a| {
            log.borrow_mut().push(format!("remove:{e}:{a}"));
        },
    );
}

// T1 (U3a) — 2 селектора × 2 элемента → 4 remove-ноги, вложенный
// порядок (за селектором — его элементы).
#[test]
fn unit_nested_order() {
    let log = new_leg_log();
    run_mocked(&log, &[".a", ".b"]);
    assert_legs(
        &log,
        &[
            "query:.a",
            "remove:1:zen-zap-unhide",
            "remove:10:zen-zap-unhide",
            "query:.b",
            "remove:2:zen-zap-unhide",
            "remove:10:zen-zap-unhide",
        ],
    );
}

// T2 (U3b) — пустой список → НОЛЬ ног, НОЛЬ query.
#[test]
fn behavioral_empty_list_zero_legs() {
    let log = new_leg_log();
    run_mocked(&log, &[]);
    assert_legs(&log, &[]);
}

// T3 (U3c) — remove-литерал ОДИН аргумент (removeAttribute — без
// значения; set-side дифференциал).
#[test]
fn behavioral_remove_literal_one_arg() {
    let log = new_leg_log();
    run_mocked(&log, &[".a"]);
    assert_legs(
        &log,
        &[
            "query:.a",
            "remove:1:zen-zap-unhide",
            "remove:10:zen-zap-unhide",
        ],
    );
}

// T4 — per-selector query: РОВНО по одному на члена списка, в
// порядке списка.
#[test]
fn behavioral_query_per_selector() {
    let log = new_leg_log();
    run_mocked(&log, &[".a", ".b"]);
    let legs = log.borrow();
    let queries: Vec<&String> = legs.iter().filter(|l| l.starts_with("query:")).collect();
    assert_eq!(queries.len(), 2);
    assert_eq!(queries[0], "query:.a");
    assert_eq!(queries[1], "query:.b");
}

// T5 — минимальная цепь: 1 селектор × 1 элемент.
#[test]
fn behavioral_minimal_chain() {
    let log = new_leg_log();
    run_mocked(&log, &[".b"]);
    // .b → [2, 10] — 2 элемента; минимальный одиночный кейс:
    let log2 = new_leg_log();
    sweep_remove_unhide_attributes(
        &[".z"],
        |_| vec![9],
        |e, a| {
            log2.borrow_mut().push(format!("remove:{e}:{a}"));
        },
    );
    assert_legs(&log2, &["remove:9:zen-zap-unhide"]);
    assert_eq!(log.borrow().len(), 3);
}

// T6 — порядок внешнего списка сохраняется (ноги группами по
// селектору).
#[test]
fn behavioral_outer_order_preserved() {
    let log = new_leg_log();
    run_mocked(&log, &[".b", ".a"]);
    let legs = log.borrow();
    assert_eq!(legs[0], "query:.b");
    assert_eq!(legs[3], "query:.a");
}

// T7 — the PURITY: вложенный список ×1000 — идентичные ноги.
#[test]
fn purity_1000_nested_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, &[".a", ".b"]);
        log.into_inner()
    });
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[0], "query:.a");
    assert_eq!(legs[5], "remove:10:zen-zap-unhide");
}
