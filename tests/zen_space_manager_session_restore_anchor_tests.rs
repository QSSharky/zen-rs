// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#sessionRestoreAnchor(aContainer)`
// — `src/zen/spaces/ZenSpaceManager.mjs:613` (Q2663): the
// insertion anchor (essentials → null; otherwise firstChild).
// Pins from probe b125_probe.js P4/P6/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::session_restore_anchor;

const ESSENTIALS_CLASS: &str = "zen-essentials-container";

#[test]
fn unit_essentials_null() {
    // P4a: the essentials container — NULL (shared between
    // spaces; a restore only ever ADDS to what is already there).
    let got = session_restore_anchor(1, |_, _| true, |_| Some(9));
    assert_eq!(got, None);
}

#[test]
fn unit_literal_verbatim() {
    // P4b: the class literal "zen-essentials-container" —
    // VERBATIM, reaches the classList seam.
    let mut seen = String::new();
    session_restore_anchor(
        1,
        |_, cls| {
            seen = cls.to_string();
            false
        },
        |_| None,
    );
    assert_eq!(seen, ESSENTIALS_CLASS);
    assert_eq!(seen, "zen-essentials-container");
}

#[test]
fn unit_normal_first_child() {
    // P4c: the regular section — firstChild (the restored tabs go
    // in FRONT of the startup tab).
    let got = session_restore_anchor(2, |_, _| false, |c| Some(c * 10));
    assert_eq!(got, Some(20));
}

#[test]
fn unit_empty_section_null() {
    // P4d: an empty section — firstChild is null, the port
    // returns None (BOTH legs can yield null).
    let got = session_restore_anchor(3, |_, _| false, |_| None);
    assert_eq!(got, None);
}

#[test]
fn unit_essentials_never_queries_first_child() {
    // The two null legs are DIFFERENT paths: the essentials leg
    // returns BEFORE the firstChild query (the seam never fires).
    let fired = std::cell::Cell::new(false);
    let got = session_restore_anchor(
        1,
        |_, _| true,
        |_| {
            fired.set(true);
            Some(9)
        },
    );
    assert_eq!(got, None);
    assert!(!fired.get());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:614-620): the
    // class test via a Vec of classes.
    let reference = |classes: &[&str], first: Option<u64>| -> Option<u64> {
        if classes.contains(&"zen-essentials-container") {
            None
        } else {
            first
        }
    };
    for (classes, first) in [
        (vec!["zen-essentials-container"], Some(1_u64)),
        (vec!["other"], Some(2_u64)),
        (vec![], None),
    ] {
        let got = session_restore_anchor(1, |_, _| classes.contains(&ESSENTIALS_CLASS), |_| first);
        assert_eq!(got, reference(&classes, first));
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical outcome per container shape.
    for i in 0..1000 {
        let essentials = i % 3 == 0;
        let first = Some(i as u64);
        let got = session_restore_anchor(1, |_, _| essentials, |_| first);
        let expected = if essentials { None } else { first };
        assert_eq!(got, expected, "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The class literal is FIXED in the port; the container handle
    // is inert data — no interpretation surface.
    let mut seen = String::new();
    session_restore_anchor(
        u64::MAX,
        |_, cls| {
            seen = cls.to_string();
            false
        },
        |_| None,
    );
    assert_eq!(seen, ESSENTIALS_CLASS);
    assert!(!seen.contains(' '));
}

#[test]
fn family_link_q2660_q2661() {
    // P6b/P6 family: the anchor feeds the Q2661 flush
    // insertBefore(fragment, anchor) (:585 host-side); the
    // fragment side is the Q2660 sibling (this bin's neighbor).
    use rewritten_rust::zen::spaces::get_session_restore_fragment;
    let fragment = get_session_restore_fragment(5, |_| None, || 77, |_, _| {});
    let anchor = session_restore_anchor(5, |_, _| false, |_| Some(1));
    // The flush pairs them: (fragment, anchor) — host-side.
    assert_eq!((fragment, anchor), (77, Some(1)));
}
