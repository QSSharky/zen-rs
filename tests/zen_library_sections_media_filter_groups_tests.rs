// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get filterGroups()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:112`
// (Q1632 — size 15). Citation: ZenLibraryMediaSection.mjs:112 —
// the queue row Q1632 (own line, exact; the observation flagged
// "stub-body...R3" — resolved: the getter body is real logic, the
// R3 stub was the queue's misread). COLLISION: the canonical
// `filter_groups` name is bound to the search base stub (Q1659 —
// search.rs:112) via the sections-level explicit shadow (the
// B174/B346 convention — the binding is UNCHANGED); this binary
// imports the media override via its FULL module path. CARRIER
// REUSE: search.rs FilterGroup/FilterOption AS-IS (the B344
// convention). Pins from probe b347_probe.js FG1–FG7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::media::filter_groups;
use rewritten_rust::zen::library::sections::search::{FilterGroup, FilterOption};

fn run_filter_groups(
    enabled: bool,
    scanned: &[String],
    filename_of: impl Fn(&str) -> String,
) -> Vec<FilterGroup> {
    filter_groups(enabled, scanned, filename_of)
}

/// The filename seam (the PathUtils.filename stand-in — the host
/// wires the basename; the test models it as F(path)).
fn fname(path: &str) -> String {
    format!("F({path})")
}

fn scan(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

#[test]
fn unit_disabled_answer_empty() {
    // FG1: disabled — the empty list (the guard's first leg;
    // !this.#enabled).
    assert_eq!(run_filter_groups(false, &scan(&["a", "b"]), fname), vec![]);
}

#[test]
fn quirk_single_folder_answer_empty() {
    // FG2: the QUIRK — enabled but ONE scanned folder answers NO
    // groups (the guard needs length >= 2 — one folder is not
    // enough for a filter).
    assert_eq!(run_filter_groups(true, &scan(&["only"]), fname), vec![]);
}

#[test]
fn unit_empty_scan_answer_empty() {
    // FG3: the empty scan — [] (the same guard leg).
    assert_eq!(run_filter_groups(true, &scan(&[]), fname), vec![]);
}

#[test]
fn unit_two_folders_one_group() {
    // FG4: TWO folders — ONE group with the verbatim literals
    // (id "folder" + titleL10nId "library-media-filter-folders").
    let groups = run_filter_groups(true, &scan(&["a", "b"]), fname);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].id, "folder");
    assert_eq!(groups[0].title_l10n_id, "library-media-filter-folders");
    assert_eq!(groups[0].options.len(), 2);
}

#[test]
fn unit_options_mapping() {
    // FG5: the options mapping — id = the path VERBATIM, label =
    // the seam result (one call per path — the map shape); the
    // l10n/icon/disabled keys are ABSENT in the JS object (all
    // None — the undefined ride).
    let groups = run_filter_groups(true, &scan(&["a", "b"]), fname);
    assert_eq!(
        groups[0].options,
        vec![
            FilterOption {
                id: "a".to_string(),
                l10n_id: None,
                label: Some(fname("a")),
                icon: None,
                disabled: None,
            },
            FilterOption {
                id: "b".to_string(),
                l10n_id: None,
                label: Some(fname("b")),
                icon: None,
                disabled: None,
            },
        ]
    );
}

#[test]
fn unit_exclusive_none() {
    // FG6: NO exclusive key in the JS object — None (the
    // undefined ride; the JSDoc exclusive is OPTIONAL and the
    // media group never sets it).
    let groups = run_filter_groups(true, &scan(&["a", "b"]), fname);
    assert_eq!(groups[0].exclusive, None);
}

#[test]
fn unit_scan_order_preserved() {
    // The map keeps the scan order: three folders → three options
    // in the SAME order (the id column proves it).
    let groups = run_filter_groups(true, &scan(&["x", "y", "z"]), fname);
    let ids: Vec<&str> = groups[0].options.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, vec!["x", "y", "z"]);
}

#[test]
fn purity_1000_deterministic() {
    // FG7: x1000 — deterministic per scan shape.
    for i in 0..1000 {
        let en = i % 2 == 0;
        let scanned = if i % 3 == 0 {
            scan(&["a"])
        } else {
            scan(&["a", "b", "c"])
        };
        assert_eq!(
            run_filter_groups(en, &scanned, fname),
            run_filter_groups(en, &scanned, fname),
            "nondeterministic at i={i}"
        );
    }
}
