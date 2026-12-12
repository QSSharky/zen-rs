// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{active_tabs, ActiveTabsFolder};

fn reference_active_tabs(folder: &ActiveTabsFolder) -> &[String] {
    // Independent test reference for `get activeTabs() { return this._activeTabs; }`.
    &folder.active_tabs
}

#[test]
fn unit_returns_active_tabs_slice() {
    let folder = ActiveTabsFolder::new(vec!["a".into(), "b".into()]);
    assert_eq!(active_tabs(&folder), ["a", "b"]);
}

#[test]
fn unit_empty_active_tabs() {
    let folder = ActiveTabsFolder::new(vec![]);
    assert!(active_tabs(&folder).is_empty());
}

#[test]
fn edge_preserves_order_and_empty_strings_and_no_unknown_kind() {
    let folder = ActiveTabsFolder::new(vec!["b".into(), String::new(), "a".into(), "b".into()]);
    assert_eq!(active_tabs(&folder), ["b", "", "a", "b"]);
}

#[test]
fn edge_no_bounds_no_overflow_no_panic() {
    let huge = "x".repeat(10000);
    let folder = ActiveTabsFolder::new(vec![huge.clone()]);
    assert_eq!(active_tabs(&folder), [huge]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for tabs in [
        vec![],
        vec!["a".into()],
        vec!["a".into(), "b".into()],
        vec![String::new(), "x".into()],
    ] {
        let folder = ActiveTabsFolder::new(tabs);
        assert_eq!(active_tabs(&folder), reference_active_tabs(&folder));
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like tab ids are returned as data; no DOM/FFI/command execution.
    let folder = ActiveTabsFolder::new(vec![
        "<script>alert(1)</script>".into(),
        "; rm -rf /".into(),
    ]);
    assert_eq!(
        active_tabs(&folder),
        ["<script>alert(1)</script>", "; rm -rf /"]
    );
}
