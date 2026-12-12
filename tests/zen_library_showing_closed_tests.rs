// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::{Cell, RefCell};

use rewritten_rust::zen::library::showing_closed;

/// Independent reference model: the argument pair the predicate must
/// receive, checked against the pinned literals — a distinct code path
/// from the unit's body. Owned `String`s are recorded because the seam
/// is an `Fn` (read-only predicate, mirroring the original
/// `isFilterActive`, which reads filter state without mutating it):
/// borrowed argument references cannot escape the closure body.
fn reference_receives_pinned_pair(seen: &[(String, String)]) -> bool {
    seen.len() == 1 && seen[0].0 == "source" && seen[0].1 == "closed"
}

#[test]
fn unit_true_when_seam_reports_filter_active() {
    assert!(showing_closed(|_group, _option| true));
}

#[test]
fn unit_false_when_seam_reports_filter_inactive() {
    assert!(!showing_closed(|_group, _option| false));
}

#[test]
fn behavioral_literals_pinned_source_closed() {
    // The original binds both arguments verbatim at this position; the
    // projection pins them inside the unit's body (B038 `active_types`
    // kind-literal precedent). Independent reference: the recorded pair.
    let seen: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    let result = showing_closed(|group, option| {
        seen.borrow_mut()
            .push((group.to_string(), option.to_string()));
        true
    });
    assert!(result);
    let recorded = seen.borrow();
    assert!(reference_receives_pinned_pair(&recorded));
}

#[test]
fn behavioral_return_value_passed_through_unmodified() {
    // The JS `return` of the call is exact: for every seam behavior in a
    // small domain, the unit equals the seam's own answer for the pinned
    // pair (the independent reference computes it directly).
    let seams: [fn(&str, &str) -> bool; 3] = [
        |_group, _option| true,
        |_group, _option| false,
        |group, option| group == "source" && option == "closed",
    ];
    for seam in seams {
        assert_eq!(showing_closed(seam), seam("source", "closed"));
    }
}

#[test]
fn edge_seam_invoked_exactly_once() {
    // The getter body is a single call expression — no loop, no short-
    // circuit, no second evaluation anywhere in the unit. Interior
    // mutability keeps the seam an `Fn` (read-only predicate contract).
    let calls = Cell::new(0usize);
    let result = showing_closed(|_group, _option| {
        calls.set(calls.get() + 1);
        true
    });
    assert!(result);
    assert_eq!(calls.get(), 1);
}

#[test]
fn family_q1598_filter_state_stays_with_the_seam() {
    // Q1598 `isFilterActive` (reading `activeFilters`) is not yet
    // ported: the unit holds no filter state of its own — the result is
    // fully determined by the injected predicate, so two seams can only
    // differ through their answers, never through hidden state.
    let always_closed = |group: &str, option: &str| group == "source" && option == "closed";
    let never_closed = |_group: &str, _option: &str| false;
    assert!(showing_closed(always_closed));
    assert!(!showing_closed(never_closed));
}

#[test]
fn security_pure_no_state_same_seam_same_result() {
    // Pure forwarding: no state, no DOM, no FFI at this position — a
    // stateless seam yields the same result on every call, and the unit
    // itself keeps nothing between calls.
    let stateless = |_group: &str, _option: &str| true;
    assert_eq!(showing_closed(stateless), showing_closed(stateless));
    assert!(showing_closed(stateless));
}
