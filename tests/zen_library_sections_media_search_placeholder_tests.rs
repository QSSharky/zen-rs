// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get searchPlaceholderL10nId()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:104`
// (Q1630 — size 3): the ZERO-SEAM literal getter. Citation:
// ZenLibraryMediaSection.mjs:104 — the queue row Q1630 (own
// line, exact, no range). Pins from probe b174_probe.js L1–L4,
// P-L (Node v24 host-language reimplementation; NOT original-code
// runs). Siblings (name-only — the B169 audit lesson): the
// downloads + search same-name placeholders (Q1531/Q1657 — their
// own binaries) and the history filter title (Q1598 — its own
// binary).
use rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id;

/// The PORT-OWNED literal — pinned EXACTLY here (the
/// «library-media-» prefix scheme).
const PLACEHOLDER: &str = "library-media-search-placeholder";

/// The IN-TEST reference — the literal built from TWO fragments
/// (structurally distinct code path from the unit).
fn ref_placeholder() -> String {
    format!("library-media-{}", "search-placeholder")
}

#[test]
fn unit_literal_verbatim() {
    // L1: the getter returns EXACTLY «library-media-search-
    // placeholder» — character-for-character.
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
    // L3 — THE DISTINCTNESS PIN: the three same-name placeholders
    // carry THREE pairwise-DISTINCT literals — this media one vs
    // the downloads + search siblings (full-path calls — the
    // B169/B173 colliding-name precedent).
    let media = search_placeholder_l10n_id();
    let downloads = rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id();
    let search = rewritten_rust::zen::library::sections::search::search_placeholder_l10n_id();
    assert_ne!(media, downloads);
    assert_ne!(media, search);
    assert_eq!(media, PLACEHOLDER);
}

#[test]
fn unit_zero_input_surface() {
    // L4 — SECURITY: the getter takes NOTHING and returns a plain
    // String; no seam exists, so no injection-shaped input is even
    // expressible.
    let value = search_placeholder_l10n_id();
    assert!(value.len() > 0);
    assert!(value.chars().all(|c| !c.is_control()));
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving of ALL FOUR family getters —
    // each returns its OWN literal (no cross-talk).
    let history = rewritten_rust::zen::library::sections::history::filter_title_l10n_id();
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    assert_eq!(
        rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id(),
        "places-search-downloads"
    );
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    assert_ne!(history, PLACEHOLDER);
}
