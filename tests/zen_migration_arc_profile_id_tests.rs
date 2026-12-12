// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::{arc_profile_id, ArcCustomProfile, ArcProfileMarker};

fn marker_with(basename: Option<&str>) -> ArcProfileMarker {
    ArcProfileMarker {
        custom: basename.map(|b| ArcCustomProfile {
            directory_basename: Some(b.to_string()),
        }),
    }
}

fn reference_profile_id(marker: &ArcProfileMarker) -> String {
    // Independent test reference for
    // `return typeof directory === "string" && directory ? directory :
    // kArcDefaultProfile;` (ZenMigrationUtils.sys.mjs:114-116): a different
    // code shape (if-chain building the expected value) to the same observed
    // contract — non-empty directory basename wins, everything else is the
    // default.
    let mut result = String::from("Default");
    if let Some(custom) = &marker.custom {
        if let Some(dir) = &custom.directory_basename {
            if !dir.is_empty() {
                result = dir.clone();
            }
        }
    }
    result
}

#[test]
fn unit_returns_non_empty_directory_basename() {
    // Observed contract: a non-empty `directoryBasename` string is returned
    // verbatim (`ZenMigrationUtils.sys.mjs:113-116`).
    let got = arc_profile_id(&marker_with(Some("profile-x")));
    assert_eq!(got, "profile-x");
}

#[test]
fn edge_every_missing_link_falls_back_to_default() {
    // The `?.` chain: no custom map, no `_0` slot payload, and the empty
    // string (falsy after the typeof check) — all three yield the observed
    // default `"Default"` (`kArcDefaultProfile`, `:54`).
    let no_custom = ArcProfileMarker { custom: None };
    let empty_slot = ArcProfileMarker {
        custom: Some(ArcCustomProfile {
            directory_basename: None,
        }),
    };
    assert_eq!(arc_profile_id(&no_custom), "Default");
    assert_eq!(arc_profile_id(&empty_slot), "Default");
    assert_eq!(arc_profile_id(&marker_with(Some(""))), "Default");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        marker_with(Some("profile-x")),
        marker_with(Some("")),
        marker_with(None),
        ArcProfileMarker { custom: None },
    ];
    for case in &cases {
        assert_eq!(arc_profile_id(case), reference_profile_id(case));
    }
}

#[test]
fn unit_default_is_the_observed_constant_not_a_directory() {
    // The fallback is the observed constant `"Default"` (`:54`), distinct
    // from any directory value the carrier can hold.
    let got = arc_profile_id(&ArcProfileMarker { custom: None });
    assert_eq!(got, "Default");
    assert_ne!(got, "profile-x");
    assert_ne!(got, "");
}

#[test]
fn edge_directory_is_not_trimmed_here() {
    // Observation: this position truthiness-checks only — no `.trim()`
    // (contrast `arcSpaceTitle` `:120-121`); surrounding whitespace is part
    // of the returned value.
    let got = arc_profile_id(&marker_with(Some(" profile ")));
    assert_eq!(got, " profile ");
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — carried as opaque strings, returned verbatim; nothing
    // is resolved, no DOM, no FFI, no command execution, no panic. The
    // migration's caller side (`:369`, `:385`) is a separate position.
    let got = arc_profile_id(&marker_with(Some("<script>alert(1)</script>")));
    assert_eq!(got, "<script>alert(1)</script>");
    let got = arc_profile_id(&marker_with(Some("javascript:alert(1)")));
    assert_eq!(got, "javascript:alert(1)");
    let got = arc_profile_id(&marker_with(Some("; rm -rf /")));
    assert_eq!(got, "; rm -rf /");
}
