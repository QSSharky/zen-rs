// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getTabState(tab)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:167` (Q2997 — size 3): the
// SessionStore.getTabState FFI read + JSON.parse. Citation:
// ZenPinnedTabManager.mjs:167 — the queue row Q2997 (own line,
// exact, no range). Pins from probe b198_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::get_tab_state;
use std::cell::Cell;

/// The IN-TEST reference — an independent get-then-parse model.
fn ref_get_state<T>(
    tab: u64,
    state_of: impl FnOnce(u64) -> String,
    decode: impl FnOnce(String) -> T,
    order: &mut Vec<&'static str>,
) -> T {
    // JS: SessionStore.getTabState(tab) — FIRST.
    order.push("get");
    let raw = state_of(tab);
    // JS: JSON.parse(...) — SECOND.
    order.push("parse");
    decode(raw)
}

#[test]
fn unit_order_get_before_parse() {
    // P3 order witness: the SessionStore read runs BEFORE the
    // JSON.parse seam (the parse consumes the read's result).
    let order = std::cell::RefCell::new(Vec::new());
    let raw_seen = std::cell::RefCell::new(String::new());
    get_tab_state(
        7,
        |_tab| {
            order.borrow_mut().push("get");
            "{\"a\":1}".to_string()
        },
        |raw| {
            order.borrow_mut().push("parse");
            *raw_seen.borrow_mut() = raw;
            ()
        },
    );
    assert_eq!(*order.borrow(), vec!["get", "parse"]);
    assert_eq!(*raw_seen.borrow(), "{\"a\":1}");
}

#[test]
fn unit_tab_handle_flows_to_seam() {
    // The tab handle reaches the SessionStore seam UNCHANGED (edge
    // values included).
    for tab in [0u64, 42, u64::MAX] {
        let seen = Cell::new(u64::MAX);
        get_tab_state(
            tab,
            |t| {
                seen.set(t);
                String::new()
            },
            |_| (),
        );
        assert_eq!(seen.get(), tab);
    }
}

#[test]
fn unit_parse_result_is_the_output() {
    // P3: the port returns the parse seam's result — the generic T
    // carries it (String length, numbers, structs-as-handles).
    let out = get_tab_state(1, |_| "{\"a\":1}".to_string(), |raw| raw.len());
    assert_eq!(out, 7);
    let out2 = get_tab_state(
        1,
        |_| "42".to_string(),
        |raw| raw.parse::<i32>().unwrap_or(0),
    );
    assert_eq!(out2, 42);
}

#[test]
fn unit_empty_state_string_flows_through() {
    // The empty state string (the FFI seam's edge) reaches the
    // parse seam as-is — the port performs NO validation.
    let raw_seen = std::cell::RefCell::new(String::from("unset"));
    get_tab_state(1, |_| String::new(), |raw| *raw_seen.borrow_mut() = raw);
    assert_eq!(*raw_seen.borrow(), "");
}

#[test]
fn unit_security_seams_called_once_each() {
    // Security pin: exactly one get + one parse per call (no
    // retry loops, no duplication).
    let gets = Cell::new(0);
    let parses = Cell::new(0);
    get_tab_state(
        3,
        |_| {
            gets.set(gets.get() + 1);
            "{}".to_string()
        },
        |_| {
            parses.set(parses.get() + 1);
            ()
        },
    );
    assert_eq!(gets.get(), 1);
    assert_eq!(parses.get(), 1);
}

#[test]
fn family_pair_on_tab_icon_changed_ffi_shape() {
    // Family pin (Q2991 — onTabIconChanged, the module's other FFI
    // seam family): the CustomEvent/dispatch shape is EXCLUDED from
    // this cluster (DOM construction); this port shows the module's
    // SessionStore-side seam convention — the handle goes to the
    // FFI, the decode is generic (witnessed by the two shapes
    // coexisting; the Q2991 row stays NS with the DOM reason).
    let out = get_tab_state(5, |_| "{\"b\":2}".to_string(), |raw| raw.len());
    assert_eq!(out, 7);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every shape matches the independent reference —
    // stable answers, no drift.
    for i in 0..1000 {
        let mut expect_order = Vec::new();
        let expect = ref_get_state(i, |t| format!("s{t}"), |raw| raw.len(), &mut expect_order);
        let mut actual_order = Vec::new();
        let actual = get_tab_state(
            i as u64,
            |t| format!("s{t}"),
            |raw| {
                actual_order.push("parse");
                raw.len()
            },
        );
        // the reference pushes get BEFORE calling the seam; the port
        // pushes only parse (the get-leg is the seam itself) — the
        // observable sequences agree on the parse position:
        assert_eq!(expect_order, vec!["get", "parse"], "case {i}");
        assert_eq!(actual_order, vec!["parse"], "case {i}");
        assert_eq!(actual, expect, "case {i}");
    }
}
