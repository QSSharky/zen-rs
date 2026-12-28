// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onSearchInput(event)` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:146-158`
// (Q1669): the debounced search-input handler — the conditional
// previous-timer clear + the SEARCH_DEBOUNCE_MS = 250 delay + the
// commit decision (trim + strict !== guard). The timer mechanics are
// HOST-SIDE (B239); the port RECORDS the interaction descriptor.
// Pins from probe b267_probe.js (27/27 — Node host-language
// reimplementation).
use rewritten_rust::zen::library::sections::search_lifecycle::{
    on_search_input, SearchInputCommit, SearchInputDebounce, SEARCH_DEBOUNCE_MS,
};

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_prev_null_no_clear() {
    // S1: no pending timer — the clear leg is skipped (clear_prev None).
    let d = on_search_input("x", "y", None);
    assert_eq!(d.clear_prev, None);
}

#[test]
fn unit_prev_handle_verbatim() {
    // S2: the previous handle rides VERBATIM (clear_prev Some(5)).
    let d = on_search_input("x", "y", Some(5));
    assert_eq!(d.clear_prev, Some(5));
}

#[test]
fn unit_delay_verbatim_250() {
    // S3: the delay is SEARCH_DEBOUNCE_MS = 250 VERBATIM (the
    // port-owned const — the B227 precedent).
    let d = on_search_input("x", "y", None);
    assert_eq!(d.delay_ms, SEARCH_DEBOUNCE_MS);
    assert_eq!(d.delay_ms, 250);
}

#[test]
fn unit_trim_candidate() {
    // S5: the candidate is value.trim() ('  hello  ' -> 'hello') and
    // it DIFFERS from 'world'.
    let d = on_search_input("  hello  ", "world", None);
    assert_eq!(d.commit.query, "hello");
    assert!(d.commit.differs);
}

#[test]
fn edge_same_query_no_commit() {
    // S4: identical strings — the !== guard FAILS (no write/notify).
    let d = on_search_input("x", "x", None);
    assert_eq!(d.commit.query, "x");
    assert!(!d.commit.differs);
}

#[test]
fn edge_empty_vs_empty_no_commit() {
    // S6: empty === empty — the guard FAILS.
    let d = on_search_input("", "", None);
    assert_eq!(d.commit.query, "");
    assert!(!d.commit.differs);
}

#[test]
fn edge_whitespace_only_trims_to_empty() {
    // S7: whitespace-only trims to the EMPTY string — vs an empty
    // current query the guard FAILS (no commit).
    let d = on_search_input("  ", "", None);
    assert_eq!(d.commit.query, "");
    assert!(!d.commit.differs);
}

#[test]
fn edge_empty_vs_nonempty_commits() {
    // S8: empty vs non-empty — the guard PASSES with the EMPTY query.
    let d = on_search_input("  ", "x", None);
    assert_eq!(d.commit.query, "");
    assert!(d.commit.differs);
}

#[test]
fn unit_case_sensitive_compare() {
    // S9: the !== comparison is CASE-SENSITIVE ('Hello' !== 'hello').
    let d = on_search_input("Hello", "hello", None);
    assert_eq!(d.commit.query, "Hello");
    assert!(d.commit.differs);
}

#[test]
fn unit_purity_inputs_unchanged() {
    // P1: the port does NOT mutate its inputs (the strings ride by
    // reference — immutability witness).
    let v = String::from("  ab  ");
    let d = on_search_input(&v, "ab", None);
    assert_eq!(v, "  ab  ");
    assert_eq!(d.commit.query, "ab");
    assert!(!d.commit.differs);
}

#[test]
fn unit_descriptor_shape_complete() {
    // The descriptor carries ALL THREE recorded halves (clear_prev +
    // delay_ms + commit) — the shape pin (the B266 carrier precedent).
    let d: SearchInputDebounce = on_search_input(" q ", "old", Some(3));
    assert_eq!(d.clear_prev, Some(3));
    assert_eq!(d.delay_ms, 250);
    assert_eq!(
        d.commit,
        SearchInputCommit {
            query: "q".to_string(),
            differs: true,
        }
    );
}
