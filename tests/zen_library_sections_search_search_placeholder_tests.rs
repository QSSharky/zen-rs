// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get searchPlaceholderL10nId()` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:51`
// (Q1657 — size 3): the ZERO-SEAM EMPTY-literal getter. Citation:
// ZenLibrarySearchSection.mjs:51 — the queue row Q1657 (own
// line, exact, no range). Pins from probe b174_probe.js L1–L4,
// P-L (Node v24 host-language reimplementation; NOT original-code
// runs). Siblings (name-only — the B169 audit lesson): the
// downloads + media same-name placeholders (Q1531/Q1630 — their
// own binaries) and the history filter title (Q1598 — its own
// binary).
use rewritten_rust::zen::library::sections::search::search_placeholder_l10n_id;

/// The IN-TEST reference — the empty literal built from an empty
/// fragment join (structurally distinct code path from the unit).
fn ref_placeholder() -> String {
    vec![String::new()].join("")
}

#[test]
fn unit_empty_literal_verbatim() {
    // L2 — THE EMPTY-LITERAL PIN: the getter returns EXACTLY the
    // EMPTY string — a port that «helpfully» returned a non-empty
    // default would fail this pin.
    assert_eq!(search_placeholder_l10n_id(), "");
    assert_eq!(search_placeholder_l10n_id().len(), 0);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the empty fragment
    // join).
    assert_eq!(search_placeholder_l10n_id(), ref_placeholder());
}

#[test]
fn unit_repeated_calls_identical() {
    // Repeated calls return IDENTICAL empty strings (pure literal
    // read — nothing accumulates).
    for _ in 0..5 {
        assert_eq!(search_placeholder_l10n_id(), "");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 calls — byte-stable empty literal.
    for _ in 0..1000 {
        assert_eq!(search_placeholder_l10n_id(), "");
    }
}

#[test]
fn unit_literal_pairwise_distinct_from_siblings() {
    // L3 — THE DISTINCTNESS PIN: the empty literal vs the TWO
    // non-empty same-name siblings (downloads «places-…» + media
    // «library-media-…» — full-path calls — the B169/B173
    // colliding-name precedent).
    let search = search_placeholder_l10n_id();
    let downloads = rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id();
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    assert_ne!(search, downloads);
    assert_ne!(search, media);
    assert_ne!(downloads, media);
    assert_eq!(search, "");
}

#[test]
fn unit_zero_input_surface() {
    // L4 — SECURITY: the getter takes NOTHING and returns a plain
    // String; no seam exists, so no injection-shaped input is even
    // expressible.
    let value = search_placeholder_l10n_id();
    assert!(value.is_empty());
    assert!(value.chars().all(|c| !c.is_control()));
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving of ALL FOUR family getters —
    // each returns its OWN literal (the empty one included; no
    // cross-talk).
    let history = rewritten_rust::zen::library::sections::history::filter_title_l10n_id();
    assert_eq!(search_placeholder_l10n_id(), "");
    assert_eq!(
        rewritten_rust::zen::library::sections::downloads::search_placeholder_l10n_id(),
        "places-search-downloads"
    );
    assert_eq!(search_placeholder_l10n_id(), "");
    assert_ne!(history, "");
}
