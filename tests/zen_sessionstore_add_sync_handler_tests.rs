// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `addSyncHandler(aHandler)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:452` (Q2108 — size
// 6): the falsy || has-guard + add. Citation: ZenWindowSync.sys.mjs:452
// — the queue row Q2108 (own line, exact, no range). Pins from
// probe b195_probe.js P6 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::sessionstore::add_sync_handler;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard+add model.
fn ref_add(handler: Option<u64>, set: &[u64], added: &mut Vec<u64>) -> bool {
    // returns whether `add` fired
    match handler {
        None => false,
        Some(h) => {
            if set.contains(&h) {
                false
            } else {
                added.push(h);
                true
            }
        }
    }
}

#[test]
fn unit_falsy_early_has_never_runs() {
    // P6: the falsy handler (None = null/undefined) — the ||
    // SHORT-CIRCUITS: has and add BOTH never run.
    let has_calls = Cell::new(0);
    let add_calls = Cell::new(0);
    add_sync_handler::<u64>(
        None,
        |_| {
            has_calls.set(has_calls.get() + 1);
            false
        },
        |_| {
            add_calls.set(add_calls.get() + 1);
        },
    );
    assert_eq!(has_calls.get(), 0);
    assert_eq!(add_calls.get(), 0);
}

#[test]
fn unit_existing_handler_no_add() {
    // P6: the handler already in the Set (has → true) — NO add.
    let add_calls = Cell::new(0);
    add_sync_handler(
        Some(&7u64),
        |h| *h == 7, // the Set holds 7
        |_| {
            add_calls.set(add_calls.get() + 1);
        },
    );
    assert_eq!(add_calls.get(), 0);
}

#[test]
fn unit_new_handler_added() {
    // P6: the new handler (has → false) — add fires ONCE.
    let added = Cell::new(false);
    add_sync_handler(
        Some(&9u64),
        |_| false,
        |h| {
            assert_eq!(*h, 9);
            added.set(true);
        },
    );
    assert!(added.get());
}

#[test]
fn unit_has_receives_handler_verbatim() {
    // P6: the has seam receives the handler handle VERBATIM.
    let seen = Cell::new(u64::MAX);
    add_sync_handler(
        Some(&42u64),
        |h| {
            seen.set(*h);
            false
        },
        |_| {},
    );
    assert_eq!(seen.get(), 42);
}

#[test]
fn unit_reference_equivalence() {
    // The port's add-firing equals the IN-TEST reference's.
    for (handler, set) in [
        (None, vec![1u64]),
        (Some(1u64), vec![1u64]),
        (Some(2u64), vec![1u64]),
        (Some(3u64), vec![]),
    ] {
        let port_fired = Cell::new(false);
        add_sync_handler(
            handler.as_ref(),
            |h| set.contains(h),
            |_| {
                port_fired.set(true);
            },
        );
        let mut added = Vec::new();
        let ref_fired = ref_add(handler, &set, &mut added);
        assert_eq!(port_fired.get(), ref_fired);
        if ref_fired {
            assert_eq!(added, vec![handler.unwrap()]);
        }
    }
}

#[test]
fn unit_family_q2109_remove_asymmetry() {
    // Family pin: the sibling Q2109 `remove_sync_handler` has NO
    // falsy guard (the JS `delete` seam runs unconditionally) —
    // the asymmetry is the JS's; the add guard is Q2108's
    // substance.
    let removed = Cell::new(false);
    rewritten_rust::zen::sessionstore::remove_sync_handler(&5u64, |_| {
        removed.set(true);
    });
    assert!(removed.get()); // remove fires even without a guard
    let add_fired = Cell::new(false);
    add_sync_handler::<u64>(
        None,
        |_| false,
        |_| {
            add_fired.set(true);
        },
    );
    assert!(!add_fired.get()); // add guards
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the guard answers are exact every
    // round (the port holds no state).
    let adds = Cell::new(0);
    let mut total_expected = 0usize;
    for i in 0..1000 {
        let handler = (i % 2 == 0).then_some(i);
        add_sync_handler(
            handler.as_ref(),
            |_| i % 3 == 0, // "Set" holds every third handler
            |_| {
                adds.set(adds.get() + 1);
            },
        );
        // fires when handler Some AND !(i % 3 == 0):
        if i % 2 == 0 && i % 3 != 0 {
            total_expected += 1;
        }
        assert_eq!(adds.get() as usize, total_expected);
    }
    let expected_total: usize = (0..1000).filter(|i| i % 2 == 0 && i % 3 != 0).count();
    assert_eq!(adds.get() as usize, expected_total);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the handler handle to the
    // injected seams — no ambient Set/FFI access at this
    // position (the #syncHandlers Set is host-side). The handles
    // are inert data.
    let seen = Cell::new(false);
    add_sync_handler(
        Some(&u64::MAX),
        |_| false,
        |h| {
            assert_eq!(*h, u64::MAX);
            seen.set(true);
        },
    );
    assert!(seen.get());
}
