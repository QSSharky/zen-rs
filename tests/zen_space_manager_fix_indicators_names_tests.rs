// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `_fixIndicatorsNames()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2336-2343` (Q2740): the
// workspace-indicator refresh loop. Pins from probe b310_probe.js
// (21/21 — Node v24 host-language reimplementation; NOT
// original-code runs). The `workspaceElement` call is the Q2647
// DONE port host-wired through the seam; the
// `updateWorkspaceIndicator` seam is the OPEN §9 entry (closed by
// the future Q2739 port).
use rewritten_rust::zen::spaces::{_fix_indicators_names, Workspace};
use std::cell::RefCell;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

/// Event log for the per-workspace sequence pins.
type Events = RefCell<Vec<String>>;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_basic_cycle() {
    // P1: two workspaces, both with an element and an indicator —
    // the update runs for each with the right pair.
    let seen = RefCell::new(Vec::<(String, Option<u64>)>::new());
    let els = [("u1", 101u64), ("u2", 202u64)];
    _fix_indicators_names(
        &[ws("u1"), ws("u2")],
        &mut |u: &str| els.iter().find(|(id, _)| *id == u).map(|(_, e)| *e),
        &mut |e: u64| Some(e + 1),
        &mut |w: &Workspace, ind: Option<u64>| {
            seen.borrow_mut().push((w.uuid.clone(), ind));
        },
    );
    assert_eq!(
        seen.borrow().as_slice(),
        [("u1".to_string(), Some(102)), ("u2".to_string(), Some(203))]
    );
}

#[test]
fn unit_null_element_shortcircuit() {
    // P2/P3: a None element yields None WITHOUT calling the
    // indicator read (the `?.` short-circuit — the `and_then`
    // mirror); the update still runs with None.
    let indicator_calls = RefCell::new(0usize);
    let seen = RefCell::new(Vec::<Option<u64>>::new());
    _fix_indicators_names(
        &[ws("u1")],
        &mut |_u: &str| None,
        &mut |_e: u64| {
            *indicator_calls.borrow_mut() += 1;
            Some(999)
        },
        &mut |_w: &Workspace, ind: Option<u64>| {
            seen.borrow_mut().push(ind);
        },
    );
    assert_eq!(*indicator_calls.borrow(), 0);
    assert_eq!(seen.borrow().as_slice(), [None]);
}

#[test]
fn unit_indicator_none_passes() {
    // P4/P5 (Rust side): the element exists, the indicator read
    // yields None — the update receives None (the JS null and
    // undefined fold into None — the LOOSE-guard convention; the
    // Q2739 consumer treats both as falsy).
    let seen = RefCell::new(Vec::<Option<u64>>::new());
    _fix_indicators_names(
        &[ws("u1")],
        &mut |_u: &str| Some(42),
        &mut |_e: u64| None,
        &mut |_w: &Workspace, ind: Option<u64>| {
            seen.borrow_mut().push(ind);
        },
    );
    assert_eq!(seen.borrow().as_slice(), [None]);
}

#[test]
fn unit_uuid_value_rides_to_element_seam() {
    // P6: the UUID VALUE (not the object) rides to the element
    // seam — the seam sees the string.
    let seen = RefCell::new(Vec::<String>::new());
    _fix_indicators_names(
        &[ws("my-uuid"), ws("other")],
        &mut |u: &str| {
            seen.borrow_mut().push(u.to_string());
            None
        },
        &mut |_e: u64| None,
        &mut |_w: &Workspace, _ind: Option<u64>| {},
    );
    assert_eq!(seen.borrow().as_slice(), ["my-uuid", "other"]);
}

#[test]
fn unit_workspace_contents_ride_to_update() {
    // P7: the workspace (contents) rides to the update seam —
    // identity of the carrier value preserved.
    let seen = RefCell::new(Vec::<Workspace>::new());
    let a = ws("u1");
    _fix_indicators_names(
        &[a.clone()],
        &mut |_u: &str| None,
        &mut |_e: u64| None,
        &mut |w: &Workspace, _ind: Option<u64>| {
            seen.borrow_mut().push(w.clone());
        },
    );
    assert_eq!(seen.borrow().as_slice(), [a]);
}

#[test]
fn unit_empty_list_zero_calls() {
    // P8: the empty list yields zero calls everywhere.
    let calls = RefCell::new(0usize);
    _fix_indicators_names(
        &[],
        &mut |_u: &str| {
            *calls.borrow_mut() += 1;
            None
        },
        &mut |_e: u64| {
            *calls.borrow_mut() += 1;
            None
        },
        &mut |_w: &Workspace, _ind: Option<u64>| {
            *calls.borrow_mut() += 1;
        },
    );
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_event_order_per_workspace() {
    // P9: per workspace the order is element -> indicator ->
    // update (the event log mirrors the JS expression order).
    let events: Events = RefCell::new(Vec::new());
    _fix_indicators_names(
        &[ws("u1")],
        &mut |u: &str| {
            events.borrow_mut().push(format!("el:{}", u));
            Some(7)
        },
        &mut |e: u64| {
            events.borrow_mut().push("ind".to_string());
            Some(e)
        },
        &mut |w: &Workspace, ind: Option<u64>| {
            events.borrow_mut().push(format!(
                "up:{}:{}",
                w.uuid,
                ind.map_or("None".to_string(), |v| v.to_string())
            ));
        },
    );
    assert_eq!(events.borrow().join("|"), "el:u1|ind|up:u1:7");
}

#[test]
fn unit_multiple_workspaces_order() {
    // P10: three workspaces — order preserved, each with its own
    // indicator.
    let events = RefCell::new(Vec::<String>::new());
    _fix_indicators_names(
        &[ws("a"), ws("b"), ws("c")],
        &mut |u: &str| Some(u.len() as u64),
        &mut |e: u64| Some(e * 10),
        &mut |w: &Workspace, ind: Option<u64>| {
            events.borrow_mut().push(format!(
                "{}:{}",
                w.uuid,
                ind.map_or("-".to_string(), |v| v.to_string())
            ));
        },
    );
    assert_eq!(events.borrow().join("|"), "a:10|b:10|c:10");
}

#[test]
fn unit_falsy_uuid_no_guard() {
    // P11: the empty uuid rides WITHOUT any guard (the body has
    // no uuid validation).
    let seen = RefCell::new(Vec::<String>::new());
    _fix_indicators_names(
        &[ws("")],
        &mut |u: &str| {
            seen.borrow_mut().push(u.to_string());
            None
        },
        &mut |_e: u64| None,
        &mut |_w: &Workspace, _ind: Option<u64>| {},
    );
    assert_eq!(seen.borrow().as_slice(), [""]);
}

#[test]
fn unit_update_unconditional_mixed() {
    // P13/P15: the update runs for EVERY workspace — a None
    // element in front, a resolved indicator behind; both updates
    // fire (no skip branch).
    let events = RefCell::new(Vec::<String>::new());
    _fix_indicators_names(
        &[ws("a"), ws("b")],
        &mut |u: &str| if u == "a" { None } else { Some(5) },
        &mut |e: u64| Some(e),
        &mut |w: &Workspace, ind: Option<u64>| {
            events.borrow_mut().push(format!(
                "{}:{}",
                w.uuid,
                ind.map_or("undefined".to_string(), |v| v.to_string())
            ));
        },
    );
    assert_eq!(events.borrow().join("|"), "a:undefined|b:5");
}

#[test]
fn unit_indicator_receives_element_handle() {
    // P6/P9 blend: the indicator seam receives the EXACT element
    // handle the element seam produced (the chain wiring).
    let seen = RefCell::new(Vec::<u64>::new());
    _fix_indicators_names(
        &[ws("u1")],
        &mut |_u: &str| Some(777),
        &mut |e: u64| {
            seen.borrow_mut().push(e);
            None
        },
        &mut |_w: &Workspace, _ind: Option<u64>| {},
    );
    assert_eq!(seen.borrow().as_slice(), [777]);
}

#[test]
fn unit_purity_x1000() {
    // P14: the loop is PURE — 1000 identical runs, same event.
    for _ in 0..1000 {
        let events = RefCell::new(Vec::<String>::new());
        _fix_indicators_names(
            &[ws("u1")],
            &mut |_u: &str| Some(3),
            &mut |e: u64| Some(e + 1),
            &mut |w: &Workspace, ind: Option<u64>| {
                events.borrow_mut().push(format!("{}:{:?}", w.uuid, ind));
            },
        );
        assert_eq!(events.borrow().join("|"), "u1:Some(4)");
    }
}
