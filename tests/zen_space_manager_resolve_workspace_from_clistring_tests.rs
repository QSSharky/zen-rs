// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resolveWorkspaceFromCLIString(value,
// lieToMe)` — `src/zen/spaces/ZenSpaceManager.mjs:806` (Q2680):
// the CLI-string resolution with the two-leg predicate. Pins from
// probe b123_probe.js P4 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::{resolve_workspace_from_clistring, CliWorkspaceCandidate};

fn candidates() -> Vec<CliWorkspaceCandidate> {
    vec![
        CliWorkspaceCandidate {
            uuid: "ws-1".into(),
            name: Some("Alpha".into()),
        },
        CliWorkspaceCandidate {
            uuid: "ws-2".into(),
            name: None,
        },
        CliWorkspaceCandidate {
            uuid: "ws-3".into(),
            name: Some("Gamma".into()),
        },
    ]
}

#[test]
fn unit_empty_guard() {
    // P4a: `!value` — the empty string is the only falsy string;
    // the loader NEVER fires (the guard precedes the try).
    let fired = std::cell::Cell::new(false);
    let got = resolve_workspace_from_clistring("", false, |_| {
        fired.set(true);
        Ok(candidates())
    });
    assert_eq!(got, None);
    assert!(!fired.get());
}

#[test]
fn unit_uuid_leg() {
    // P4b: the uuid leg — strict equality.
    let got = resolve_workspace_from_clistring("ws-1", false, |_| Ok(candidates()));
    assert_eq!(got.map(|w| w.uuid), Some("ws-1".into()));
}

#[test]
fn unit_name_leg_case_insensitive() {
    // P4c/P4d: the name leg folds BOTH sides — "alpha"/"ALPHA"/
    // "Alpha" all match the name "Alpha".
    for value in ["alpha", "ALPHA", "Alpha", "aLpHa"] {
        let got = resolve_workspace_from_clistring(value, false, |_| Ok(candidates()));
        assert_eq!(got.map(|w| w.uuid), Some("ws-1".into()), "value={value}");
    }
}

#[test]
fn unit_no_name_uuid_leg_only() {
    // P4e: a name-less workspace — the `?.` fails the name leg;
    // only the uuid leg can match it.
    let got = resolve_workspace_from_clistring("ws-2", false, |_| Ok(candidates()));
    assert_eq!(got.map(|w| w.uuid), Some("ws-2".into()));
    // The absent name never matches any value (not even "").
    let got2 = resolve_workspace_from_clistring("zzz", false, |_| Ok(candidates()));
    assert_eq!(got2, None);
}

#[test]
fn unit_not_found_null() {
    // P4f: no match — `|| null` (folded None).
    let got = resolve_workspace_from_clistring("zzz", false, |_| Ok(candidates()));
    assert_eq!(got, None);
}

#[test]
fn unit_throw_null() {
    // P4g: the loader throws — the catch leg yields null (None).
    let got = resolve_workspace_from_clistring("ws-1", false, |_| Err(()));
    assert_eq!(got, None);
}

#[test]
fn unit_lietome_passthrough() {
    // P4h: the lieToMe flag PASSES THROUGH to the loader (the
    // value witness — the seam receives EXACTLY the port's
    // parameter).
    let mut seen = std::cell::Cell::new(false);
    let got = resolve_workspace_from_clistring("ws-1", true, |lie| {
        seen.set(lie);
        Ok(candidates())
    });
    assert!(seen.get());
    assert_eq!(got.map(|w| w.uuid), Some("ws-1".into()));
    // The default-false leg (JS `lieToMe = false`).
    let mut seen2 = std::cell::Cell::new(true);
    resolve_workspace_from_clistring("ws-1", false, |lie| {
        seen2.set(lie);
        Ok(candidates())
    });
    assert!(!seen2.get());
}

#[test]
fn unit_first_match_wins() {
    // The find semantics: uuid beats a later name match by ORDER
    // (the first candidate satisfying either leg wins).
    let ordered = vec![
        CliWorkspaceCandidate {
            uuid: "x".into(),
            name: Some("Target".into()),
        },
        CliWorkspaceCandidate {
            uuid: "target".into(),
            name: None,
        },
    ];
    let got = resolve_workspace_from_clistring("target", false, |_| Ok(ordered));
    // "target" ≠ uuid "x"; name "Target" folds to "target" — the
    // FIRST candidate matches on the name leg.
    assert_eq!(got.map(|w| w.uuid), Some("x".into()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:807-821): explicit
    // guards and a position loop.
    let reference = |value: &str, list: &[CliWorkspaceCandidate]| -> Option<usize> {
        if value.is_empty() {
            return None;
        }
        let lower = value.to_lowercase();
        for (index, candidate) in list.iter().enumerate() {
            let uuid_leg = candidate.uuid == value;
            let name_leg = match &candidate.name {
                Some(name) => name.to_lowercase() == lower,
                None => false,
            };
            if uuid_leg || name_leg {
                return Some(index);
            }
        }
        None
    };
    let list = candidates();
    for value in ["ws-1", "ws-2", "alpha", "GAMMA", "zzz", ""] {
        let got = resolve_workspace_from_clistring(value, false, |_| Ok(list.clone()));
        let expected = reference(value, &list).map(|i| list[i].clone());
        assert_eq!(got, expected, "value={value}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results.
    for i in 0..1000 {
        let value = ["ws-1", "alpha", "zzz"][i % 3];
        let got = resolve_workspace_from_clistring(value, false, |_| Ok(candidates()));
        let expected = match value {
            "ws-1" => "ws-1",
            "alpha" => "ws-1",
            _ => "",
        };
        assert_eq!(got.map(|w| w.uuid).unwrap_or_default(), expected, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The domain is &str + bool + list: hostile values are inert
    // data (compared/folded, never interpreted); the resolution is
    // total.
    for value in [
        "<script>alert(1)</script>",
        "'; rm -rf /",
        "АЛЬФА",
        "",
        "ws-1",
    ] {
        let _ = resolve_workspace_from_clistring(value, true, |_| Ok(candidates()));
    }
}
