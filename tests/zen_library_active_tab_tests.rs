// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{active_tab, ZenLibrary};

fn reference_active_tab(library: &ZenLibrary) -> &str {
    // Independent test reference for original `get activeTab() { return this._activeTab; }`.
    &library.active_tab
}

#[test]
fn unit_returns_active_tab() {
    let mut library = ZenLibrary::new();
    library.active_tab = "history".into();
    assert_eq!(active_tab(&library), "history");
}

#[test]
fn unit_empty_active_tab() {
    let library = ZenLibrary::new();
    assert_eq!(active_tab(&library), "");
}

#[test]
fn edge_empty_and_arbitrary_values_no_unknown_kind() {
    let mut library = ZenLibrary::new();
    library.active_tab = "\0".into();
    assert_eq!(active_tab(&library), "\0");
    library.active_tab = "unknown".into();
    assert_eq!(active_tab(&library), "unknown");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for tab in [
        "",
        "history",
        "downloads",
        "unknown",
        "\0",
        "<script>alert(1)</script>",
    ] {
        let mut library = ZenLibrary::new();
        library.active_tab = tab.into();
        assert_eq!(active_tab(&library), reference_active_tab(&library));
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like active tab is returned as data; no DOM/FFI/command/unknown.
    let mut library = ZenLibrary::new();
    library.active_tab = "<script>alert(1)</script>; rm -rf /".into();
    assert_eq!(active_tab(&library), "<script>alert(1)</script>; rm -rf /");
}
