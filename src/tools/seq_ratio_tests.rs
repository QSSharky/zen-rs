/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

//! Golden-value regression pin for `seq_ratio` / `seq_ratio_nojunk`: the
//! expected ratios are CPython `difflib.SequenceMatcher` results (autojunk
//! on/off) captured 2026-12-16 while the dict-based `find_longest_match`
//! was still in place. The Vec-based `j2len` row map (speed pass, user
//! decision 2026-12-16) must keep bit-identical results; the end-to-end
//! pins are the byte-identical `audit-functions` stdout/queue and the
//! `check-duplicates` output. Lives in a `_tests.rs` sibling (excluded from
//! the audit self-scan, zen/sync convention).

use super::{seq_ratio, seq_ratio_nojunk};

struct Case {
    a: String,
    b: String,
    auto: f64,
    nojunk: f64,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            a: String::new(),
            b: String::new(),
            auto: 1.0,
            nojunk: 1.0,
        },
        Case {
            a: String::new(),
            b: "abc".into(),
            auto: 0.0,
            nojunk: 0.0,
        },
        Case {
            a: "abc".into(),
            b: "abc".into(),
            auto: 1.0,
            nojunk: 1.0,
        },
        Case {
            a: "abc".into(),
            b: "xyz".into(),
            auto: 0.0,
            nojunk: 0.0,
        },
        // Classic difflib example.
        Case {
            a: "abcbdab".into(),
            b: "bdcaba".into(),
            auto: 0.46153846153846156,
            nojunk: 0.46153846153846156,
        },
        // Name pair (canonical vs camel).
        Case {
            a: "applyOrdering".into(),
            b: "apply_ordering".into(),
            auto: 0.8888888888888888,
            nojunk: 0.8888888888888888,
        },
        Case {
            a: "the quick brown fox".into(),
            b: "the quck brown foxes".into(),
            auto: 0.9230769230769231,
            nojunk: 0.9230769230769231,
        },
        // Autojunk territory: len(b) >= 200, every char far past the
        // len(b)//100 threshold (the DP never junk-checks; extension stops).
        Case {
            a: "x".repeat(300),
            b: "x".repeat(300),
            auto: 1.0,
            nojunk: 1.0,
        },
        // Long repetitive token soup (the batch-loop comparison shape).
        Case {
            a: "token soup ".repeat(40),
            b: "token soup ".repeat(39),
            auto: 0.9873417721518988,
            nojunk: 0.9873417721518988,
        },
        Case {
            a: "fn main() { let a = 1; }".into(),
            b: "fn main() { let b = 2; }".into(),
            auto: 0.9166666666666666,
            nojunk: 0.9166666666666666,
        },
        Case {
            a: "a/b/c::d".into(),
            b: "a\\b/c::d".into(),
            auto: 0.875,
            nojunk: 0.875,
        },
        // Unicode (char-based, not byte-based).
        Case {
            a: "Привет мир".into(),
            b: "пока мир".into(),
            auto: 0.4444444444444444,
            nojunk: 0.4444444444444444,
        },
        Case {
            a: "the the the the the".into(),
            b: "the the the".into(),
            auto: 0.7333333333333333,
            nojunk: 0.7333333333333333,
        },
        Case {
            a: "aaabbb".into(),
            b: "abab".into(),
            auto: 0.6,
            nojunk: 0.6,
        },
    ]
}

#[test]
fn test_seq_ratio_golden_autojunk() {
    for c in cases() {
        let got = seq_ratio(&c.a, &c.b);
        assert_eq!(
            got, c.auto,
            "autojunk golden mismatch for {:?} vs {:?}",
            c.a, c.b
        );
    }
}

#[test]
fn test_seq_ratio_golden_nojunk() {
    for c in cases() {
        let got = seq_ratio_nojunk(&c.a, &c.b);
        assert_eq!(
            got, c.nojunk,
            "nojunk golden mismatch for {:?} vs {:?}",
            c.a, c.b
        );
    }
}
