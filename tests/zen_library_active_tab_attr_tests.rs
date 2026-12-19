// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room ATTRIBUTION unit: `get activeTab()` —
// `src/zen/library/ZenLibrary.mjs:225-227` (Q1344 — size 3):
// the field pass-through getter. Citation: ZenLibrary.mjs:225 —
// the queue row Q1344 (own line, exact, no range). The port
// `active_tab` lives in zen_library.rs:105 (the early-batch
// port — the queue row stayed NOT_STARTED on the
// canonical-name-collision; this bin attributes the row). Pins
// from probe b323_probe.js (54/54 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::{active_tab, ZenLibrary};

// The IN-TEST reference — an independent pass-through model.
fn ref_active_tab(library: &ZenLibrary) -> &str {
    // JS: return this._activeTab;
    &library.active_tab
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_returns_field_value() {
    // AT1: the getter returns the field VERBATIM.
    let mut library = ZenLibrary::new();
    library.active_tab = "tab-1".to_string();
    assert_eq!(active_tab(&library), "tab-1");
}

#[test]
fn unit_empty_field() {
    // AT1b: the empty string passes through.
    let library = ZenLibrary::new();
    assert_eq!(active_tab(&library), "");
}

#[test]
fn unit_reference_model() {
    // AT1 chain: the port matches the independent reference.
    let mut library = ZenLibrary::new();
    library.active_tab = "history".to_string();
    assert_eq!(active_tab(&library), ref_active_tab(&library));
}

#[test]
fn unit_mutation_visible() {
    // AT1 chain: a field mutation is visible through the getter.
    let mut library = ZenLibrary::new();
    library.active_tab = "a".to_string();
    assert_eq!(active_tab(&library), "a");
    library.active_tab = "b".to_string();
    assert_eq!(active_tab(&library), "b");
}

#[test]
fn unit_repeat_stable() {
    // AT1 chain: repeated reads are STABLE (pure).
    let mut library = ZenLibrary::new();
    library.active_tab = "x".to_string();
    assert_eq!(active_tab(&library), "x");
    assert_eq!(active_tab(&library), "x");
    assert_eq!(active_tab(&library), "x");
}

#[test]
fn unit_long_value() {
    // AT1 chain: a long value passes through whole.
    let mut library = ZenLibrary::new();
    library.active_tab = "a-long-tab-identifier".to_string();
    assert_eq!(active_tab(&library), "a-long-tab-identifier");
}

#[test]
fn unit_purity_x1000() {
    // AT2: the getter is PURE — 1000 runs.
    let library = ZenLibrary::new();
    for _ in 0..1000 {
        assert_eq!(active_tab(&library), "");
    }
}
