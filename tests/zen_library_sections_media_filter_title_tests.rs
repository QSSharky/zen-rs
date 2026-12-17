// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get filterTitleL10nId()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:108`
// (Q1631 — size 3): the media-section filter-title l10n id —
// ZERO-SEAM literal getter (the body IS the literal, port-owned
// VERBATIM). Citation: ZenLibraryMediaSection.mjs:108 — the queue
// row Q1631 (own line, exact, no range). FAMILY: the filter-title
// set (the B168/B173 lesson — pairwise-DISTINCT literals; the
// search-section port carries the EMPTY literal «» — the recorded
// quirk); siblings: the downloads Q1469, the history Q1598, the
// search port — their own binaries. Pins from probe b191_probe.js
// L2/L3/L4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::sections::media::filter_title_l10n_id;

#[test]
fn unit_literal_verbatim() {
    // L2: the body IS the literal — VERBATIM, no transformation.
    assert_eq!(filter_title_l10n_id(), "library-media-filter-title");
}

#[test]
fn unit_no_arguments_zero_seam() {
    // L4: the zero-seam shape — the call takes NO arguments (the
    // type-level pin).
    let out: String = filter_title_l10n_id();
    assert!(!out.is_empty());
}

#[test]
fn unit_pure_repeat() {
    // L4: PURE — repeated calls give the identical answer.
    for _ in 0..100 {
        assert_eq!(filter_title_l10n_id(), "library-media-filter-title");
    }
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference (the literal
    // written HERE, not imported).
    let reference = "library-media-filter-title".to_string();
    assert_eq!(filter_title_l10n_id(), reference);
}

#[test]
fn unit_family_distinctness() {
    // L3 (the B168/B173 lesson): the filter-title family carries
    // PAIRWISE-DISTINCT literals — including the search-section
    // EMPTY literal (the recorded quirk — the search getter returns
    // «»).
    let family = [
        filter_title_l10n_id(),
        rewritten_rust::zen::library::sections::downloads::filter_title_l10n_id(),
        rewritten_rust::zen::library::sections::history::filter_title_l10n_id(),
        rewritten_rust::zen::library::sections::search::filter_title_l10n_id(),
    ];
    assert_eq!(family[1], "library-downloads-filter-title");
    assert_eq!(family[2], "library-history-filter-title");
    assert_eq!(family[3], "", "the search-section empty literal (quirk)");
    for i in 0..family.len() {
        for j in (i + 1)..family.len() {
            assert_ne!(family[i], family[j], "pair {i}/{j}");
        }
    }
}

#[test]
fn unit_family_twin_history_filter() {
    // Family-shape twin (Q1598 — the history filter-title, full
    // path): SAME SHAPE (zero-seam literal getter), DIFFERENT
    // literal.
    let hist = rewritten_rust::zen::library::sections::history::filter_title_l10n_id();
    assert_eq!(hist, "library-history-filter-title");
    assert_ne!(filter_title_l10n_id(), hist);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the literal is exact every round.
    for _ in 0..1000 {
        assert_eq!(filter_title_l10n_id(), "library-media-filter-title");
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the zero-seam shape IS the security pin — NO
    // arguments, NO host state, NO data path beyond the literal.
    // No DOM, no FFI, no panic.
    let a = filter_title_l10n_id();
    let b = filter_title_l10n_id();
    assert_eq!(a, b);
    assert!(a.starts_with("library-"));
}
