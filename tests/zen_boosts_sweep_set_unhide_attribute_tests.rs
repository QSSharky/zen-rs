// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: the `forEach` statement of
// `tempShowZappedElement` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:366` (Q0682 — size 3):
// `querySelectorAll(selector).forEach(element => {
// element.setAttribute("zen-zap-unhide", "true"); })` — the
// Q2727 forEach-STATEMENT precedent (the loop inside the port;
// u64 element handles; the document HOST-SIDE). Pins from probe
// b303_probe.js U2a-U2c (18/18; Node v24 host-language
// reimplementation with deterministic mocks).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::sweep_set_unhide_attribute;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the query seam logs + returns the fixed
/// element list; the set_attribute seam logs (element, attr,
/// value).
fn run_mocked(log: &RefCell<Vec<String>>, selector: &str, elements: &[u64]) {
    sweep_set_unhide_attribute(
        selector,
        |s| {
            log.borrow_mut().push(format!("query:{s}"));
            elements.to_vec()
        },
        |e, a, v| {
            log.borrow_mut().push(format!("set:{e}:{a}:{v}"));
        },
    );
}

// T1 (U2a) — 3 элемента → 3 set-ноги в порядке списка, литералы
// точны.
#[test]
fn unit_three_elements_in_order() {
    let log = new_leg_log();
    run_mocked(&log, ".sel", &[7, 8, 9]);
    assert_legs(
        &log,
        &[
            "query:.sel",
            "set:7:zen-zap-unhide:true",
            "set:8:zen-zap-unhide:true",
            "set:9:zen-zap-unhide:true",
        ],
    );
}

// T2 (U2b) — пустой список → НОЛЬ set-ног (query ОДИН).
#[test]
fn behavioral_empty_list_zero_legs() {
    let log = new_leg_log();
    run_mocked(&log, ".sel", &[]);
    assert_legs(&log, &["query:.sel"]);
}

// T3 (U2c) — selector едет в query-шов VERBATIM (спецсимволы).
#[test]
fn behavioral_selector_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, ".cls:hover", &[]);
    assert_legs(&log, &["query:.cls:hover"]);
}

// T4 — query РОВНО ОДИН вызов (даже при непустом списке).
#[test]
fn behavioral_query_single_call() {
    let log = new_leg_log();
    run_mocked(&log, ".sel", &[1, 2, 3]);
    let queries = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("query:"))
        .count();
    assert_eq!(queries, 1, "the query seam fired more than once");
}

// T5 — литеральный пин: «zen-zap-unhide» + «true» (:367).
#[test]
fn unit_literal_pin() {
    let log = new_leg_log();
    run_mocked(&log, ".sel", &[1]);
    assert_legs(&log, &["query:.sel", "set:1:zen-zap-unhide:true"]);
}

// T6 — один элемент → ровно одна set-нога.
#[test]
fn behavioral_single_element() {
    let log = new_leg_log();
    run_mocked(&log, ".sel", &[42]);
    let sets = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("set:"))
        .count();
    assert_eq!(sets, 1);
}

// T7 — the PURITY: список ×1000 — идентичные ноги.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, ".sel", &[5, 6]);
        log.into_inner()
    });
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[0], "query:.sel");
    assert_eq!(legs[2], "set:6:zen-zap-unhide:true");
}
