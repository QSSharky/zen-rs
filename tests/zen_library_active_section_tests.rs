// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{active_section, ZenLibrary, ZenLibrarySection};

struct TestSection {
    tag: String,
}

impl ZenLibrarySection for TestSection {
    fn id(&self) -> String {
        self.tag.clone()
    }
    fn label(&self) -> String {
        self.tag.clone()
    }
    fn tab_label(&self) -> Option<String> {
        None
    }
    fn render(&self, _library: &ZenLibrary) -> String {
        self.tag.clone()
    }
}

fn library_with(sections: &[(&str, &str)], active_tab: &str) -> ZenLibrary {
    let mut library = ZenLibrary::new();
    for (key, tag) in sections {
        library.zen_library_sections.insert(
            (*key).to_string(),
            Box::new(TestSection {
                tag: (*tag).to_string(),
            }),
        );
    }
    library.active_tab = active_tab.to_string();
    library
}

fn reference_lookup(library: &ZenLibrary) -> Option<String> {
    // Independent reference: a fold over the entries with key equality — a distinct mechanism
    // from the unit's `HashMap::get`.
    let mut found: Option<String> = None;
    for (key, section) in library.zen_library_sections.iter() {
        if key == library.active_tab.as_str() {
            found = Some(section.id());
        }
    }
    found
}

#[test]
fn unit_returns_section_for_active_tab() {
    let library = library_with(
        &[
            ("history", "history-section"),
            ("downloads", "downloads-section"),
        ],
        "history",
    );
    assert_eq!(
        active_section(&library).map(|s| s.id()).as_deref(),
        Some("history-section")
    );
}

#[test]
fn unit_none_when_key_missing() {
    // `ZenLibrary::new()`: empty sections map, empty `active_tab` — the lookup misses.
    assert!(active_section(&ZenLibrary::new()).is_none());
    let library = library_with(&[("history", "history-section")], "missing");
    assert!(active_section(&library).is_none());
}

#[test]
fn edge_empty_key_and_no_unknown_kind() {
    let library = library_with(&[("", "empty-key")], "");
    assert_eq!(
        active_section(&library).map(|s| s.id()).as_deref(),
        Some("empty-key")
    );
    let other = library_with(&[("", "empty-key")], "unknown");
    assert!(active_section(&other).is_none());
}

#[test]
fn edge_no_panic_on_arbitrary_active_tab() {
    let mut library = library_with(&[("a", "a-section")], "a");
    library.active_tab = "\0".to_string();
    assert!(active_section(&library).is_none());
    library.active_tab = "a\0".to_string();
    assert!(active_section(&library).is_none());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let sections = &[
        ("history", "history-section"),
        ("downloads", "downloads-section"),
        ("", "empty-key"),
    ];
    for key in ["history", "downloads", "", "missing", "HISTORY", "\0"] {
        let library = library_with(sections, key);
        assert_eq!(
            active_section(&library).map(|s| s.id()).as_deref(),
            reference_lookup(&library).as_deref()
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like keys are lookup strings only; no DOM/FFI/command
    // execution — the unit is a plain hash lookup.
    let library = library_with(
        &[
            ("<script>alert(1)</script>", "script-key"),
            ("; rm -rf /", "rm-key"),
            ("javascript:void(0)", "js-key"),
        ],
        "<script>alert(1)</script>",
    );
    assert_eq!(
        active_section(&library).map(|s| s.id()).as_deref(),
        Some("script-key")
    );
    let rm = library_with(&[("; rm -rf /", "rm-key")], "; rm -rf /");
    assert_eq!(
        active_section(&rm).map(|s| s.id()).as_deref(),
        Some("rm-key")
    );
    let js = library_with(&[("javascript:void(0)", "js-key")], "javascript:void(0)");
    assert_eq!(
        active_section(&js).map(|s| s.id()).as_deref(),
        Some("js-key")
    );
}
