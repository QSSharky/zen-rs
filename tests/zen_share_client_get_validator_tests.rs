// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B260 (2026-12-27): backs queue Q2291 getValidator — original
// src/zen/share/ZenShareClient.sys.mjs:80. Ground truth: probe
// b260_probe.js 27/27 (pins M1-M5). The validateDocument sibling
// (Q2292) is tested in its own bin.
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::client_ops::get_validator;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn unit_cached_short_circuit() {
    // P1 — the memo hit: a CACHED validator short-circuits — the
    // fetch/build seams NEVER run (the JS if (!this.#validatorPromise)
    // leg — :81).
    let fetches = Rc::new(RefCell::new(0u32));
    let builds = Rc::new(RefCell::new(0u32));
    let f = &fetches;
    let b = &builds;
    let got = get_validator(
        Some("validator-cached"),
        |_, _| {
            *f.borrow_mut() += 1;
            "schema"
        },
        |_| {
            *b.borrow_mut() += 1;
            "validator-new"
        },
    );
    assert_eq!(got, "validator-cached");
    assert_eq!((*fetches.borrow(), *builds.borrow()), (0, 0));
}

#[test]
fn behavioral_build_on_miss() {
    // P2 — the memo miss: the chain fetch -> build runs and the
    // BUILT validator is returned (:82-84).
    let got = get_validator(
        None,
        |_, _| "schema-1",
        |schema| format!("validator-of-{schema}"),
    );
    assert_eq!(got, "validator-of-schema-1");
}

#[test]
fn behavioral_order_fetch_before_build() {
    // P3 — the then-chain ORDER (:82-84): the schema fetch runs
    // BEFORE the validator build.
    let order = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let o = &order;
    let o2 = &order;
    get_validator(
        None,
        |_, _| {
            o.borrow_mut().push("fetch");
            "schema"
        },
        |_| {
            o2.borrow_mut().push("build");
            "validator"
        },
    );
    assert_eq!(*order.borrow(), vec!["fetch", "build"]);
}

#[test]
fn unit_verbatim_url() {
    // P4 — the VERBATIM schema URL rides the seam (:82 —
    // SCHEMA_URL "resource:///modules/zen/share/share.schema.json").
    let seen = Rc::new(RefCell::new(String::new()));
    let s = &seen;
    get_validator(
        None,
        |url, _| {
            *s.borrow_mut() = url.to_string();
            "schema"
        },
        |_| "validator",
    );
    assert_eq!(
        *seen.borrow(),
        "resource:///modules/zen/share/share.schema.json"
    );
}

#[test]
fn unit_verbatim_credentials() {
    // P5 — the VERBATIM fetch credentials (:82 — the options
    // leg { credentials: "omit" }).
    let seen = Rc::new(RefCell::new(String::new()));
    let s = &seen;
    get_validator(
        None,
        |_, creds| {
            *s.borrow_mut() = creds.to_string();
            "schema"
        },
        |_| "validator",
    );
    assert_eq!(*seen.borrow(), "omit");
}

#[test]
fn unit_schema_passthrough() {
    // P6 — the fetched schema reaches the build seam EXACTLY
    // (the .then(schema => new ...Validator(schema)) leg — :84).
    let got = get_validator(None, |_, _| "schema-7", |schema| schema.to_uppercase());
    assert_eq!(got, "SCHEMA-7");
}

#[test]
fn purity_deterministic() {
    // P7 — purity: identical inputs, identical outputs (x3).
    let run = || get_validator(None, |_, _| "schema", |s| format!("v-{s}"));
    assert_eq!(run(), "v-schema");
    assert_eq!(run(), run());
    assert_eq!(get_validator(Some("cached"), |_, _| "s", |_| "x"), "cached");
}
