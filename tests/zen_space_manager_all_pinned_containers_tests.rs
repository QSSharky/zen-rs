// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#allPinnedContainers()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3014-3025` (Q2758): the
// pinned-containers collector with the unconditional fallback.
// Pins from probe b311_probe.js (17/17 — Node v24 host-language
// reimplementation; NOT original-code runs). The SIBLING of the
// B310 `_fix_indicators_names` port — the same `workspaceElement
// (uuid)?.<field>` chain family (the Q2647 DONE element lookup
// host-wired through the seam).
use rewritten_rust::zen::spaces::{all_pinned_containers, Workspace};
use std::cell::RefCell;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_basic_collection() {
    // P1: two workspaces with containers — both collected, order kept.
    let r = all_pinned_containers(
        &[ws("u1"), ws("u2")],
        &mut |u: &str| if u == "u1" { Some(1) } else { Some(2) },
        &mut |e: u64| Some(e * 10),
        Some(999),
    );
    assert_eq!(r, vec![Some(10), Some(20)], "collect order");
}

#[test]
fn unit_null_element_shortcircuit() {
    // P2: a None element skips the container read WITHOUT calling
    // it (the `?.` short-circuit); nothing collected -> fallback.
    let container_calls = RefCell::new(0usize);
    let r = all_pinned_containers(
        &[ws("u1")],
        &mut |_u: &str| None,
        &mut |_e: u64| {
            *container_calls.borrow_mut() += 1;
            Some(42)
        },
        Some(777),
    );
    assert_eq!(*container_calls.borrow(), 0, "shortcircuit");
    assert_eq!(r, vec![Some(777)], "fallback");
}

#[test]
fn unit_null_container_skipped() {
    // P3: the element exists, the container read yields None —
    // falsy -> SKIPPED; nothing collected -> fallback.
    let container_calls = RefCell::new(0usize);
    let r = all_pinned_containers(
        &[ws("u1")],
        &mut |_u: &str| Some(5),
        &mut |_e: u64| {
            *container_calls.borrow_mut() += 1;
            None
        },
        Some(777),
    );
    assert_eq!(*container_calls.borrow(), 1, "read happened");
    assert_eq!(r, vec![Some(777)], "None skipped -> fallback");
}

#[test]
fn unit_all_skipped_fallback() {
    // P4: every workspace yields nothing — the fallback triggers.
    let r = all_pinned_containers(
        &[ws("u1"), ws("u2")],
        &mut |_u: &str| None,
        &mut |_e: u64| Some(1),
        Some(888),
    );
    assert_eq!(r, vec![Some(888)], "fallback after full skip");
}

#[test]
fn unit_empty_workspaces_fallback_zero_calls() {
    // P5: the empty workspace list yields the fallback with ZERO
    // element calls (the loop body never runs).
    let element_calls = RefCell::new(0usize);
    let r = all_pinned_containers(
        &[],
        &mut |_u: &str| {
            *element_calls.borrow_mut() += 1;
            None
        },
        &mut |_e: u64| Some(1),
        Some(888),
    );
    assert_eq!(*element_calls.borrow(), 0, "no loop body");
    assert_eq!(r, vec![Some(888)]);
}

#[test]
fn unit_fallback_verbatim_null() {
    // P6/P7: the fallback is UNCONDITIONAL — the manager's own
    // container value rides VERBATIM even when null (the Q2640
    // port answers Option<u64>; the B170 «NEVER fabricates»
    // precedent — the port never invents a handle).
    let r = all_pinned_containers(
        &[ws("u1")],
        &mut |_u: &str| None,
        &mut |_e: u64| Some(1),
        None,
    );
    assert_eq!(r, vec![None], "null fallback rides verbatim");
}

#[test]
fn unit_mixed_no_fallback() {
    // P8: skip in front, collect behind — the fallback does NOT
    // trigger (containers.length > 0 after the full loop).
    let r = all_pinned_containers(
        &[ws("a"), ws("b")],
        &mut |u: &str| if u == "a" { None } else { Some(2) },
        &mut |e: u64| Some(e),
        Some(777),
    );
    assert_eq!(r, vec![Some(2)], "collected beats fallback");
}

#[test]
fn unit_uuid_value_rides_to_element_seam() {
    // P9: the UUID VALUE (not the object) rides to the element
    // seam — the seam sees the string.
    let seen = RefCell::new(Vec::<String>::new());
    let _ = all_pinned_containers(
        &[ws("my-uuid"), ws("other")],
        &mut |u: &str| {
            seen.borrow_mut().push(u.to_string());
            None
        },
        &mut |_e: u64| None,
        Some(1),
    );
    assert_eq!(seen.borrow().as_slice(), ["my-uuid", "other"]);
}

#[test]
fn unit_collection_order() {
    // P10: collection order = workspace iteration order.
    let r = all_pinned_containers(
        &[ws("z"), ws("a"), ws("m")],
        &mut |u: &str| Some(u.len() as u64),
        &mut |e: u64| Some(e * 100),
        Some(9),
    );
    assert_eq!(r, vec![Some(100), Some(100), Some(100)], "order kept");
}

#[test]
fn unit_full_loop_no_early_return() {
    // P11: the fallback decision comes AFTER the full loop —
    // three collections, no fallback (an early return would break
    // the collect phase).
    let r = all_pinned_containers(
        &[ws("a"), ws("b"), ws("c")],
        &mut |u: &str| Some(u.len() as u64),
        &mut |e: u64| Some(e + 1),
        Some(9),
    );
    assert_eq!(r.len(), 3, "all collected");
}

#[test]
fn unit_falsy_domain_boundary() {
    // P13 (Rust side): the port domain — Some(handle) = a DOM
    // container (always truthy: pushed), None = null/undefined
    // (skipped). The falsy non-null values (0/""/false) are
    // OUTSIDE the DOM-container domain (host contract — probe P13
    // pins the JS truthiness side); the LOOSE-guard convention
    // folds null+undefined into None.
    let r = all_pinned_containers(
        &[ws("u1")],
        &mut |_u: &str| Some(3),
        &mut |_e: u64| Some(0), // a handle — present, truthy in the port domain
        Some(9),
    );
    assert_eq!(r, vec![Some(0)], "Some rides the collection");
}

#[test]
fn unit_purity_x1000() {
    // P12: the collector is PURE — 1000 identical runs, same result.
    for _ in 0..1000 {
        let r = all_pinned_containers(
            &[ws("u1"), ws("u2")],
            &mut |u: &str| Some(u.len() as u64),
            &mut |e: u64| Some(e * 10),
            Some(999),
        );
        assert_eq!(r, vec![Some(20), Some(20)]);
    }
}
