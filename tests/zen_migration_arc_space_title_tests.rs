// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::{arc_space_title, ArcSpace};

fn space(title: Option<&str>, id: &str) -> ArcSpace {
    ArcSpace {
        title: title.map(str::to_string),
        id: id.to_string(),
    }
}

fn reference_title(space: &ArcSpace, index: usize) -> String {
    // Independent test reference for
    // `if (typeof space.title === "string" && space.title.trim()) { return
    // space.title.trim(); } return space.id === kArcDefaultSpaceId ?
    // "Personal" : `Space ${index + 1}`;` (ZenMigrationUtils.sys.mjs:120-123):
    // a match-based shape to the same observed contract.
    let trimmed_own = space
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string);
    match trimmed_own {
        Some(t) => t,
        None => {
            if space.id == "thebrowser.company.defaultPersonalSpaceID" {
                "Personal".to_string()
            } else {
                format!("Space {}", index.wrapping_add(1))
            }
        }
    }
}

#[test]
fn unit_trimmed_non_empty_title_wins() {
    // Observed contract: a string title whose trimmed value is non-empty is
    // returned TRIMMED (`ZenMigrationUtils.sys.mjs:120-122`).
    let got = arc_space_title(&space(Some("  Work  "), "id-1"), 0);
    assert_eq!(got, "Work");
}

#[test]
fn edge_blank_or_missing_title_uses_the_id_branch() {
    // Missing, empty and whitespace-only titles all fall through to the id
    // branch (`:123`): the default personal space id yields "Personal", any
    // other id yields `Space ${index + 1}`.
    let default_id = "thebrowser.company.defaultPersonalSpaceID";
    assert_eq!(arc_space_title(&space(None, default_id), 3), "Personal");
    assert_eq!(arc_space_title(&space(Some(""), default_id), 3), "Personal");
    assert_eq!(
        arc_space_title(&space(Some("   "), default_id), 3),
        "Personal"
    );
    assert_eq!(arc_space_title(&space(None, "other"), 3), "Space 4");
    assert_eq!(arc_space_title(&space(Some(" "), "other"), 3), "Space 4");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let default_id = "thebrowser.company.defaultPersonalSpaceID";
    let cases = [
        (space(Some("Home"), default_id), 0usize),
        (space(Some("  "), default_id), 7),
        (space(None, "x"), 0),
        (space(Some("Tabbed\t"), "y"), 41),
    ];
    for (s, i) in &cases {
        assert_eq!(arc_space_title(s, *i), reference_title(s, *i));
    }
}

#[test]
fn unit_default_space_id_constant_is_observed() {
    // The id comparison uses the observed constant
    // `"thebrowser.company.defaultPersonalSpaceID"` (`:39`); the literal
    // `"Personal"` is the observed fallback (`:123`).
    let got = arc_space_title(&space(None, "thebrowser.company.defaultPersonalSpaceID"), 0);
    assert_eq!(got, "Personal");
    // A near-miss id is NOT the default — it takes the numbered branch.
    let near = arc_space_title(&space(None, "thebrowser.company.defaultPersonalSpaceId"), 0);
    assert_eq!(near, "Space 1");
}

#[test]
fn edge_index_zero_and_extreme_do_not_overflow() {
    // `index + 1` at the template position (`:123`): index 0 → "Space 1";
    // `usize::MAX` widens to u128 without an overflow panic (JS would give
    // the bignum string there — recorded divergence note in the unit doc).
    assert_eq!(arc_space_title(&space(None, "other"), 0), "Space 1");
    assert_eq!(
        arc_space_title(&space(None, "other"), usize::MAX),
        "Space 18446744073709551616"
    );
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — title and id are plain data; the template builds
    // `"Space N"` from the index only; nothing is resolved, no DOM, no FFI,
    // no command execution, no panic.
    let got = arc_space_title(&space(Some("<script>alert(1)</script>"), "other"), 0);
    assert_eq!(got, "<script>alert(1)</script>");
    let got = arc_space_title(&space(None, "javascript:alert(1)"), 0);
    assert_eq!(got, "Space 1");
    let got = arc_space_title(&space(Some("; rm -rf /"), "other"), 0);
    assert_eq!(got, "; rm -rf /");
}
