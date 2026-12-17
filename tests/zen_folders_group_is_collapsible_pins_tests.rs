// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `groupIsCollapsiblePins(group)` —
// `src/zen/folders/ZenFolders.mjs:34` (Q1111): the
// collapsible-pins predicate (`group?.tagName.toLowerCase() ===
// "zen-workspace-collapsible-pins"` — the VERBATIM literal; the
// optional chain → Option, absent group → FALSE). Family
// import: ZenFoldersManager (the unrelated MOCKED stub METHOD
// with the same name coexists — the B128 default). Pins from
// probe b142_probe.js P1/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:34 — the queue row Q1111 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{group_is_collapsible_pins, ZenFoldersManager};

/// Run the port; the group handle the seam receives lands in
/// `received`.
fn run_capturing(group: Option<u64>, tag_name: &str, received: &Rc<RefCell<Vec<u64>>>) -> bool {
    let r = Rc::clone(received);
    group_is_collapsible_pins(group, move |g| {
        r.borrow_mut().push(g);
        tag_name.to_string()
    })
}

/// Independent reference (ZenFolders.mjs:35): the explicit
/// optional-chain formulation — the absent group yields
/// undefined, and undefined === the literal is FALSE.
fn reference(group: Option<u64>, tag_name: &str) -> bool {
    match group {
        Some(_) => tag_name.to_lowercase() == "zen-workspace-collapsible-pins",
        None => false,
    }
}

#[test]
fn unit_mixed_case_matches() {
    // P1a: the port lowercases — a mixed-case tagName matches.
    assert!(group_is_collapsible_pins(Some(1), |_| {
        "Zen-Workspace-Collapsible-Pins".to_string()
    }));
}

#[test]
fn unit_other_tag_false() {
    // P1b: a different tagName -> FALSE.
    assert!(!group_is_collapsible_pins(Some(1), |_| {
        "zen-workspace-pins".to_string()
    }));
}

#[test]
fn unit_absent_group_false() {
    // P1c: the optional chain — the absent group -> FALSE (no
    // crash; the seam is NEVER reached).
    let received = Rc::new(RefCell::new(Vec::new()));
    assert!(!run_capturing(
        None,
        "zen-workspace-collapsible-pins",
        &received
    ));
    assert!(received.borrow().is_empty());
}

#[test]
fn unit_literal_verbatim() {
    // P1d: the VERBATIM literal — the exact lowercase tag
    // matches.
    assert!(group_is_collapsible_pins(Some(1), |_| {
        "zen-workspace-collapsible-pins".to_string()
    }));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The group × tagName matrix against the independent
    // reference.
    for group in [None, Some(1_u64), Some(u64::MAX)] {
        for tag in [
            "zen-workspace-collapsible-pins",
            "ZEN-WORKSPACE-COLLAPSIBLE-PINS",
            "Zen-Workspace-Collapsible-Pins",
            "other",
            "",
        ] {
            let received = Rc::new(RefCell::new(Vec::new()));
            assert_eq!(
                run_capturing(group, tag, &received),
                reference(group, tag),
                "group={group:?} tag={tag}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical result each time.
    for i in 0..1000 {
        assert!(
            group_is_collapsible_pins(Some(1), |_| {
                "ZEN-WORKSPACE-COLLAPSIBLE-PINS".to_string()
            }),
            "i={i}"
        );
        assert!(
            !group_is_collapsible_pins(Some(1), |_| "x".to_string()),
            "i={i}"
        );
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P7a/P7b: the group handle is OPAQUE (it travels verbatim
    // into the seam; u64::MAX); the literal is FIXED (the port
    // owns it).
    let received = Rc::new(RefCell::new(Vec::new()));
    assert!(run_capturing(
        Some(u64::MAX),
        "zen-workspace-collapsible-pins",
        &received
    ));
    assert_eq!(*received.borrow(), vec![u64::MAX]);
}

#[test]
fn family_link_stub_method_coexists() {
    // P8d: the folders manager keeps an unrelated MOCKED stub
    // METHOD with the SAME name (the B128 default: stubs are
    // NOT touched). The free function (this port) is the real
    // one — they coexist (method vs free function, distinct
    // items). The stub returns true unconditionally; the real
    // port computes.
    let manager = ZenFoldersManager::new();
    assert!(manager.group_is_collapsible_pins("anything")); // stub: always true
                                                            // the real port decides by tagName:
    assert!(!group_is_collapsible_pins(Some(1), |_| "other".to_string()));
    assert!(group_is_collapsible_pins(Some(1), |_| {
        "zen-workspace-collapsible-pins".to_string()
    }));
}
