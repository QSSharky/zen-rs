// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get filterTitleL10nId()` —
// `src/zen/library/sections/ZenLibraryHistorySection.mjs:284`
// (Q1598 — size 3): the ZERO-SEAM literal getter. Citation:
// ZenLibraryHistorySection.mjs:284 — the queue row Q1598 (own
// line, exact, no range). Pins from probe b174_probe.js L1–L4,
// P-L (Node v24 host-language reimplementation; NOT original-code
// runs). Siblings (name-only — the B169 audit lesson): the three
// same-name search placeholders (Q1531/Q1630/Q1657 — their own
// binaries); the downloads module carries a same-named filter-
// title port with a DIFFERENT literal (full-path call in the
// distinctness test — the B169/B173 precedent).
use rewritten_rust::zen::library::sections::history::filter_title_l10n_id;

/// The PORT-OWNED literal — pinned EXACTLY here (the
/// «library-history-» prefix scheme).
const FILTER_TITLE: &str = "library-history-filter-title";

/// The IN-TEST reference — the literal built from TWO fragments
/// (structurally distinct code path from the unit).
fn ref_filter_title() -> String {
    format!("library-{}-filter-title", "history")
}

#[test]
fn unit_literal_verbatim() {
    // L1: the getter returns EXACTLY «library-history-filter-
    // title» — character-for-character.
    assert_eq!(filter_title_l10n_id(), FILTER_TITLE);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the fragment-built
    // literal).
    assert_eq!(filter_title_l10n_id(), ref_filter_title());
}

#[test]
fn unit_repeated_calls_identical() {
    // Repeated calls return IDENTICAL strings (pure literal read).
    let first = filter_title_l10n_id();
    for _ in 0..5 {
        assert_eq!(filter_title_l10n_id(), first);
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 calls — byte-stable literal.
    for _ in 0..1000 {
        assert_eq!(filter_title_l10n_id(), FILTER_TITLE);
    }
}

#[test]
fn unit_literal_distinct_from_same_name_downloads_port() {
    // The DIFFERENTIAL PIN: the history filter title vs the
    // downloads module's same-named port («library-downloads-
    // filter-title») — the two NEVER share a value (the full-
    // path call keeps the binaries distinct; siblings BY NAME
    // ONLY in comments).
    let history = filter_title_l10n_id();
    let downloads = rewritten_rust::zen::library::sections::downloads::filter_title_l10n_id();
    assert_ne!(history, downloads);
    assert_eq!(history, FILTER_TITLE);
}

#[test]
fn unit_zero_input_surface() {
    // L4 — SECURITY: the getter takes NOTHING and returns a plain
    // String; no seam exists, so no injection-shaped input is even
    // expressible.
    let value = filter_title_l10n_id();
    assert!(value.len() > 0);
    assert!(value.chars().all(|c| !c.is_control()));
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the three-placeholder
    // family — each returns its OWN literal (no cross-talk).
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    assert_eq!(filter_title_l10n_id(), FILTER_TITLE);
    assert_eq!(
        rewritten_rust::zen::library::sections::search::search_placeholder_l10n_id(),
        ""
    );
    assert_eq!(filter_title_l10n_id(), FILTER_TITLE);
    assert_ne!(media, FILTER_TITLE);
}
