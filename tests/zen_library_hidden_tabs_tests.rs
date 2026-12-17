// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #hiddenTabs()` —
// `src/zen/library/ZenLibrary.mjs:126` (Q1332 — size 9): the
// getStringPref(HIDDEN_TABS_PREF, "") → split/trim/filter/Set
// pipeline. Citation: ZenLibrary.mjs:126 — the queue row Q1332
// (own line, exact, no range). Pins from probe b197_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::hidden_tabs;
use std::cell::Cell;

/// The IN-TEST reference — an independent split/trim/filter/Set-dedup
/// model (insertion order, first occurrence wins).
fn ref_hidden_tabs(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let t = part.trim();
        if !t.is_empty() && !out.iter().any(|v| v == t) {
            out.push(t.to_string());
        }
    }
    out
}

/// Runs the port with a pref-value seam; returns (result, the pref
/// name and default the seam saw).
fn port_run(raw: &str) -> (Vec<String>, String, String) {
    let name = Cell::new(String::new());
    let default = Cell::new(String::new());
    let out = hidden_tabs(|n, d| {
        name.set(n.to_string());
        default.set(d.to_string());
        raw.to_string()
    });
    (out, name.into_inner(), default.into_inner())
}

#[test]
fn unit_pref_name_and_default_verbatim() {
    // The seam sees the VERBATIM pref name (the HIDDEN_TABS_PREF
    // const — ZenLibrary.mjs:38 `zen.library.hidden-tabs`) and the
    // `""` default.
    let (_, name, default) = port_run("");
    assert_eq!(name, "zen.library.hidden-tabs");
    assert_eq!(default, "");
}

#[test]
fn unit_split_trim_filter_edges() {
    // P1: the pipeline edges — empty pref → empty set; double comma
    // drops the empty middle; whitespace-only parts are filtered.
    assert_eq!(port_run("").0, Vec::<String>::new());
    assert_eq!(port_run("a,,b").0, vec!["a", "b"]);
    assert_eq!(port_run("  , ").0, Vec::<String>::new());
    assert_eq!(port_run(" a , b ").0, vec!["a", "b"]);
}

#[test]
fn unit_set_dedup_insertion_order() {
    // P1: new Set semantics — UNIQUE values, INSERTION order (first
    // occurrence wins; later duplicates are no-ops).
    assert_eq!(port_run("a,a,b").0, vec!["a", "b"]);
    assert_eq!(port_run("c,a,b,c").0, vec!["c", "a", "b"]);
    assert_eq!(port_run("x").0, vec!["x"]);
}

#[test]
fn unit_trim_is_whitespace_trim() {
    // P1: the JS trim removes surrounding whitespace (tabs included);
    // inner whitespace is KEPT (the trim is per-part, not internal).
    assert_eq!(port_run("\tx\t").0, vec!["x"]);
    assert_eq!(port_run("a b").0, vec!["a b"]);
}

#[test]
fn unit_security_long_value_no_panic() {
    // Security pin: a long pref value (many parts) never panics —
    // the pipeline is linear per part.
    let raw = "a,".repeat(500);
    let (out, _, _) = port_run(&raw);
    assert_eq!(out, vec!["a"]);
    let long = "z".repeat(10000);
    let (out2, _, _) = port_run(&long);
    assert_eq!(out2, vec![long]);
}

#[test]
fn family_sibling_prefs_not_read() {
    // Family pin: the hiddenTabs pipeline reads ONLY
    // zen.library.hidden-tabs (the LAST_TAB_PREF `zen.library.last-tab`
    // — :37 — and the compact-mode prefs belong to the sibling
    // ports Q1343/Q1350 — witnessed here by the single seam call).
    let calls = Cell::new(0);
    hidden_tabs(|_n, _d| {
        calls.set(calls.get() + 1);
        "a".to_string()
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every pipeline shape matches the independent
    // reference — stable answers, no drift.
    let shapes = [
        "",
        "a",
        "a,b",
        " x ",
        "x,x,y",
        "a,,b",
        " c , a , b , c ",
        "  ",
        ",,",
    ];
    for i in 0..1000 {
        let raw = shapes[i % shapes.len()];
        let (out, _, _) = port_run(raw);
        assert_eq!(out, ref_hidden_tabs(raw), "case {i}");
    }
}
