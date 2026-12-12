// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::search_placeholder_l10n_id;

#[test]
fn unit_literal_pinned() {
    // Observed contract (`ZenLibraryBoostsSection.mjs:57-59`): the
    // getter returns the pinned literal verbatim.
    assert_eq!(
        search_placeholder_l10n_id(),
        "library-boosts-search-placeholder"
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Constant getter: no receiver state, no inputs — every call
    // yields the same value.
    assert_eq!(search_placeholder_l10n_id(), search_placeholder_l10n_id());
}

#[test]
fn behavioral_equivalence_reference_constant() {
    // Independent reference: the constant as a separate binding; the
    // unit equals it (the forwarder/constant contract).
    const REFERENCE: &str = "library-boosts-search-placeholder";
    assert_eq!(search_placeholder_l10n_id(), REFERENCE);
}

#[test]
fn security_output_surface_is_inert_identifier() {
    // No input domain exists; the only surface is the output. The
    // pinned id is an inert l10n identifier: no markup characters, no
    // scheme separators, no shell metacharacters can ride along.
    let id = search_placeholder_l10n_id();
    assert!(id.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
    assert!(!id.contains('<'));
    assert!(!id.contains('>'));
    assert!(!id.contains(':'));
    assert!(!id.contains(';'));
}

#[test]
fn edge_family_distinctness_against_siblings() {
    // Divergent same-name family (recorded in FINDINGS): the Boosts
    // position is distinct from all five sibling positions' literals —
    // pinning the distinction guards against cross-section mix-ups.
    let mine = search_placeholder_l10n_id();
    let siblings = [
        "places-search-downloads",                  // Q1468 Downloads :104
        "library-history-search-placeholder",       // Q1533 History :280
        "library-media-search-placeholder",         // Q1565 Media :104
        "",                                         // Q1591 Search :51
        "library-space-routing-search-placeholder", // Q1618 SpaceRouting :72
    ];
    for sibling in siblings {
        assert_ne!(mine, sibling);
    }
}
