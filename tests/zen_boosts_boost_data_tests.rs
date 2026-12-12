// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{boost_data, ShareBoostData, ShareBoostEntry, ShareDialogBoost};

fn reference_boost_data(boost: &ShareDialogBoost) -> &ShareBoostData {
    // Independent test reference for the getter chain
    // `return this.boost.boostEntry.boostData;` (ZenBoostShareDialog.mjs:62):
    // the chain read re-derived directly from the carrier, compared by field.
    &boost.boost_entry.boost_data
}

fn sample_boost(name: &str) -> ShareDialogBoost {
    // Carrier of the observed doc-comment shape `{ id, domain, boostEntry }`
    // (ZenBoostShareDialog.mjs:32); observed leaf member `boostName` (:101).
    ShareDialogBoost {
        id: "boost-1".to_string(),
        domain: "example.com".to_string(),
        boost_entry: ShareBoostEntry {
            boost_data: ShareBoostData {
                boost_name: name.to_string(),
            },
        },
    }
}

#[test]
fn unit_projects_two_level_chain() {
    let boost = sample_boost("my-boost");
    let projected = boost_data(&boost);
    assert_eq!(projected.boost_name, "my-boost");
    // The projection IS the chained member (same data, two reads).
    assert_eq!(projected, &boost.boost_entry.boost_data);
}

#[test]
fn edge_carrier_values_and_purity() {
    // Different observed-field values project identically.
    for name in ["", "a", "unicode-\u{1F600}", "longest-boost-name-ever"] {
        let boost = sample_boost(name);
        assert_eq!(boost_data(&boost).boost_name, name);
    }
    // Pure function: no state, repeated calls stable.
    let boost = sample_boost("stable");
    for _ in 0..5 {
        assert_eq!(boost_data(&boost).boost_name, "stable");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let names = ["first", "second", "", "x"];
    for name in names {
        let boost = sample_boost(name);
        assert_eq!(
            boost_data(&boost).boost_name,
            reference_boost_data(&boost).boost_name,
            "mismatch for {name:?}"
        );
    }
    // Structural equality: projection equals the chained member itself.
    let boost = sample_boost("eq");
    assert_eq!(boost_data(&boost), reference_boost_data(&boost));
}

#[test]
fn security_hostile_members_are_passthrough_data() {
    // Inert payloads (labels, never executed) as the observed `boostName`
    // member: the projection has no sink — no DOM, no string consumption,
    // no FFI; returned verbatim as data. Only observed members are carried
    // (no fabricated fields); no panic (infallible field reads).
    let boost = sample_boost("<script>alert(1)</script>");
    assert_eq!(boost_data(&boost).boost_name, "<script>alert(1)</script>");
    let boost = sample_boost("javascript:alert(1)");
    assert_eq!(boost_data(&boost).boost_name, "javascript:alert(1)");
    let boost = sample_boost("; rm -rf /");
    assert_eq!(boost_data(&boost).boost_name, "; rm -rf /");
}
