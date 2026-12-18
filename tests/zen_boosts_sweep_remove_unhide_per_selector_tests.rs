// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: the INNER `forEach` statement of
// `tempHideZappedElement` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:377` (Q0685 — size 3):
// `querySelectorAll(selector).forEach(element => {
// element.removeAttribute("zen-zap-unhide"); })` — the
// single-selector sweep. Pins from probe b303_probe.js U4a-U4d
// (18/18; Node v24 host-language reimplementation with
// deterministic mocks). The Q2727 forEach-STATEMENT precedent:
// the loop inside the port; u64 element handles; the document
// HOST-SIDE. NOTE: the body shape is NEAR to
// sweep_remove_unhide_attributes (Q0684) by construction — the
// two JS rows overlap textually; both ports are faithful.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::sweep_remove_unhide_per_selector;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the query seam logs + returns the fixed
/// element list; the remove_attribute seam logs (element, attr —
/// ONE argument).
fn run_mocked(log: &RefCell<Vec<String>>, selector: &str, elements: &[u64]) {
    sweep_remove_unhide_per_selector(
        selector,
        |s| {
            log.borrow_mut().push(format!("query:{s}"));
            elements.to_vec()
        },
        |e, a| {
            log.borrow_mut().push(format!("remove:{e}:{a}"));
        },
    );
}

// T1 (U4a) — элементы → remove-ноги в порядке списка.
#[test]
fn unit_elements_in_order() {
    let log = new_leg_log();
    run_mocked(&log, ".a", &[3, 4]);
    assert_legs(
        &log,
        &[
            "query:.a",
            "remove:3:zen-zap-unhide",
            "remove:4:zen-zap-unhide",
        ],
    );
}

// T2 (U4b) — пустой список → НОЛЬ remove-ног (query ОДИН).
#[test]
fn behavioral_empty_list_zero_legs() {
    let log = new_leg_log();
    run_mocked(&log, ".a", &[]);
    assert_legs(&log, &["query:.a"]);
}

// T3 (U4c) — selector (включая «») едет VERBATIM.
#[test]
fn behavioral_selector_verbatim_empty() {
    let log = new_leg_log();
    run_mocked(&log, "", &[]);
    assert_legs(&log, &["query:"]);
}

// T4 (U4d) — query РОВНО ОДИН вызов.
#[test]
fn behavioral_query_single_call() {
    let log = new_leg_log();
    run_mocked(&log, ".a", &[1, 2, 3]);
    let queries = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("query:"))
        .count();
    assert_eq!(queries, 1, "the query seam fired more than once");
}

// T5 — литеральный пин: «zen-zap-unhide» ОДИН аргумент (:378).
#[test]
fn unit_literal_pin() {
    let log = new_leg_log();
    run_mocked(&log, ".a", &[1]);
    assert_legs(&log, &["query:.a", "remove:1:zen-zap-unhide"]);
}

// T6 — один элемент → ровно одна remove-нога.
#[test]
fn behavioral_single_element() {
    let log = new_leg_log();
    run_mocked(&log, ".a", &[77]);
    let removes = log
        .borrow()
        .iter()
        .filter(|l| l.starts_with("remove:"))
        .count();
    assert_eq!(removes, 1);
}

// T7 — the PURITY: список ×1000 — идентичные ноги.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, ".a", &[8, 9]);
        log.into_inner()
    });
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[0], "query:.a");
    assert_eq!(legs[2], "remove:9:zen-zap-unhide");
}
