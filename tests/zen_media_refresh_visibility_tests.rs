// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::refresh_visibility;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_single_delegation_one_call() {
    // The original body is a single delegation —
    // `this.setHidden(!this.shouldBeVisible);` — and nothing else.
    let calls = Cell::new(0u32);
    refresh_visibility(true, |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_negation_passed_verbatim() {
    // The `!` belongs to the ported body: the seam must receive the
    // exact negation of the input (identity pin on the bool).
    let seen = Cell::new(true);
    refresh_visibility(true, |v| seen.set(v));
    assert_eq!(seen.get(), false);
    let seen = Cell::new(false);
    refresh_visibility(false, |v| seen.set(v));
    assert_eq!(seen.get(), true);
}

#[test]
fn domain_exhaustive_bool_scan() {
    // Exhaustive domain (bool: exactly two values) against a truth
    // table written independently of the port: (input -> seam arg).
    for (input, expected) in [(true, false), (false, true)] {
        let calls = Cell::new(0u32);
        let seen = Cell::new(!expected);
        refresh_visibility(input, |v| {
            calls.set(calls.get() + 1);
            seen.set(v);
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(seen.get(), expected);
    }
}

#[test]
fn edge_no_coercion_exact_values() {
    // The port performs no arithmetic and no truthiness coercion:
    // the seam sees exactly the negated bool, once. (JS would coerce
    // any truthy/falsy value; the port's bool domain pins the two
    // legal inputs at the boundary.)
    for &input in &[true, false] {
        let mut seen = Vec::new();
        refresh_visibility(input, |v| seen.push(v));
        assert_eq!(seen, vec![!input]);
    }
}

#[test]
fn purity_repeated_invocations_independent() {
    // No hidden state: each invocation delegates exactly once with
    // its own negated input; repeated calls do not accumulate.
    let calls = Cell::new(0u32);
    let first = Cell::new(true);
    refresh_visibility(true, |v| {
        calls.set(calls.get() + 1);
        first.set(v);
    });
    refresh_visibility(false, |v| {
        calls.set(calls.get() + 1);
        assert_eq!(v, true);
    });
    assert_eq!(calls.get(), 2);
    assert_eq!(first.get(), false);
}

#[test]
fn family_single_position_delegation() {
    // Measured family: one definition position (:164). Consumers:
    // `:161` (inside `#onPipModeChange`), `:211` (inside
    // `onTabSelect`'s 500 ms reappear timeout), `:530`/`:693`
    // (controller-side `card.refreshVisibility()`). The oracle below
    // models the delegation independently: whatever the caller
    // context, the body contributes exactly the negated input to the
    // seam.
    fn oracle_sees(call_site: u32, input: bool) -> (u32, bool) {
        (call_site, !input)
    }
    assert_eq!(oracle_sees(161, true), (161, false));
    assert_eq!(oracle_sees(693, false), (693, true));
    let mut seen = Vec::new();
    refresh_visibility(true, |v| seen.push(v));
    assert_eq!(seen, vec![false]);
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: the refresher itself never panics for any input.
    for &input in &[true, false] {
        refresh_visibility(input, |_| {});
    }
    // Unwind: a seam panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| {
        refresh_visibility(true, |_| panic!("seam failure"));
    }));
    assert!(result.is_err());
}
