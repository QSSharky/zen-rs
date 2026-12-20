// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::pgo_training::training_pages;

// Pins from probe b413_probe.js T1-T11 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenPGOTraining.sys.mjs:24 — the queue row Q0878 (exact line, no
// ranges). The env read rides the host seam (the port owns the
// split/trim/filter pipeline).

#[test]
fn unit_multi_value() {
    // JS :26-28 — the comma split keeps the order (T1).
    assert_eq!(
        training_pages("https://a.example,https://b.example"),
        vec![
            "https://a.example".to_owned(),
            "https://b.example".to_owned()
        ]
    );
}

#[test]
fn unit_trim_each() {
    // JS :27 — the per-element trim (T2).
    assert_eq!(
        training_pages("  https://a.example  , https://b.example "),
        vec![
            "https://a.example".to_owned(),
            "https://b.example".to_owned()
        ]
    );
}

#[test]
fn edge_empty_string() {
    // JS :26 — split(",") on "" yields [""] (ONE empty element), the
    // trim keeps "", the truthy filter removes it (T3).
    assert!(training_pages("").is_empty());
}

#[test]
fn edge_empty_segments() {
    // JS :28 — the middle "" of "a,,b" is filtered (T4).
    assert_eq!(training_pages("a,,b"), vec!["a".to_owned(), "b".to_owned()]);
}

#[test]
fn edge_separators_only() {
    // JS :28 — ",," → every segment "" → all filtered (T5).
    assert!(training_pages(",,,").is_empty());
}

#[test]
fn edge_commas() {
    // JS :26/:28 — "a," → ["a"]; ",a" → ["a"] (T6).
    assert_eq!(training_pages("a,"), vec!["a".to_owned()]);
    assert_eq!(training_pages(",a"), vec!["a".to_owned()]);
}

#[test]
fn unit_no_comma() {
    // JS :26 — a single value passes through (T7).
    assert_eq!(
        training_pages("https://single.example"),
        vec!["https://single.example".to_owned()]
    );
}

#[test]
fn edge_whitespace_only() {
    // JS :27-28 — " , " → trim → "" → filtered (T8).
    assert!(training_pages(" , ").is_empty());
}

#[test]
fn behavioral_zero_truthy() {
    // JS :28 — the truthy predicate is the "" check ONLY: "0" is a
    // TRUTHY string → it SURVIVES (T9).
    assert_eq!(training_pages("0,1"), vec!["0".to_owned(), "1".to_owned()]);
}

#[test]
fn behavioral_order_dupes() {
    // JS :26-28 — NO dedup, NO re-order (T10).
    assert_eq!(
        training_pages("b,a,b"),
        vec!["b".to_owned(), "a".to_owned(), "b".to_owned()]
    );
}

#[test]
fn edge_trim_divergence_quirk() {
    // QUIRK T11 (B342 trim-divergence class — recorded NOT fixed):
    // the JS trim set trims ZWNBSP (U+FEFF) but NOT NEL (U+0085);
    // the Rust .trim() mirror is the OPPOSITE — FEFF STAYS, NEL GOES.
    // The escapes ride as \u{} forms (the B342 write lesson).
    assert_eq!(training_pages("\u{FEFF}x"), vec!["\u{FEFF}x".to_owned()]);
    assert_eq!(training_pages("\u{0085}x"), vec!["x".to_owned()]);
}
