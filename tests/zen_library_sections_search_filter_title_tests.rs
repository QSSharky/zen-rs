// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get filterTitleL10nId()` —
// `src/zen/library/sections/ZenLibrarySearchSection.mjs:55`
// (Q1658 — size 3): the ZERO-SEAM EMPTY-literal getter.
// Citation: ZenLibrarySearchSection.mjs:55 — the queue row Q1658
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the history filter title (Q1598 — its own
// binary) and the downloads filter-title home (Q1532/Q1631);
// the four-placeholder family (Q1512/Q1531/Q1597/Q1630/
// Q1657/Q1684 — their own binaries). Pins from probe b176_probe.
// js L1/L2/P-L (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::sections::search::filter_title_l10n_id;

/// The IN-TEST reference — the empty literal built from an empty
/// two-fragment concat (structurally distinct code path from the
/// unit — the B174 fragment-reference template).
fn ref_filter_title() -> String {
    ["", ""].concat()
}

#[test]
fn unit_empty_literal_verbatim() {
    // L1/L2 — THE EMPTY-LITERAL PIN: the getter returns EXACTLY
    // the EMPTY string — a port that «helpfully» returned a
    // non-empty default would fail this pin.
    assert_eq!(filter_title_l10n_id(), "");
    assert_eq!(filter_title_l10n_id().len(), 0);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the empty two-fragment
    // concat).
    assert_eq!(filter_title_l10n_id(), ref_filter_title());
}

#[test]
fn unit_repeated_calls_identical() {
    // Repeated calls return IDENTICAL empty strings (pure literal
    // read — nothing accumulates).
    for _ in 0..5 {
        assert_eq!(filter_title_l10n_id(), "");
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 calls — byte-stable empty literal.
    for _ in 0..1000 {
        assert_eq!(filter_title_l10n_id(), "");
    }
}

#[test]
fn unit_literal_distinct_from_siblings() {
    // L2 — THE DISTINCTNESS PIN: this EMPTY filter title vs the
    // TWO non-empty filter-title siblings (history + downloads —
    // full-path calls — the B174/B175 precedent).
    let search = filter_title_l10n_id();
    let history = rewritten_rust::zen::library::sections::history::filter_title_l10n_id();
    let downloads = rewritten_rust::zen::library::sections::downloads::filter_title_l10n_id();
    assert_ne!(search, history);
    assert_ne!(search, downloads);
    assert_ne!(history, downloads);
    assert_eq!(search, "");
}

#[test]
fn unit_zero_input_surface() {
    // SECURITY: the getter takes NOTHING and returns a plain
    // String; no seam exists, so no injection-shaped input is even
    // expressible.
    let value = filter_title_l10n_id();
    assert!(value.is_empty());
    assert!(value.chars().all(|c| !c.is_control()));
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the placeholder family
    // (all FOUR members — full-path calls) — each returns its OWN
    // literal (no cross-talk).
    let media = rewritten_rust::zen::library::sections::media::search_placeholder_l10n_id();
    assert_eq!(filter_title_l10n_id(), "");
    assert_eq!(
        rewritten_rust::zen::library::sections::space_routing::search_placeholder_l10n_id(),
        "library-space-routing-search-placeholder"
    );
    assert_eq!(filter_title_l10n_id(), "");
    assert_ne!(media, "");
    assert_ne!(
        rewritten_rust::zen::library::sections::boosts::search_placeholder_l10n_id(),
        ""
    );
}
