// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `updatePinnedHeight()` —
// `src/zen/tabs/ZenEssentialsPromo.mjs:9` (Q2982 — size 9): the
// zero-arg pure delegation to `gZenWorkspaces.updateTabsContainers()`.
// Citation: ZenEssentialsPromo.mjs:9 — the queue row Q2982 (exact
// line, no range). Pins from probe b166_probe.js U1–U3, P-U (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::search::when_filter_group;
use rewritten_rust::zen::library::target_for_drop::target_for_drop;
use rewritten_rust::zen::tabs::update_pinned_height;

/// The call counter — the seam's ONLY observable effect.
fn counter() -> Rc<RefCell<usize>> {
    Rc::new(RefCell::new(0))
}

/// The IN-TEST reference — the delegation as an explicit one-statement
/// encoding over a borrowed handle; distinct code path from the unit
/// (the `is_moving_tab` test template precedent).
fn reference_update(f: &dyn Fn()) {
    f();
}

#[test]
fn unit_seam_called_exactly_once() {
    // U1: ONE call to the port → EXACTLY ONE seam invocation (no
    // retry, no caching, no double hop).
    let c = counter();
    let c2 = c.clone();
    update_pinned_height(move || {
        *c2.borrow_mut() += 1;
    });
    assert_eq!(*c.borrow(), 1);
}

#[test]
fn unit_sequential_calls_match_call_count() {
    // U3: N sequential calls → N seam invocations — the port holds
    // no state and deduplicates nothing.
    let c = counter();
    let c2 = c.clone();
    let seam = move || {
        *c2.borrow_mut() += 1;
    };
    for _ in 0..5 {
        update_pinned_height(&seam);
    }
    assert_eq!(*c.borrow(), 5);
}

#[test]
fn unit_purity_x1000() {
    // P-U: 1000 calls — the counter increments EXACTLY once per
    // call, never zero, never twice (the port is stateless).
    let c = counter();
    let c2 = c.clone();
    let seam = move || {
        *c2.borrow_mut() += 1;
    };
    for i in 0..1000 {
        update_pinned_height(&seam);
        assert_eq!(*c.borrow(), i + 1);
    }
}

#[test]
fn unit_identity_across_seam_kinds() {
    // The seam travels as ANY FnOnce handle — a plain capturing
    // closure and an owned move closure both invoke exactly once
    // (the `is_moving_tab` carrier-kind precedent).
    let c1 = counter();
    let c1b = c1.clone();
    update_pinned_height(move || {
        *c1b.borrow_mut() += 1;
    });
    assert_eq!(*c1.borrow(), 1);

    let c2 = counter();
    let c2b = c2.clone();
    let owned = move || {
        *c2b.borrow_mut() += 1;
    };
    update_pinned_height(owned);
    assert_eq!(*c2.borrow(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's invocation pattern equals the reference encoding:
    // one seam call per port call, both over the same counter.
    let c_port = counter();
    let c_port2 = c_port.clone();
    update_pinned_height(move || {
        *c_port2.borrow_mut() += 1;
    });
    let c_ref = counter();
    let c_ref2 = c_ref.clone();
    reference_update(&move || {
        *c_ref2.borrow_mut() += 1;
    });
    assert_eq!(*c_port.borrow(), *c_ref.borrow());
    assert_eq!(*c_port.borrow(), 1);
}

#[test]
fn unit_security_no_surface() {
    // The port has NO data surface at all: the seam receives
    // NOTHING (the zero-arg JS call — probe U2); the only observable
    // is the invocation itself. Inert payloads are INCONCEIVABLE as
    // inputs here — the pin: the seam's world is the empty tuple.
    let c = counter();
    let c2 = c.clone();
    update_pinned_height(move || {
        *c2.borrow_mut() += 1;
    });
    // (the seam logged the invocation and NOTHING else — no
    // payload, no handle, no string ever reaches the seam side.)
    assert_eq!(*c.borrow(), 1);
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The trio siblings `target_for_drop`
    // (`ZenLibraryDragAndDrop.mjs:19` — imported BY NAME ONLY; the
    // queue row Q1394 citation lives in its own test binary) and
    // `when_filter_group` (`ZenLibrarySearchSection.mjs:19` — Q1655
    // in its own binary): the three units share NO state — an
    // adversarial interleaving never cross-wires (probe P-T2).
    let c = counter();
    let c2 = c.clone();
    let seq: Vec<u64> = (0..10)
        .map(|i| {
            let c3 = c2.clone();
            update_pinned_height(move || {
                *c3.borrow_mut() += 1;
            });
            target_for_drop(i, |_| Some(i + 100))
        })
        .collect();
    let g = when_filter_group("t");
    assert_eq!(*c.borrow(), 10);
    assert_eq!(seq, (0..10).map(|i| i + 100).collect::<Vec<u64>>());
    assert_eq!(g.id, "when");
}
