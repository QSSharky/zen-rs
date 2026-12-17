// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get searchPlaceholderL10nId()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:72`
// (Q1684 — size 3): the ZERO-SEAM literal getter — the FOURTH
// member of the placeholder family. Citation:
// ZenLibrarySpaceRoutingSection.mjs:72 — the queue row Q1684
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the boosts/downloads/media/search same-name
// placeholders (Q1512/Q1531/Q1597/Q1630/Q1657 — their own
// binaries). Pins from probe b176_probe.js L1/L2/P-L (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::space_routing::search_placeholder_l10n_id;

/// The PORT-OWNED literal — pinned EXACTLY here (the
/// «library-space-routing-» scheme).
const PLACEHOLDER: &str = "library-space-routing-search-placeholder";

/// The IN-TEST reference — the literal built from TWO fragments
/// (structurally distinct code path from the unit — the B174
/// fragment-reference template).
fn ref_placeholder() -> String {
    format!("library-{}-search-placeholder", "space-routing")
}

#[test]
fn unit_literal_verbatim() {
    // L1: the getter returns EXACTLY «library-space-routing-
    // search-placeholder» — character-for-character (no drift, no
    // trimming, no case change).
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the fragment-built
    // literal).
    assert_eq!(search_placeholder_l10n_id(), ref_placeholder());
}

#[test]
fn unit_repeated_calls_identical() {
    // Repeated calls return IDENTICAL strings (pure literal read).
    let first = search_placeholder_l10n_id();
    for _ in 0..5 {
        assert_eq!(search_placeholder_l10n_id(), first);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 calls — byte-stable literal.
    for _ in 0..1000 {
        assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    }
}

#[test]
fn unit_literal_pairwise_distinct_from_siblings() {
    // L2 — THE DISTINCTNESS PIN: the FOURTH placeholder vs the
    // THREE B174 literals + boosts (full-path calls — the
    // B174/B175 colliding-name precedent).
    let sr = search_placeholder_l10n_id();
    let boosts = rewritten_rust::zen::library::sections::boosts::search_placeholder_l10n_id();
    let downloads = rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id();
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    let search = rewritten_rust::zen::library::sections::search::search_placeholder_l10n_id();
    assert_ne!(sr, boosts);
    assert_ne!(sr, downloads);
    assert_ne!(sr, media);
    assert_ne!(sr, search);
    assert_eq!(sr, PLACEHOLDER);
}

#[test]
fn unit_zero_input_surface() {
    // SECURITY: the getter takes NOTHING and returns a plain
    // String; no seam exists, so no injection-shaped input is even
    // expressible.
    let value = search_placeholder_l10n_id();
    assert!(value.len() > 0);
    assert!(value.chars().all(|c| !c.is_control()));
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving of the WHOLE family (all
    // FOUR placeholders + the EMPTY filter title) — each returns
    // its OWN literal (no cross-talk).
    let history_title = rewritten_rust::zen::library::sections::history::filter_title_l10n_id();
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    assert_eq!(
        rewritten_rust::zen::library::sections::search::filter_title_l10n_id(),
        ""
    );
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    assert_ne!(history_title, PLACEHOLDER);
    assert_eq!(
        rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id(),
        "places-search-downloads"
    );
}
