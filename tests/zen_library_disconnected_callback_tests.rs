// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `disconnectedCallback()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:179`
// (Q1718 — size 21): the MIRROR of the connected removals (the
// THREE data-changed + the observer remove + the resize
// disconnect + «dragend» + «scroll» capture + the TWO event
// loops) + the cleanup legs (the refresh-timer clear + the
// sizing-timer clear + the OPTIONAL library chain: «sizing»
// removeAttribute THEN «--zen-library-content-width»
// removeProperty) — the 33/31-leg order. Citation:
// ZenLibrarySpacesSection.mjs:179 — the queue row Q1718 (own
// line, exact, no range). Pins from probe b215_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code
// runs). The port lives in spaces_lifecycle.rs (the B167/B179
// collision precedent — the full module path is the reached
// one; the import below ends in the FULL function-name segment).
use rewritten_rust::zen::library::sections::spaces_lifecycle::{
    connected_callback, disconnected_callback,
};
use std::cell::RefCell;

// The IN-TEST reference event lists — an independent copy of the
// VERBATIM names.
const CONTAINED_REF: [&str; 8] = [
    "TabGrouped",
    "TabUngrouped",
    "TabGroupCreate",
    "TabGroupRemovedFromDOM",
    "FolderGrouped",
    "FolderUngrouped",
    "TabGroupCollapse",
    "TabGroupExpand",
];
const STRIP_REF: [&str; 13] = [
    "TabOpen",
    "TabClose",
    "TabMove",
    "TabPinned",
    "TabUnpinned",
    "TabHide",
    "TabShow",
    "TabAttrModified",
    "TabGrouped",
    "TabUngrouped",
    "TabGroupCreate",
    "TabGroupRemoved",
    "TabGroupMoved",
];

/// The IN-TEST reference — the removal order model (33 legs with
/// the library; 31 without).
fn ref_disconnected(
    dc: u64,
    de: u64,
    sc: u64,
    ce: u64,
    se: u64,
    obs: u64,
    library: Option<u64>,
) -> Vec<String> {
    let mut legs = vec![
        "super".to_string(),
        format!("remW:ZenWorkspaceDataChanged:{dc}"),
        format!("remW:ZenWorkspacesUIUpdate:{dc}"),
        format!("remW:ZenCompactMode:Toggled:{dc}"),
        format!("remObs:{obs}:zen-space-gradient-update"),
        "resizeDis".to_string(),
        format!("remW:dragend:{de}"),
        format!("remS:scroll:{sc}:true"),
    ];
    for event_type in CONTAINED_REF {
        legs.push(format!("remS:{event_type}:{ce}:true"));
    }
    for event_type in STRIP_REF {
        legs.push(format!("remW:{event_type}:{se}"));
    }
    legs.push("clearRefresh".to_string());
    legs.push("clearSizing".to_string());
    if let Some(lib) = library {
        legs.push(format!("remAttr:{lib}:sizing"));
        legs.push(format!("remProp:{lib}:--zen-library-content-width"));
    }
    legs
}

fn run_connected_mirror(order: &RefCell<Vec<String>>, el: u64, dc: u64, de: u64) {
    // The connected side for the family mirror (only the window
    // + self event legs matter — the handler spread).
    connected_callback(
        || order.borrow_mut().push("super".to_string()),
        el,
        |name, handle| order.borrow_mut().push(format!("addW:{name}:{handle}")),
        dc,
        |observer, topic| order.borrow_mut().push(format!("obs:{observer}:{topic}")),
        22,
        |element| order.borrow_mut().push(format!("resize:{element}")),
        de,
        |name, handle, capture| {
            order
                .borrow_mut()
                .push(format!("addS:{name}:{handle}:{capture}"))
        },
        55,
        66,
        77,
    );
}

fn run_disconnected(
    order: &RefCell<Vec<String>>,
    dc: u64,
    de: u64,
    sc: u64,
    ce: u64,
    se: u64,
    obs: u64,
    library: Option<u64>,
) {
    disconnected_callback(
        || order.borrow_mut().push("super".to_string()),
        |name, handle| order.borrow_mut().push(format!("remW:{name}:{handle}")),
        dc,
        |observer, topic| {
            order
                .borrow_mut()
                .push(format!("remObs:{observer}:{topic}"))
        },
        obs,
        || order.borrow_mut().push("resizeDis".to_string()),
        |name, handle, capture| {
            order
                .borrow_mut()
                .push(format!("remS:{name}:{handle}:{capture}"))
        },
        de,
        sc,
        ce,
        se,
        || order.borrow_mut().push("clearRefresh".to_string()),
        || order.borrow_mut().push("clearSizing".to_string()),
        library,
        |lib, name| order.borrow_mut().push(format!("remAttr:{lib}:{name}")),
        |lib, name| order.borrow_mut().push(format!("remProp:{lib}:{name}")),
    );
}

#[test]
fn unit_order_full_reference_with_library() {
    // P2: the full 33-leg order — super FIRST, the mirrored
    // removals, the cleanup legs, the library chain LAST.
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 11, 44, 55, 66, 77, 22, Some(88));
    assert_eq!(
        *order.borrow(),
        ref_disconnected(11, 44, 55, 66, 77, 22, Some(88))
    );
}

#[test]
fn unit_null_library_31_legs() {
    // P2: the None library → NEITHER library leg (the optional
    // chain skips BOTH); the rest of the order unchanged (31).
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 11, 44, 55, 66, 77, 22, None);
    let legs = order.borrow();
    assert_eq!(legs.len(), 31);
    assert!(!legs.iter().any(|l| l.starts_with("remAttr")));
    assert!(!legs.iter().any(|l| l.starts_with("remProp")));
    assert_eq!(legs[0], "super");
}

#[test]
fn unit_library_leg_order_verbatim() {
    // P2: the library chain — removeAttribute BEFORE
    // removeProperty (order); BOTH literals VERBATIM (they flow
    // through the seams — the leg pins them).
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 11, 44, 55, 66, 77, 22, Some(88));
    let legs = order.borrow();
    assert_eq!(legs[31], "remAttr:88:sizing");
    assert_eq!(legs[32], "remProp:88:--zen-library-content-width");
}

#[test]
fn unit_cleanup_legs_after_events() {
    // P2: the cleanup legs run AFTER all 29 event legs —
    // clearRefresh at index 29, clearSizing at 30.
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 11, 44, 55, 66, 77, 22, None);
    let legs = order.borrow();
    assert_eq!(legs[29], "clearRefresh");
    assert_eq!(legs[30], "clearSizing");
}

#[test]
fn unit_three_removals_and_topic() {
    // P2: the THREE data-changed removals (ONE handler) + the
    // observer topic + the resize disconnect + «dragend».
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 11, 44, 55, 66, 77, 22, None);
    let legs = order.borrow();
    assert_eq!(legs[1], "remW:ZenWorkspaceDataChanged:11");
    assert_eq!(legs[2], "remW:ZenWorkspacesUIUpdate:11");
    assert_eq!(legs[3], "remW:ZenCompactMode:Toggled:11");
    assert_eq!(legs[4], "remObs:22:zen-space-gradient-update");
    assert_eq!(legs[5], "resizeDis");
    assert_eq!(legs[6], "remW:dragend:44");
}

#[test]
fn purity_x1000() {
    // The removal is a pure leg sequence — 1000 runs alternating
    // the library Some/None: the leg count stable (33/31), super
    // first, the cleanup legs at 29/30.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let library = if i % 2 == 0 { Some(i) } else { None };
        run_disconnected(&order, i, i + 1, i + 2, i + 3, i + 4, i + 5, library);
        let legs = order.borrow();
        let expect = if library.is_some() { 33 } else { 31 };
        assert_eq!(legs.len(), expect, "case {i}");
        assert_eq!(legs[0], "super", "case {i}");
        assert_eq!(legs[29], "clearRefresh", "case {i}");
        assert_eq!(legs[30], "clearSizing", "case {i}");
    }
}

#[test]
fn security_extreme_handles() {
    // u64::MAX / 0 handles pass through VERBATIM (the leg
    // interpolation is exact — no truncation, no wrap).
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 0, u64::MAX, 0, u64::MAX, 0, u64::MAX, Some(0));
    let legs = order.borrow();
    assert_eq!(legs[1], "remW:ZenWorkspaceDataChanged:0");
    assert_eq!(
        legs[4],
        format!("remObs:{}:zen-space-gradient-update", u64::MAX)
    );
    assert_eq!(legs[31], format!("remAttr:0:sizing"));
    assert_eq!(legs[32], "remProp:0:--zen-library-content-width");
}

#[test]
fn family_mirror_connected() {
    // The connected port MUST have added exactly what the
    // disconnected port removes: the window + self event name
    // sequences (with handlers + capture flags) — the mirror pin
    // (the reverse direction of the connected bin).
    let add_order = RefCell::new(Vec::new());
    let rem_order = RefCell::new(Vec::new());
    run_connected_mirror(&add_order, 33, 11, 44);
    run_disconnected(&rem_order, 11, 44, 55, 66, 77, 22, None);
    let added_window: Vec<String> = add_order
        .borrow()
        .iter()
        .filter(|l| l.starts_with("addW:"))
        .map(|l| l[4..].to_string())
        .collect();
    let removed_window: Vec<String> = rem_order
        .borrow()
        .iter()
        .filter(|l| l.starts_with("remW:"))
        .map(|l| l[4..].to_string())
        .collect();
    assert_eq!(added_window, removed_window);
    let added_self: Vec<String> = add_order
        .borrow()
        .iter()
        .filter(|l| l.starts_with("addS:"))
        .map(|l| l[4..].to_string())
        .collect();
    let removed_self: Vec<String> = rem_order
        .borrow()
        .iter()
        .filter(|l| l.starts_with("remS:"))
        .map(|l| l[4..].to_string())
        .collect();
    assert_eq!(added_self, removed_self);
}

#[test]
fn unit_capture_true_on_self_legs_only() {
    // P2: the capture=true VERBATIM literal — the 9 self removal
    // legs carry it; the 17 window removal legs carry NO capture
    // segment (the mirror of the connected side).
    let order = RefCell::new(Vec::new());
    run_disconnected(&order, 11, 44, 55, 66, 77, 22, None);
    let legs = order.borrow();
    let self_legs: Vec<&String> = legs.iter().filter(|l| l.starts_with("remS:")).collect();
    assert_eq!(self_legs.len(), 9);
    assert!(self_legs.iter().all(|l| l.ends_with(":true")));
    let window_legs: Vec<&String> = legs.iter().filter(|l| l.starts_with("remW:")).collect();
    assert_eq!(window_legs.len(), 17);
    assert!(window_legs.iter().all(|l| !l.contains(":true")));
}
