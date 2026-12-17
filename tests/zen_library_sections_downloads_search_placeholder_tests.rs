// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get searchPlaceholderL10nId()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:104`
// (Q1531 — size 3): the ZERO-SEAM literal getter. Citation:
// ZenLibraryDownloadsSection.mjs:104 — the queue row Q1531 (own
// line, exact, no range). Pins from probe b174_probe.js L1–L4,
// P-L (Node v24 host-language reimplementation; NOT original-code
// runs). Siblings (name-only — the B169 audit lesson): the media
// and search same-name placeholders (Q1630/Q1657 — their own
// binaries) and the history filter title (Q1598 — its own binary).
use rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id;

/// The PORT-OWNED literal — pinned EXACTLY here (the
/// «places-» prefix scheme, NOT the «library-» family scheme).
const PLACEHOLDER: &str = "places-search-downloads";

/// The IN-TEST reference — the literal built from TWO fragments
/// (structurally distinct code path from the unit — the
/// `is_moving_tab` test template precedent).
fn ref_placeholder() -> String {
    format!("places-search-{}", "downloads")
}

#[test]
fn unit_literal_verbatim() {
    // L1: the getter returns EXACTLY «places-search-downloads» —
    // character-for-character (no drift, no trimming, no case
    // change).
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
    // Repeated calls return IDENTICAL strings (the getter is a
    // pure literal read — nothing mutates, nothing accumulates).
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
    // carry THREE pairwise-DISTINCT literals — this downloads one
    // vs the media + search siblings (full-path calls — the
    // B169/B173 colliding-name precedent; siblings BY NAME ONLY
    // in comments).
    let downloads = search_placeholder_l10n_id();
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    let search = rewritten_rust::zen::library::sections::search::search_placeholder_l10n_id();
    assert_ne!(downloads, media);
    assert_ne!(downloads, search);
    assert_ne!(media, search);
    assert_eq!(downloads, PLACEHOLDER);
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
    // each returns its OWN literal (no cross-talk; the history
    // filter title — a DIFFERENT canonical name — included).
    let history = rewritten_rust::zen::library::sections::history::filter_title_l10n_id();
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    assert_eq!(
        rewritten_rust::zen::library::sections::search::search_placeholder_l10n_id(),
        ""
    );
    assert_eq!(search_placeholder_l10n_id(), PLACEHOLDER);
    assert_ne!(history, PLACEHOLDER);
    assert_ne!(media, PLACEHOLDER);
}
