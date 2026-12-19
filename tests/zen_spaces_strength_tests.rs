// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B371 (2026-12-20): backs queue Q2483 strength — original
// ZenGradientGenerator.mjs:1911 (the nested closure inside
// setGrainLayer). Ground truth: probe b371_probe.js 26/26
// (pins S1-S7). The setGrainLayer/updateNoise siblings (Q2482/
// Q2481) are name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::strength;
use std::cell::RefCell;
use std::collections::HashMap;

const BROWSER: u64 = 101;
const TOOLBAR: u64 = 202;

/// The parseFloat stand-in: the host seam parses simple decimals
/// (the real JS parser is FFI host-side — hex/exponent/Infinity
/// semantics recorded in the port doc, not pinned here).
fn parse_stand_in(s: &str) -> f64 {
    match s.parse::<f64>() {
        Ok(v) => v,
        Err(_) => f64::NAN,
    }
}

#[test]
fn behavioral_base_slot() {
    // S1 — slot "": the template is the BASE property name
    // (:1913 — «--zen-grainy-background-opacity» + "" slot) =
    // 0.5.
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    store.borrow_mut().insert(
        "--zen-grainy-background-opacity".to_string(),
        "0.5".to_string(),
    );
    assert_eq!(
        strength(
            "",
            BROWSER,
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in
        ),
        0.5
    );
}

#[test]
fn behavioral_old_slot() {
    // S2 — slot "-old": the SUFFIXED template (:1913) = 0.25.
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    store.borrow_mut().insert(
        "--zen-grainy-background-opacity-old".to_string(),
        "0.25".to_string(),
    );
    assert_eq!(
        strength(
            "-old",
            TOOLBAR,
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in
        ),
        0.25
    );
}

#[test]
fn edge_absent_zero() {
    // S3 — the absent property: getPropertyValue answers "" (the
    // JS DOM semantics) -> parseFloat("") = NaN -> the || 0
    // collapse -> 0.0 (:1915).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    assert_eq!(
        strength(
            "",
            BROWSER,
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in
        ),
        0.0
    );
}

#[test]
fn behavioral_zero_collapses() {
    // S4 — the falsy collapse: "0" parses to 0 (JS-falsy) -> the
    // || 0 leg answers 0.0 (NOT NaN — :1915).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    store.borrow_mut().insert(
        "--zen-grainy-background-opacity".to_string(),
        "0".to_string(),
    );
    assert_eq!(
        strength(
            "",
            BROWSER,
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in
        ),
        0.0
    );
}

#[test]
fn behavioral_negative_passes() {
    // S5 — the negative passthrough: -0.3 is truthy -> unchanged
    // (:1915 — the || leg skips truthy values).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    store.borrow_mut().insert(
        "--zen-grainy-background-opacity-old".to_string(),
        "-0.3".to_string(),
    );
    assert_eq!(
        strength(
            "-old",
            BROWSER,
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in
        ),
        -0.3
    );
}

#[test]
fn behavioral_template_element() {
    // S6 — the template VERBATIM pin + the element forward: the
    // seam receives EXACTLY (element, «--zen-grainy-background-
    // opacity{slot}») (:1913 — the pair captured).
    let seen: RefCell<Vec<(u64, String)>> = RefCell::new(Vec::new());
    strength(
        "-old",
        TOOLBAR,
        |e, n| {
            seen.borrow_mut().push((e, n.to_string()));
            String::new()
        },
        parse_stand_in,
    );
    assert_eq!(
        seen.borrow().clone(),
        vec![(TOOLBAR, "--zen-grainy-background-opacity-old".to_string())]
    );
}

#[test]
fn purity_deterministic() {
    // S7 — purity: identical inputs, identical answers (x2).
    let run = || {
        let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
        store.borrow_mut().insert(
            "--zen-grainy-background-opacity".to_string(),
            "0.7".to_string(),
        );
        strength(
            "",
            BROWSER,
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in,
        )
    };
    assert_eq!(run(), run());
}
