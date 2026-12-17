// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `connectedCallback()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:162`
// (Q1717 — size 16): super + the THREE window data-changed
// listeners («ZenWorkspaceDataChanged»/«ZenWorkspacesUIUpdate»/
// «ZenCompactMode:Toggled» — ONE handler forwards three times) +
// the observer add (the «zen-space-gradient-update» topic, :20) +
// the resize observe + «dragend» + «scroll» (capture=true) + the
// 8-event CONTAINED loop (capture=true) + the 13-event STRIP
// loop (NO capture) — the 29-leg order. Citation:
// ZenLibrarySpacesSection.mjs:162 — the queue row Q1717 (own
// line, exact, no range). Pins from probe b215_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code
// runs). The port lives in spaces_lifecycle.rs (the B167/B179
// collision precedent — the full module path is the reached one;
// the import below ends in the FULL function-name segment).
use rewritten_rust::zen::library::sections::spaces_lifecycle::{
    connected_callback, disconnected_callback,
};
use std::cell::RefCell;

// The IN-TEST reference event lists — an independent copy of the
// VERBATIM names (the port carries its own private copy; the
// reference-equality + corner tests pin the list contents).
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

/// The IN-TEST reference — the 29-leg registration order model.
fn ref_connected(dc: u64, de: u64, sc: u64, ce: u64, se: u64, obs: u64, el: u64) -> Vec<String> {
    let mut legs = vec![
        "super".to_string(),
        format!("addW:ZenWorkspaceDataChanged:{dc}"),
        format!("addW:ZenWorkspacesUIUpdate:{dc}"),
        format!("addW:ZenCompactMode:Toggled:{dc}"),
        format!("obs:{obs}:zen-space-gradient-update"),
        format!("resize:{el}"),
        format!("addW:dragend:{de}"),
        format!("addS:scroll:{sc}:true"),
    ];
    for event_type in CONTAINED_REF {
        legs.push(format!("addS:{event_type}:{ce}:true"));
    }
    for event_type in STRIP_REF {
        legs.push(format!("addW:{event_type}:{se}"));
    }
    legs
}

fn run_connected(
    order: &RefCell<Vec<String>>,
    el: u64,
    dc: u64,
    de: u64,
    sc: u64,
    ce: u64,
    se: u64,
    obs: u64,
) {
    connected_callback(
        || order.borrow_mut().push("super".to_string()),
        el,
        |name, handle| order.borrow_mut().push(format!("addW:{name}:{handle}")),
        dc,
        |observer, topic| order.borrow_mut().push(format!("obs:{observer}:{topic}")),
        obs,
        |element| order.borrow_mut().push(format!("resize:{element}")),
        de,
        |name, handle, capture| {
            order
                .borrow_mut()
                .push(format!("addS:{name}:{handle}:{capture}"))
        },
        sc,
        ce,
        se,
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
fn unit_order_full_reference() {
    // P1: the full 29-leg order — super FIRST, then the three
    // data-changed adds, the observer, the resize, «dragend»,
    // «scroll», the 8 contained, the 13 strip.
    let order = RefCell::new(Vec::new());
    run_connected(&order, 33, 11, 44, 55, 66, 77, 22);
    assert_eq!(*order.borrow(), ref_connected(11, 44, 55, 66, 77, 22, 33));
}

#[test]
fn unit_super_first_witness() {
    // P1: the super call is the FIRST leg (order witness); the
    // total leg count is 29.
    let order = RefCell::new(Vec::new());
    run_connected(&order, 33, 11, 44, 55, 66, 77, 22);
    let legs = order.borrow();
    assert_eq!(legs[0], "super");
    assert_eq!(legs.len(), 29);
}

#[test]
fn unit_three_data_events_same_handler() {
    // P1: the THREE data-changed names — ONE handler (the same
    // handle forwards three times); the names VERBATIM.
    let order = RefCell::new(Vec::new());
    run_connected(&order, 33, 11, 44, 55, 66, 77, 22);
    let legs = order.borrow();
    assert_eq!(legs[1], "addW:ZenWorkspaceDataChanged:11");
    assert_eq!(legs[2], "addW:ZenWorkspacesUIUpdate:11");
    assert_eq!(legs[3], "addW:ZenCompactMode:Toggled:11");
}

#[test]
fn unit_capture_true_on_self_legs_only() {
    // P1: the capture=true VERBATIM literal — the «scroll» + the
    // 8 contained (self seams) carry it; the 17 window legs carry
    // NO capture segment.
    let order = RefCell::new(Vec::new());
    run_connected(&order, 33, 11, 44, 55, 66, 77, 22);
    let legs = order.borrow();
    let self_legs: Vec<&String> = legs.iter().filter(|l| l.starts_with("addS:")).collect();
    assert_eq!(self_legs.len(), 9);
    assert!(self_legs.iter().all(|l| l.ends_with(":true")));
    let window_legs: Vec<&String> = legs.iter().filter(|l| l.starts_with("addW:")).collect();
    assert_eq!(window_legs.len(), 17);
    assert!(window_legs.iter().all(|l| !l.contains(":true")));
}

#[test]
fn unit_event_lists_verbatim_corners() {
    // P1: the list corners — «scroll» + the FIRST + the LAST of
    // each loop (the full lists pinned by the reference test).
    let order = RefCell::new(Vec::new());
    run_connected(&order, 33, 11, 44, 55, 66, 77, 22);
    let legs = order.borrow();
    assert_eq!(legs[7], "addS:scroll:55:true");
    assert_eq!(legs[8], "addS:TabGrouped:66:true");
    assert_eq!(legs[15], "addS:TabGroupExpand:66:true");
    assert_eq!(legs[16], "addW:TabOpen:77");
    assert_eq!(legs[28], "addW:TabGroupMoved:77");
}

#[test]
fn unit_topic_and_resize_verbatim() {
    // P1: the observer topic «zen-space-gradient-update» (:20) +
    // the resize observe + the «dragend» legs.
    let order = RefCell::new(Vec::new());
    run_connected(&order, 33, 11, 44, 55, 66, 77, 22);
    let legs = order.borrow();
    assert_eq!(legs[4], "obs:22:zen-space-gradient-update");
    assert_eq!(legs[5], "resize:33");
    assert_eq!(legs[6], "addW:dragend:44");
}

#[test]
fn purity_x1000() {
    // The registration is a pure leg sequence — 1000 runs with
    // drifting handles: the leg count + the kind counts stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_connected(&order, i + 6, i, i + 1, i + 2, i + 3, i + 4, i + 5);
        let legs = order.borrow();
        assert_eq!(legs.len(), 29, "case {i}");
        assert_eq!(legs[0], "super", "case {i}");
        assert_eq!(
            legs.iter().filter(|l| l.starts_with("addW:")).count(),
            17,
            "case {i}"
        );
        assert_eq!(
            legs.iter().filter(|l| l.starts_with("addS:")).count(),
            9,
            "case {i}"
        );
    }
}

#[test]
fn security_extreme_handles() {
    // u64::MAX / 0 handles pass through VERBATIM (the leg
    // interpolation is exact — no truncation, no wrap).
    let order = RefCell::new(Vec::new());
    run_connected(&order, u64::MAX, 0, u64::MAX, 0, u64::MAX, 0, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[1], "addW:ZenWorkspaceDataChanged:0");
    assert_eq!(
        legs[4],
        format!("obs:{}:zen-space-gradient-update", u64::MAX)
    );
    assert_eq!(legs[5], format!("resize:{}", u64::MAX));
    assert_eq!(legs[28], "addW:TabGroupMoved:0");
}

#[test]
fn family_mirror_disconnected() {
    // The disconnected port MUST remove exactly what the
    // connected port added: the window event names (+ handlers)
    // and the self event names (+ handlers + capture flags) —
    // the SEQUENCE equality per seam kind (the mirror pin).
    let add_order = RefCell::new(Vec::new());
    let rem_order = RefCell::new(Vec::new());
    run_connected(&add_order, 33, 11, 44, 55, 66, 77, 22);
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
