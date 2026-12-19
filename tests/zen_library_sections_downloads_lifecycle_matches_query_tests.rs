// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#matchesQuery(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:238-244`
// (Q1549): the search-query matcher (the downloads row-helper
// family). Pins from probe b321_probe.js (36/36 — Node v24
// host-language reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::matches_query;

fn name_of(name: &'static str) -> impl FnOnce(u64) -> String {
    move |_: u64| name.to_string()
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_name_hit_true() {
    // MQ1: the name leg hits — TRUE regardless of the url.
    assert!(matches_query(
        1,
        "file",
        name_of("my file.pdf"),
        "https://x.org/y"
    ));
}

#[test]
fn unit_url_hit_true() {
    // MQ2: the name misses, the url hits — TRUE.
    assert!(matches_query(
        1,
        "org",
        name_of("my file.pdf"),
        "https://x.org/y"
    ));
}

#[test]
fn unit_both_miss_false() {
    // MQ3: both legs miss — FALSE.
    assert!(!matches_query(
        1,
        "zzz",
        name_of("my file.pdf"),
        "https://x.org/y"
    ));
}

#[test]
fn unit_empty_query_matches_everything() {
    // MQ4: the empty query — contains("") is true — the name leg
    // ALWAYS hits.
    assert!(matches_query(1, "", name_of("anything"), "anything"));
}

#[test]
fn unit_case_insensitive_both_sides() {
    // MQ5: case-insensitive BOTH sides (the query and the name).
    assert!(matches_query(1, "PDF", name_of("my file.pdf"), "x"));
    assert!(matches_query(1, "pdf", name_of("MY FILE.PDF"), "x"));
}

#[test]
fn unit_partial_substring() {
    // MQ6: a partial (non-word) substring hits.
    assert!(matches_query(1, "ile.p", name_of("my file.pdf"), "x"));
}

#[test]
fn unit_purity_x1000() {
    // MQ7: the matcher is PURE — 1000 identical runs of both
    // outcomes.
    for _ in 0..1000 {
        assert!(matches_query(
            1,
            "file",
            name_of("my file.pdf"),
            "https://x.org/y"
        ));
        assert!(!matches_query(
            1,
            "zzz",
            name_of("my file.pdf"),
            "https://x.org/y"
        ));
    }
}
