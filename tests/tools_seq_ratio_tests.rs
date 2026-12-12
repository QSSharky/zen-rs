// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for `tools::seq_ratio` — the `difflib.SequenceMatcher.ratio()` port.
//!
//! Covers independent behavioral equivalence with CPython `difflib` (expected
//! values computed from the reference implementation), the usize-underflow
//! regression fixed in B026-T, edge cases, and inert security payloads.
//! `seq_ratio` is infallible (`-> f64`), so these are plain assert tests.

use rewritten_rust::tools::seq_ratio;

/// Absolute float comparison with a tight epsilon. difflib ratios are exact
/// rationals; 1e-9 is far below any meaningful difference.
fn assert_ratio(a: &str, b: &str, expected: f64) {
    let got = seq_ratio(a, b);
    assert!(
        (got - expected).abs() < 1e-9,
        "seq_ratio({a:?}, {b:?}) = {got}, expected {expected}"
    );
}

#[test]
fn unit_difflib_parity_common_pairs() {
    // Values from CPython difflib.SequenceMatcher(None, a, b).ratio().
    assert_ratio("hash1", "hash2", 0.8);
    assert_ratio("abc", "xyz", 0.0);
    assert_ratio("apply_ordering", "apply_ordering_domless", 7.0 / 9.0);
    assert_ratio("HTTPServer", "http_server", 0.476_190_476_190_476_16);
    assert_ratio("log", "log", 1.0);
}

#[test]
fn regression_longest_match_no_usize_underflow() {
    // Regression (B026-T): `find_longest_match` computed `besti = i - k + 1`
    // and `bestj = j - k + 1`. Python integer arithmetic yields 0 for
    // `0 - 1 + 1`, but Rust evaluates left-to-right: `0usize - 1` aborts with
    // "attempt to subtract with overflow". The port now uses `i + 1 - k` /
    // `j + 1 - k` (k <= i+1 and k <= j+1 always hold). A single-character
    // longest match at index 0 (k == 1, i == 0) triggers the old bug; it
    // previously aborted `--check-function build` with exit 101.
    assert_ratio("b", "build", 1.0 / 3.0);
    assert_ratio("build", "b", 1.0 / 3.0);
    assert_ratio("x", "xyx", 0.5);
    assert_ratio("a", "aaa", 0.5);
}

#[test]
fn edge_empty_and_identity() {
    // Python guards zero-division: ratio("","") == 1.0.
    assert_ratio("", "", 1.0);
    // One side empty, other non-empty -> 0.0 (no matching blocks).
    assert_ratio("", "abc", 0.0);
    assert_ratio("abc", "", 0.0);
}

#[test]
fn security_inert_payloads_do_not_panic() {
    // Inert labelled payloads (no command execution, no unsafe). seq_ratio only
    // reads characters; these must not panic, and ratios stay in [0.0, 1.0].
    let payloads = [
        "; rm -rf /",
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "' OR 1=1; --",
        "../../../etc/passwd",
    ];
    for p in payloads {
        let r = seq_ratio(p, "build");
        assert!(
            (0.0..=1.0).contains(&r),
            "ratio out of range for {p:?}: {r}"
        );
        let r2 = seq_ratio(p, p);
        assert!(
            (r2 - 1.0).abs() < 1e-9,
            "self-ratio not 1.0 for {p:?}: {r2}"
        );
    }
}
