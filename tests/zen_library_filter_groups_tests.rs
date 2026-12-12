// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{filter_groups, FilterGroup, FilterOption};

#[test]
fn unit_base_returns_empty_group_list() {
    // The base contract (`ZenLibrarySearchSection.mjs:69-71`): `return [];`
    let groups = filter_groups();
    assert!(groups.is_empty());
    assert_eq!(groups, Vec::<FilterGroup>::new());
}

#[test]
fn unit_carrier_shape_matches_jsdoc_contract() {
    // JSDoc `:65-67`: {id: string, titleL10nId: string, exclusive?: boolean,
    // options: {id: string, l10nId?: string, label?: string, icon?: string,
    // disabled?: boolean}[]}. The modeled shape pinned — including the
    // optionality of every optional member (the base itself constructs
    // none; the carriers serve the family's future sister positions).
    let full = FilterOption {
        id: "id".to_string(),
        l10n_id: Some("l10n".to_string()),
        label: Some("label".to_string()),
        icon: Some("icon".to_string()),
        disabled: Some(false),
    };
    let minimal = FilterOption {
        id: "id".to_string(),
        l10n_id: None,
        label: None,
        icon: None,
        disabled: None,
    };
    let group = FilterGroup {
        id: "when".to_string(),
        title_l10n_id: "t".to_string(),
        exclusive: Some(true),
        options: vec![full.clone(), minimal.clone()],
    };
    assert_eq!(group.id, "when");
    assert_eq!(group.title_l10n_id, "t");
    assert_eq!(group.exclusive, Some(true));
    assert_eq!(group.options.len(), 2);
    assert_eq!(group.options[0], full);
    assert_eq!(group.options[1], minimal);
    assert_ne!(full, minimal);
}

#[test]
fn behavioral_matches_independent_reference_over_repeated_calls() {
    // Independent reference: the base contract is a constant empty list —
    // no state, no arguments, no input to vary.
    for _ in 0..16 {
        assert_eq!(filter_groups(), Vec::<FilterGroup>::new());
    }
}

#[test]
fn purity_repeated_calls_yield_independent_values() {
    let a = filter_groups();
    let mut b = filter_groups();
    b.push(FilterGroup {
        id: "x".to_string(),
        title_l10n_id: "t".to_string(),
        exclusive: None,
        options: vec![],
    });
    assert!(a.is_empty()); // mutating b does not affect a — independent values
    assert_eq!(b.len(), 1);
}

#[test]
fn edge_empty_contract_holds_independent_of_carrier_construction() {
    // Consumer `:197`: `if (!this.filterGroups.length) { return null; }` —
    // the base's empty list is exactly the contract that hides the filter
    // panel; building carriers (for the sisters' positions) never changes
    // the base return value — no shared state.
    let _opt = FilterOption {
        id: "o".to_string(),
        l10n_id: None,
        label: None,
        icon: None,
        disabled: None,
    };
    let _grp = FilterGroup {
        id: "g".to_string(),
        title_l10n_id: "t".to_string(),
        exclusive: Some(true),
        options: vec![],
    };
    assert!(filter_groups().is_empty());
    assert!(filter_groups().is_empty());
}

#[test]
fn security_carrier_accepts_inert_payloads_verbatim() {
    // The base takes no arguments — no injection surface at this position.
    // The carriers are pure data shapes: inert payloads pass through
    // verbatim (no sanitization at the type level — recorded).
    let payload = "<script>alert(1)</script>";
    let opt = FilterOption {
        id: payload.to_string(),
        l10n_id: Some(payload.to_string()),
        label: Some(payload.to_string()),
        icon: Some(payload.to_string()),
        disabled: Some(true),
    };
    let grp = FilterGroup {
        id: payload.to_string(),
        title_l10n_id: payload.to_string(),
        exclusive: Some(false),
        options: vec![opt.clone()],
    };
    assert_eq!(grp.options[0].id, payload);
    assert_eq!(grp.options[0].l10n_id.as_deref(), Some(payload));
    assert_eq!(grp.options[0].disabled, Some(true));
    assert!(filter_groups().is_empty());
}

#[test]
fn family_base_empty_sisters_are_separate_positions() {
    // Divergent family (B038 rule — canonical name at the queue head,
    // sisters module-prefixed when their own rows reach the head): the
    // three sisters are separate positions with their own queue rows —
    // Downloads :112 (Q1505), History :288 (Q1571), Media :112 (Q1603).
    // The base contract pinned here: always empty.
    for _ in 0..8 {
        assert!(filter_groups().is_empty());
    }
}
