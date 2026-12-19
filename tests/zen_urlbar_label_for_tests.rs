// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `labelFor(l10nId)` —
// `src/zen/urlbar/ZenUBGlobalActions.sys.mjs:359`
// (Q3100 — size 10, the urlbar global-actions family quartet).
// Citation: ZenUBGlobalActions.sys.mjs:359 — the queue row Q3100
// (own line, exact). The module-level `labels = new Map()` (`:351`)
// rides as the CALLER-OWNED &mut HashMap (the B089/B040 precedent);
// the observer clear()-leg (Services.obs — :353) is HOST-SIDE.
// Pins from probe b348_probe.js LF1–LF8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::label_for;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

fn run_label_for(
    l10n_id: &str,
    l10n_format: impl FnOnce(&str) -> String,
    labels: &mut HashMap<String, String>,
) -> String {
    label_for(l10n_id, l10n_format, labels)
}

#[test]
fn unit_cache_miss_calls_format_once() {
    // LF1: the cache MISS — the format leg runs once, the value
    // rides, and the key caches (the truthy result).
    let mut labels = HashMap::new();
    let calls = Cell::new(0usize);
    let out = run_label_for(
        "zen-action-focus-on",
        |id| {
            calls.set(calls.get() + 1);
            format!("L:{id}")
        },
        &mut labels,
    );
    assert_eq!(out, "L:zen-action-focus-on");
    assert_eq!(calls.get(), 1);
    assert_eq!(
        labels.get("zen-action-focus-on").map(String::as_str),
        Some("L:zen-action-focus-on")
    );
}

#[test]
fn unit_cache_hit_skips_format() {
    // LF2: the cache HIT — the format leg does NOT run (count 0)
    // and the CACHED value rides (not the format result).
    let mut labels = HashMap::new();
    labels.insert("k".to_string(), "cached".to_string());
    let calls = Cell::new(0usize);
    let out = run_label_for(
        "k",
        |id| {
            calls.set(calls.get() + 1);
            format!("fresh:{id}")
        },
        &mut labels,
    );
    assert_eq!(out, "cached");
    assert_eq!(calls.get(), 0);
}

#[test]
fn quirk_falsy_not_cached() {
    // LF3: the QUIRK — an EMPTY (falsy) result is NOT cached (the
    // `if (label)` truthy leg): the next call runs the format leg
    // AGAIN (the falsy retry — the key stays absent).
    let mut labels = HashMap::new();
    let first = run_label_for("k", |_| String::new(), &mut labels);
    let second = run_label_for("k", |_| String::new(), &mut labels);
    assert_eq!(first, "");
    assert_eq!(second, "");
    assert!(!labels.contains_key("k"), "the falsy answer must NOT cache");
}

#[test]
fn unit_truthy_cached_count_stays() {
    // LF4: after a truthy cache the format count STAYS at 1 across
    // repeated calls (the hit path).
    let mut labels = HashMap::new();
    let calls = Cell::new(0usize);
    for _ in 0..3 {
        let out = run_label_for(
            "k",
            |id| {
                calls.set(calls.get() + 1);
                format!("real:{id}")
            },
            &mut labels,
        );
        assert_eq!(out, "real:k");
    }
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_key_independence() {
    // LF5: two ids cache separately (the map grows per key).
    let mut labels = HashMap::new();
    let a = run_label_for("a", |id| format!("L:{id}"), &mut labels);
    let b = run_label_for("b", |id| format!("L:{id}"), &mut labels);
    assert_eq!(a, "L:a");
    assert_eq!(b, "L:b");
    assert_eq!(labels.len(), 2);
}

#[test]
fn unit_caller_owned_cache() {
    // LF6: the caller-owned cache — a FRESH map starts empty
    // (miss → format runs); a PRE-POPULATED map hits without the
    // format leg (the B089/B040 convention — the cache is NOT
    // module-global in the port).
    let calls = Cell::new(0usize);
    let mut fresh = HashMap::new();
    let mut pre = HashMap::new();
    pre.insert("k".to_string(), "pre".to_string());
    let fresh_out = run_label_for(
        "k",
        |_| {
            calls.set(calls.get() + 1);
            "fresh-value".to_string()
        },
        &mut fresh,
    );
    let pre_out = run_label_for("k", |_| "should-not-run".to_string(), &mut pre);
    assert_eq!(fresh_out, "fresh-value");
    assert_eq!(pre_out, "pre");
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_composition_id_rides() {
    // LF7: the composition witness — the format seam receives the
    // SAME id verbatim (the in-crate composition to
    // format_value_sync — the id rides through BOTH hops).
    let mut labels = HashMap::new();
    let seen = RefCell::new(String::new());
    let out = run_label_for(
        "zen-key",
        |id| {
            seen.replace(id.to_string());
            format!("v:{id}")
        },
        &mut labels,
    );
    assert_eq!(out, "v:zen-key");
    assert_eq!(seen.borrow().as_str(), "zen-key");
}

#[test]
fn purity_1000_deterministic() {
    // LF8: x1000 — deterministic per call shape (the fresh-cache
    // miss + the warm-cache hit answer the same).
    for i in 0..1000 {
        let mut labels = HashMap::new();
        let a = run_label_for("k", |id| format!("v{i}:{id}"), &mut labels);
        let b = run_label_for("k", |id| format!("WRONG:{id}"), &mut labels);
        assert_eq!(a, format!("v{i}:k"), "nondeterministic at i={i}");
        assert_eq!(b, a, "the cached hit must ride the first value");
    }
}
