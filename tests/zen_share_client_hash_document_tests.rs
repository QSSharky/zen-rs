// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B260 (2026-12-27): backs queue Q2297 hashDocument — original
// src/zen/share/ZenShareClient.sys.mjs:231. Ground truth: probe
// b260_probe.js 27/27 (pins G1-G5, S1-S5, W1-W2). Goldens are
// the Node-recomputed SHA-256 hex digests (canonical JSON with
// the sorted-key replacer + the merged name).
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::client_ops::hash_document;
use serde_json::json;

#[test]
fn unit_golden_sort_digest() {
    // P1 — the top-level sort + name merge (:232-247): the keys
    // sort, so {b,a} and {a,b} hash IDENTICALLY (probe G1/S1) and
    // the golden digest of '{"a":2,"b":1,"name":"x"}' pins the
    // whole chain.
    let a = hash_document(&json!({ "b": 1, "a": 2 }), Some("x".to_string()));
    let b = hash_document(&json!({ "a": 2, "b": 1 }), Some("x".to_string()));
    assert_eq!(a, b);
    assert_eq!(
        a,
        "f757ad8e817cc21bf65fa863e9ea58d863f1e38081113e4dbbe84d44435dd11d"
    );
}

#[test]
fn unit_golden_deep() {
    // P2 — the DEEP sort + arrays kept (:234-239 — the replacer
    // runs recursively through stringify): the nested object
    // sorts, the array order stays (probe G2).
    let got = hash_document(&json!({ "b": { "d": 4, "c": 3 }, "a": [3, 1] }), None);
    assert_eq!(
        got,
        "dee075c05c3a0e17dcc9cc369182fde1c9c5cb4f17f17528af79c222ed5a5160"
    );
}

#[test]
fn behavioral_name_zero_truthy() {
    // P3 — the JS truthiness edge (:233 — name || ""): "0" is
    // TRUTHY — it merges as "0", NOT as "" (probe G3 — contrast
    // the empty-name golden).
    let zero = hash_document(&json!({}), Some("0".to_string()));
    let empty = hash_document(&json!({}), None);
    assert_eq!(
        zero,
        "81fde524460408e8e1be0a65c592be31feb25f269662fcdcd1513316714bd6e3"
    );
    assert_ne!(zero, empty);
}

#[test]
fn behavioral_name_merge_equality() {
    // P4 — the falsy merge (:233 — name || ""): None and "" are
    // the SAME digest (the JS undefined || "" leg — probe G4).
    let none = hash_document(&json!({}), None);
    let empty = hash_document(&json!({}), Some(String::new()));
    assert_eq!(none, empty);
    assert_eq!(
        none,
        "1390696a77e5d6f4375e9b36450c26bb67e99662fcd31b71cecd8ceda332040e"
    );
}

#[test]
fn behavioral_array_order_kept() {
    // P5 — arrays are NOT sorted (:235 — !Array.isArray): the
    // element order is the identity (probe S2 — the two goldens
    // differ).
    let a = hash_document(&json!({ "a": [3, 1] }), Some("n".to_string()));
    let b = hash_document(&json!({ "a": [1, 3] }), Some("n".to_string()));
    assert_ne!(a, b);
    assert_eq!(
        a,
        "3bebff1f5be729f8ca7ded24d7ad0dc782a2b81604f275cdebbd967c6b40bba5"
    );
    assert_eq!(
        b,
        "6f9bdba141ac08f6c56c5ef237705c2f8add294578d4967cf7a5febb0fddbbee"
    );
}

#[test]
fn behavioral_divergence_witnesses() {
    // P6 — the DIVERGENCE witnesses (recorded, NOT fixed):
    // W1 — key-sort comparison: JS sorts by UTF-16 code units
    // (emoji D83D BEFORE U+FF00), the Rust byte order puts
    // U+FF00 (EF BC 80) BEFORE the emoji (F0 9F 80 80) — the
    // port mirrors the RUST order (golden 89eeb7c8...; the JS
    // digest 1787d67f... differs). Unrealistic domain: share-doc
    // keys are ASCII ids. W2 — control-char escaping: JSON.stringify
    // and serde_json AGREE on the lowercase \u00xx form — the JS
    // golden matches the port (probe W2).
    let w1 = hash_document(
        &json!({ "\u{1F600}": 1, "\u{FF00}": 2 }),
        Some("n".to_string()),
    );
    assert_eq!(
        w1,
        "89eeb7c8096f49beeff048acc0fe93ca068c2087084281dce5d24b20be4b35bd"
    );
    let w2 = hash_document(&json!({ "a": "\u{1f}" }), Some("n".to_string()));
    assert_eq!(
        w2,
        "c170eeb7ccca263982a1c095655077bd2a3ba1aafb9d67ddd63d79d7a816eb6d"
    );
}

#[test]
fn purity_deterministic() {
    // P7 — purity: identical inputs, identical outputs (x2).
    let run = || hash_document(&json!({ "a": 1 }), Some("n".to_string()));
    assert_eq!(
        run(),
        "b850f8d79b6b57c4f865802764cf95226bafce73fc35d62922bdd31be8daa479"
    );
    assert_eq!(run(), run());
}
