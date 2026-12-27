// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B260 (2026-12-27): backs queue Q2292 validateDocument — original
// src/zen/share/ZenShareClient.sys.mjs:95. Ground truth: probe
// b260_probe.js 27/27 (pins V1-V2). The getValidator sibling
// (Q2291) is tested in its own bin.
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::client_ops::validate_document;
use std::cell::RefCell;
use std::rc::Rc;

fn doc() -> serde_json::Value {
    serde_json::json!({ "title": "t", "items": [1, 2] })
}

#[test]
fn behavioral_acquire_first() {
    // P1 — the delegation ORDER (:96-97): the validator is
    // ACQUIRED before validate runs.
    let order = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let o = &order;
    let o2 = &order;
    validate_document(
        &doc(),
        || {
            o.borrow_mut().push("acquire");
            "validator"
        },
        |_, _| {
            o2.borrow_mut().push("validate");
            0
        },
    );
    assert_eq!(*order.borrow(), vec!["acquire", "validate"]);
}

#[test]
fn behavioral_acquire_once() {
    // P2 — the acquisition seam runs EXACTLY ONCE (:96 — one
    // await this.#getValidator()).
    let calls = Rc::new(RefCell::new(0u32));
    let c = &calls;
    validate_document(
        &doc(),
        || {
            *c.borrow_mut() += 1;
            "v"
        },
        |_, _| 0,
    );
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_validator_identity() {
    // P3 — the acquired validator reaches the validate seam
    // UNCHANGED (:97 — validator.validate).
    let got = validate_document(&doc(), || "val-1", |v, _| v.to_string());
    assert_eq!(got, "val-1");
}

#[test]
fn unit_doc_passthrough() {
    // P4 — the document reaches the validate seam UNCHANGED
    // (:97 — validator.validate(doc)).
    let d = doc();
    let got = validate_document(&d, || "v", |_, doc| doc.clone());
    assert_eq!(got, d);
}

#[test]
fn unit_result_passthrough() {
    // P5 — the validate result is returned AS-IS (:97 — return).
    let got = validate_document(&doc(), || "v", |_, _| 42u32);
    assert_eq!(got, 42);
}

#[test]
fn behavioral_empty_doc_edge() {
    // P6 — the empty document edge: an EMPTY doc still delegates
    // both legs (:96-97 — no guard in the original).
    let empty = serde_json::json!({});
    let order = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let o = &order;
    let o2 = &order;
    let got = validate_document(
        &empty,
        || {
            o.borrow_mut().push("acquire");
            "v"
        },
        |_, d| {
            o2.borrow_mut().push("validate");
            d.is_object()
        },
    );
    assert!(got);
    assert_eq!(*order.borrow(), vec!["acquire", "validate"]);
}

#[test]
fn purity_deterministic() {
    // P7 — purity: identical inputs, identical outputs (x2).
    let run = || validate_document(&doc(), || "v", |v, d| (v.to_string(), d.clone()));
    let expected = ("v".to_string(), doc());
    assert_eq!(run(), expected);
    assert_eq!(run(), run());
}
