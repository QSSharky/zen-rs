// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get searchPlaceholderL10nId()` —
// `src/zen/library/sections/ZenLibraryHistorySection.mjs:280`
// (Q1597 — size 3): the history-section search-placeholder l10n id —
// ZERO-SEAM literal getter (the body IS the literal, port-owned
// VERBATIM). Citation: ZenLibraryHistorySection.mjs:280 — the queue
// row Q1597 (own line, exact, no range). FAMILY: the
// six-placeholder set (the B168 lesson — pairwise-DISTINCT
// literals); siblings: the downloads Q1531 («places-search-downloads»
// — the odd literal out), the media Q1630, the search Q1657, the
// space-routing and boosts ports — their own binaries. Pins from
// probe b191_probe.js L1/L3/L4 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::history::search_placeholder_l10n_id;

#[test]
fn unit_literal_verbatim() {
    // L1: the body IS the literal — VERBATIM, no transformation.
    assert_eq!(
        search_placeholder_l10n_id(),
        "library-history-search-placeholder"
    );
}

#[test]
fn unit_no_arguments_zero_seam() {
    // L4: the zero-seam shape — the call takes NO arguments (the
    // type-level pin: a data/host argument would not compile).
    let out: String = search_placeholder_l10n_id();
    assert!(!out.is_empty());
}

#[test]
fn unit_pure_repeat() {
    // L4: PURE — repeated calls give the identical answer (no host
    // state, no drift).
    for _ in 0..100 {
        assert_eq!(
            search_placeholder_l10n_id(),
            "library-history-search-placeholder"
        );
    }
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference (the literal
    // written HERE, not imported — the independent-reference
    // convention).
    let reference = "library-history-search-placeholder".to_string();
    assert_eq!(search_placeholder_l10n_id(), reference);
}

#[test]
fn unit_family_distinctness() {
    // L3 (the B168 lesson): the placeholder family carries
    // PAIRWISE-DISTINCT literals — the six same-name ports never
    // share a value (full-path imports — the B174 convention).
    let family = [
        search_placeholder_l10n_id(),
        rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id(),
        rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id(),
        rewritten_rust::zen::library::sections::boosts::search_placeholder_l10n_id(),
        rewritten_rust::zen::library::sections::space_routing::search_placeholder_l10n_id(),
    ];
    for i in 0..family.len() {
        for j in (i + 1)..family.len() {
            assert_ne!(family[i], family[j], "pair {i}/{j}");
        }
    }
    // The odd literal out (downloads — «places-search-downloads»,
    // the B169-recorded shape).
    assert_eq!(family[1], "places-search-downloads");
}

#[test]
fn unit_family_twin_media_placeholder() {
    // Family-shape twin (Q1630 — the media placeholder, full path):
    // SAME SHAPE (zero-seam literal getter), DIFFERENT literal —
    // the twin pin in both directions.
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    assert_eq!(media, "library-media-search-placeholder");
    assert_ne!(search_placeholder_l10n_id(), media);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the literal is exact every round.
    for _ in 0..1000 {
        assert_eq!(
            search_placeholder_l10n_id(),
            "library-history-search-placeholder"
        );
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the zero-seam shape IS the security pin — the port
    // takes NO arguments, reads NO host state, exposes NO data path
    // beyond the literal (the type-level pin above). No DOM, no
    // FFI, no panic.
    let a = search_placeholder_l10n_id();
    let b = search_placeholder_l10n_id();
    assert_eq!(a, b);
    assert!(a.starts_with("library-"));
}
