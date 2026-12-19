// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B371 (2026-12-20): backs queue Q2482 setGrainLayer — original
// ZenGradientGenerator.mjs:1899. Ground truth: probe b371_probe.js
// 26/26 (pins G1-G8). The strength sibling (Q2483 — the nested
// closure) is exercised THROUGH the delegation legs (the internal
// delegation is witnessed by the seam fires; the standalone pins
// live in the sibling's own bin — the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::set_grain_layer;
use std::cell::RefCell;
use std::collections::HashMap;

const BROWSER: u64 = 101;
const TOOLBAR: u64 = 202;

/// The parseFloat stand-in (the host seam parses simple decimals —
/// the real JS parser is FFI host-side).
fn parse_stand_in(s: &str) -> f64 {
    match s.parse::<f64>() {
        Ok(v) => v,
        Err(_) => f64::NAN,
    }
}

#[test]
fn behavioral_base_attr() {
    // G1 — old=false: the attribute name is the BASE (no suffix —
    // :1905 "" + :1906 VERBATIM «zen-grain-texture»).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let attrs: RefCell<Vec<(u64, String, String)>> = RefCell::new(Vec::new());
    set_grain_layer(
        BROWSER,
        "0.4",
        "grain",
        false,
        |e, n, v| attrs.borrow_mut().push((e, n.to_string(), v.to_string())),
        |e, n, v| {
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
        parse_stand_in,
    );
    assert_eq!(
        attrs.borrow()[0],
        (
            BROWSER,
            "zen-grain-texture".to_string(),
            "grain".to_string()
        )
    );
}

#[test]
fn behavioral_old_suffix() {
    // G2 — old=true: BOTH templates carry the "-old" suffix
    // (:1905 + :1906 + :1907-1910 — VERBATIM).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let attrs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let style_names: RefCell<Vec<String>> = RefCell::new(Vec::new());
    set_grain_layer(
        BROWSER,
        "0.4",
        "grain",
        true,
        |e, n, v| attrs.borrow_mut().push(n.to_string()),
        |e, n, v| {
            style_names.borrow_mut().push(n.to_string());
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
        parse_stand_in,
    );
    let attrs = attrs.borrow();
    let style_names = style_names.borrow();
    assert_eq!(attrs[0], "zen-grain-texture-old");
    assert_eq!(style_names[0], "--zen-grainy-background-opacity-old");
    assert_eq!(attrs[1], "zen-show-grainy-background");
}

#[test]
fn behavioral_style_property() {
    // G3 — the style property: (element, «--zen-grainy-background-
    // opacity{suffix}», texture) VERBATIM (:1907-1910).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let style_pairs: RefCell<Vec<(u64, String, String)>> = RefCell::new(Vec::new());
    set_grain_layer(
        TOOLBAR,
        "0.8",
        "grain",
        false,
        |e, n, v| {},
        |e, n, v| {
            style_pairs
                .borrow_mut()
                .push((e, n.to_string(), v.to_string()));
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
        parse_stand_in,
    );
    assert_eq!(
        style_pairs.borrow().clone(),
        vec![(
            TOOLBAR,
            "--zen-grainy-background-opacity".to_string(),
            "0.8".to_string()
        )]
    );
}

#[test]
fn behavioral_show_true() {
    // G4 — the show TRUE path: the base opacity > 0 -> «true»
    // (:1916-1920 — VERBATIM; the base read sees the
    // JUST-WRITTEN texture "0.4" — the style set precedes the
    // reads).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let attrs: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    set_grain_layer(
        BROWSER,
        "0.4",
        "grain",
        false,
        |e, n, v| attrs.borrow_mut().push((n.to_string(), v.to_string())),
        |e, n, v| {
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
        parse_stand_in,
    );
    assert_eq!(
        attrs.borrow()[1],
        ("zen-show-grainy-background".to_string(), "true".to_string())
    );
}

#[test]
fn behavioral_show_false() {
    // G5 — the show FALSE path: the texture "0" parses to 0 (the
    // base leg <= 0) AND the -old leg reads "" (absent -> NaN ->
    // 0) -> «false» (:1917-1920 — VERBATIM).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let attrs: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    set_grain_layer(
        BROWSER,
        "0",
        "grain",
        false,
        |e, n, v| attrs.borrow_mut().push((n.to_string(), v.to_string())),
        |e, n, v| {
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
        parse_stand_in,
    );
    assert_eq!(
        attrs.borrow()[1],
        (
            "zen-show-grainy-background".to_string(),
            "false".to_string()
        )
    );
}

#[test]
fn behavioral_or_short_circuit() {
    // G6 — the OR + SHORT-CIRCUIT: the base leg reads the
    // just-written texture "0" -> 0 (falsy) -> the -old leg
    // FIRES; the -old store holds "0.5" -> «true» (:1917 || —
    // both legs read; the base-positive case short-circuits —
    // witnessed by G7's single read).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    store.borrow_mut().insert(
        "--zen-grainy-background-opacity-old".to_string(),
        "0.5".to_string(),
    );
    let reads: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let attrs: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
    set_grain_layer(
        BROWSER,
        "0",
        "grain",
        false,
        |e, n, v| attrs.borrow_mut().push((n.to_string(), v.to_string())),
        |e, n, v| {
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| {
            reads.borrow_mut().push(n.to_string());
            store.borrow().get(n).cloned().unwrap_or_default()
        },
        parse_stand_in,
    );
    assert_eq!(
        reads.borrow().clone(),
        vec![
            "--zen-grainy-background-opacity".to_string(),
            "--zen-grainy-background-opacity-old".to_string(),
        ]
    );
    assert_eq!(
        attrs.borrow()[1],
        ("zen-show-grainy-background".to_string(), "true".to_string())
    );
}

#[test]
fn behavioral_leg_order() {
    // G7 — the leg ORDER: attr -> style -> strength read -> show
    // attr (:1906 -> :1907 -> :1916 -> :1917 — the call log; the
    // base "0.4" > 0 SHORT-CIRCUITS the -old leg — ONE read).
    let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    set_grain_layer(
        BROWSER,
        "0.4",
        "grain",
        false,
        |e, n, v| order.borrow_mut().push(format!("attr:{n}")),
        |e, n, v| {
            order.borrow_mut().push(format!("style:{n}"));
            store.borrow_mut().insert(n.to_string(), v.to_string());
        },
        |e, n| {
            order.borrow_mut().push(format!("read:{n}"));
            store.borrow().get(n).cloned().unwrap_or_default()
        },
        parse_stand_in,
    );
    assert_eq!(
        order.borrow().clone(),
        vec![
            "attr:zen-grain-texture".to_string(),
            "style:--zen-grainy-background-opacity".to_string(),
            "read:--zen-grainy-background-opacity".to_string(),
            "attr:zen-show-grainy-background".to_string(),
        ]
    );
}

#[test]
fn purity_deterministic() {
    // G8 — purity: identical inputs, identical logs + store (x2).
    let run = || {
        let store: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
        let log: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
        set_grain_layer(
            BROWSER,
            "0.4",
            "grain",
            true,
            |e, n, v| log.borrow_mut().push((n.to_string(), v.to_string())),
            |e, n, v| {
                log.borrow_mut().push((n.to_string(), v.to_string()));
                store.borrow_mut().insert(n.to_string(), v.to_string());
            },
            |e, n| store.borrow().get(n).cloned().unwrap_or_default(),
            parse_stand_in,
        );
        let log_out = log.borrow().clone();
        let store_out = store
            .borrow()
            .get("--zen-grainy-background-opacity-old")
            .cloned()
            .unwrap_or_default();
        (log_out, store_out)
    };
    assert_eq!(run(), run());
}
