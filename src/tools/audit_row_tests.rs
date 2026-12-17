/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */
// Changed: clean-room rewrite in Rust; no original code copied.

//! Regression pins for the `audit_row` R2 mirror path selection
//! (B189 fix): when SEVERAL rewrite ports share the canonical name,
//! the R2 row (empty original + name match) must attribute to the
//! port whose OWN doc comment cites THIS row's original file + line
//! — NOT to walk-order first-wins (the Q1661-search.rs vs
//! Q1513-boosts.rs collision lesson — the same cross-module
//! collision class the R3 micro-body waiver (B175) already guards).
//! Lives in a `_tests.rs` sibling (excluded from the audit self-scan,
//! the zen/sync convention).

use super::{regexes, AuditRegexes, Citation, CounterTag, Occ};
use std::collections::{HashMap, HashSet};

fn rx() -> &'static AuditRegexes {
    match regexes() {
        Ok(r) => r,
        Err(e) => panic!("regexes: {e}"),
    }
}

/// A rewrite-side port occurrence: real (non-zero) body, optional
/// doc-comment origin claims (basename, line-range).
fn port(rel: &str, line: usize, cites: Vec<(&str, usize, usize)>) -> Occ {
    Occ {
        name: "on_search_changed".to_string(),
        rel: rel.to_string(),
        line,
        size: 3,
        body: "seam();".to_string(),
        stub_marked: false,
        doc_cites: cites
            .into_iter()
            .map(|(b, l1, l2)| (b.to_string(), l1, l2))
            .collect(),
    }
}

/// An original-side empty-hook occurrence (`onSearchChanged() {}`):
/// zero body tokens → the R2 branch.
fn original(rel: &str, line: usize) -> Occ {
    Occ {
        name: "onSearchChanged".to_string(),
        rel: rel.to_string(),
        line,
        size: 1,
        body: String::new(),
        stub_marked: false,
        doc_cites: Vec::new(),
    }
}

fn run(o: &Occ, rewritten: &[Occ]) -> super::RowPart {
    let can = "on_search_changed".to_string();
    let mut rust_by_canon: HashMap<String, Vec<usize>> = HashMap::new();
    rust_by_canon.insert(can.clone(), (0..rewritten.len()).collect());
    let mut orig_canon_counts: HashMap<String, usize> = HashMap::new();
    orig_canon_counts.insert(can, 5);
    let rw_tokens: Vec<String> = vec![String::new(); rewritten.len()];
    let rw_tok_counts: Vec<usize> = vec![0; rewritten.len()];
    let citations: Vec<Citation> = Vec::new();
    let cp_invisible: HashSet<String> = HashSet::new();
    match super::audit_row(
        rx(),
        o,
        &rust_by_canon,
        &orig_canon_counts,
        rewritten,
        &rw_tokens,
        &rw_tok_counts,
        &citations,
        &cp_invisible,
    ) {
        Ok(part) => part,
        Err(e) => panic!("audit_row failed: {e}"),
    }
}

const BOOSTS: &str = "src/zen/library/sections/boosts.rs";
const DOWNLOADS: &str = "src/zen/library/sections/downloads.rs";
const SEARCH: &str = "src/zen/library/sections/search.rs";

#[test]
fn r2_cited_port_wins_over_walk_order() {
    // The FIX: three same-name ports; the original row is the
    // search-section empty hook (:77). The search port (walk-order
    // index 2) is the ONLY one whose doc cites THIS row's file +
    // line — it must win over the walk-order first (boosts, index 0).
    let o = original("src/zen/library/sections/ZenLibrarySearchSection.mjs", 77);
    let rewritten = vec![
        port(BOOSTS, 80, vec![("ZenLibraryBoostsSection.mjs", 61, 63)]),
        port(
            DOWNLOADS,
            330,
            vec![("ZenLibraryDownloadsSection.mjs", 126, 129)],
        ),
        port(SEARCH, 48, vec![("ZenLibrarySearchSection.mjs", 77, 77)]),
    ];
    let part = run(&o, &rewritten);
    assert_eq!(part.status, "DONE");
    assert_eq!(part.rewritten_path, format!("{SEARCH}:48"));
    assert!(matches!(part.counter, CounterTag::DoneMirror));
}

#[test]
fn r2_no_citation_falls_back_to_walk_order() {
    // The RECORDED fallback: no port claims this row — walk-order
    // first-wins stays (the pre-B189 behaviour, kept for rows whose
    // ports carry no origin claim; absence NOT fabricated).
    let o = original("src/zen/library/sections/ZenLibrarySearchSection.mjs", 77);
    let rewritten = vec![port(BOOSTS, 80, vec![]), port(SEARCH, 48, vec![])];
    let part = run(&o, &rewritten);
    assert_eq!(part.status, "DONE");
    assert_eq!(part.rewritten_path, format!("{BOOSTS}:80"));
}

#[test]
fn r2_single_match_unchanged() {
    // The trivial path is UNCHANGED: one port, no citation — it is
    // chosen (the pre-B189 single-match behaviour).
    let o = original("src/zen/library/sections/ZenLibrarySearchSection.mjs", 77);
    let rewritten = vec![port(SEARCH, 48, vec![])];
    let part = run(&o, &rewritten);
    assert_eq!(part.status, "DONE");
    assert_eq!(part.rewritten_path, format!("{SEARCH}:48"));
}

#[test]
fn r2_cited_file_wrong_line_falls_back() {
    // A port citing the SAME basename but a DIFFERENT line range
    // (77 outside [100, 200]) is NOT a citation match — fallback to
    // walk-order first-wins (the range guard, the R3/B175 signal).
    let o = original("src/zen/library/sections/ZenLibrarySearchSection.mjs", 77);
    let rewritten = vec![
        port(BOOSTS, 80, vec![]),
        port(SEARCH, 48, vec![("ZenLibrarySearchSection.mjs", 100, 200)]),
    ];
    let part = run(&o, &rewritten);
    assert_eq!(part.status, "DONE");
    assert_eq!(part.rewritten_path, format!("{BOOSTS}:80"));
}

#[test]
fn r2_multiple_cited_first_walk_order() {
    // Two ports claim this row (both doc-cite the same file + line)
    // — walk-order first among the CITED set wins (deterministic).
    let o = original("src/zen/library/sections/ZenLibrarySearchSection.mjs", 77);
    let rewritten = vec![
        port(BOOSTS, 80, vec![("ZenLibrarySearchSection.mjs", 77, 77)]),
        port(SEARCH, 48, vec![("ZenLibrarySearchSection.mjs", 77, 77)]),
    ];
    let part = run(&o, &rewritten);
    assert_eq!(part.status, "DONE");
    assert_eq!(part.rewritten_path, format!("{BOOSTS}:80"));
}

#[test]
fn r2_zero_size_cited_port_excluded() {
    // The cited port has a ZERO-size body — it is excluded from
    // impl_matches BEFORE the citation filter, so the fallback
    // (walk-order first among the non-zero ports) applies.
    let o = original("src/zen/library/sections/ZenLibrarySearchSection.mjs", 77);
    let mut zero_cited = port(SEARCH, 48, vec![("ZenLibrarySearchSection.mjs", 77, 77)]);
    zero_cited.size = 0;
    let rewritten = vec![port(BOOSTS, 80, vec![]), zero_cited];
    let part = run(&o, &rewritten);
    assert_eq!(part.status, "DONE");
    assert_eq!(part.rewritten_path, format!("{BOOSTS}:80"));
}
