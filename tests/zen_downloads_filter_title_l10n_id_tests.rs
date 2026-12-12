// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::filter_title_l10n_id;

#[test]
fn unit_literal_pinned() {
    // Observed contract (`ZenLibraryDownloadsSection.mjs:108-110`): the
    // getter returns the pinned literal verbatim.
    assert_eq!(filter_title_l10n_id(), "library-downloads-filter-title");
}

#[test]
fn purity_repeated_calls_identical() {
    // Constant getter: no receiver state, no inputs — every call
    // yields the same value.
    assert_eq!(filter_title_l10n_id(), filter_title_l10n_id());
}

#[test]
fn behavioral_equivalence_reference_constant() {
    // Independent reference: the constant as a separate binding; the
    // unit equals it (the constant contract).
    const REFERENCE: &str = "library-downloads-filter-title";
    assert_eq!(filter_title_l10n_id(), REFERENCE);
}

#[test]
fn security_output_surface_is_inert_identifier() {
    // No input domain exists; the only surface is the output. The
    // pinned id is an inert l10n identifier: no markup characters, no
    // scheme separators, no shell metacharacters can ride along.
    let id = filter_title_l10n_id();
    assert!(id.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    assert!(!id.contains('<'));
    assert!(!id.contains('>'));
    assert!(!id.contains(':'));
    assert!(!id.contains(';'));
}

#[test]
fn edge_family_distinctness_against_siblings() {
    // Divergent same-name family (recorded in FINDINGS): the Downloads
    // position is distinct from all three sibling positions' literals —
    // pinning the distinction guards against cross-section mix-ups
    // (the Search sibling is the empty string).
    let mine = filter_title_l10n_id();
    let siblings = [
        "library-history-filter-title", // Q1534 History :284
        "library-media-filter-title",   // Q1566 Media :108
        "",                             // Q1592 Search :55
    ];
    for sibling in siblings {
        assert_ne!(mine, sibling);
    }
}
