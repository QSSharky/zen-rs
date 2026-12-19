// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #shown()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:424`
// (Q1651 — size 11; the leading-`#` private convention is DROPPED
// by the port — the B171 precedent). Citation:
// ZenLibraryMediaSection.mjs:424 — the queue row Q1651 (own line,
// exact; the observation flagged "canonical-name-miss" — resolved:
// `shown` is free, no collision). The folder-filter leg calls the
// DONE base port `is_filter_active` (Q1664 — search.rs:130; the
// `group:option` contains-check — the active-set entries are
// formatted "folder:<path>") DIRECTLY in-crate (the
// `file_group_of` → `media_kind_of` precedent — NOT a seam). Pins
// from probe b347_probe.js SH1–SH7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::media::{shown, MediaItem};
use std::collections::HashSet;

fn run_shown(
    scanned: &[String],
    items: &[MediaItem],
    search_query: &str,
    active_filters: &HashSet<String>,
) -> Vec<MediaItem> {
    shown(scanned, items, search_query, active_filters)
}

/// The three-item model set (the probe's items — the minimal
/// carrier fields name+folder only, the B021/B040 precedent).
fn items() -> Vec<MediaItem> {
    vec![
        MediaItem {
            name: "Photo.PNG".to_string(),
            folder: "pictures".to_string(),
        },
        MediaItem {
            name: "clip.mp4".to_string(),
            folder: "videos".to_string(),
        },
        MediaItem {
            name: "Notes.txt".to_string(),
            folder: "documents".to_string(),
        },
    ]
}

fn names(vec: &[MediaItem]) -> Vec<&str> {
    vec.iter().map(|i| i.name.as_str()).collect()
}

fn active(pairs: &[&str]) -> HashSet<String> {
    pairs.iter().map(|p| p.to_string()).collect()
}

#[test]
fn unit_no_filters_all_pass() {
    // SH1: NO folder filter + NO query (whitespace-only trims to
    // "") — ALL items pass (the double pass-through).
    let scanned = vec!["pictures".to_string()];
    assert_eq!(run_shown(&scanned, &items(), "  ", &active(&[])).len(), 3);
}

#[test]
fn unit_folder_filter_selects() {
    // SH2: the folder filter — ONLY the active folder's items (the
    // is_filter_active leg: "folder:videos" in the active set).
    let scanned = vec!["pictures".to_string(), "videos".to_string()];
    let out = run_shown(&scanned, &items(), "", &active(&["folder:videos"]));
    assert_eq!(names(&out), vec!["clip.mp4"]);
}

#[test]
fn unit_query_case_insensitive_substring() {
    // SH3: the query — trim + lowercase + SUBSTRING
    // (toLowerCase().includes): "  PHOTO " matches "Photo.PNG".
    let out = run_shown(&[], &items(), "  PHOTO ", &active(&[]));
    assert_eq!(names(&out), vec!["Photo.PNG"]);
}

#[test]
fn quirk_active_folder_outside_scan_inert() {
    // SH4: the QUIRK — an ACTIVE folder OUTSIDE the scan leaves
    // the folders list EMPTY (the filter runs over #scanned) → the
    // pass-through leg fires → ALL items (NOT zero — the active
    // filter for a non-scanned folder is inert).
    let scanned = vec!["pictures".to_string()];
    let out = run_shown(&scanned, &items(), "", &active(&["folder:documents"]));
    assert_eq!(out.len(), 3);
}

#[test]
fn unit_whitespace_query_inert() {
    // SH5: the whitespace-only query — trim → "" → the name leg
    // passes all.
    let out = run_shown(&[], &items(), " \t ", &active(&[]));
    assert_eq!(out.len(), 3);
}

#[test]
fn unit_combined_folder_and_query() {
    // SH6: the COMBINED filter — folder AND query (both legs):
    // the active folder keeps pictures, the query keeps Photo.PNG.
    let scanned = vec!["pictures".to_string()];
    let out = run_shown(&scanned, &items(), "photo", &active(&["folder:pictures"]));
    assert_eq!(names(&out), vec!["Photo.PNG"]);
}

#[test]
fn unit_empty_items_answer_empty() {
    // The edge: an empty item list answers [] in every filter
    // shape (the filter never fabricates).
    let scanned = vec!["pictures".to_string()];
    assert_eq!(run_shown(&scanned, &[], "", &active(&[])).len(), 0);
}

#[test]
fn purity_1000_deterministic() {
    // SH7: x1000 — deterministic per input class.
    let scanned = vec!["videos".to_string()];
    for i in 0..1000 {
        let af = if i % 2 == 0 {
            active(&["folder:videos"])
        } else {
            active(&[])
        };
        // The even iterations carry the ACTIVE folder filter (the
        // "folder:videos" entry — the is_filter_active format); the
        // odd ones the empty set. Both legs must be deterministic.
        let q = if i % 3 == 0 { " clip" } else { "" };
        assert_eq!(
            run_shown(&scanned, &items(), q, &af),
            run_shown(&scanned, &items(), q, &af),
            "nondeterministic at i={i}"
        );
    }
}
