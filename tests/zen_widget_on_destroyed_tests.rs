// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDestroyed(document)` —
// `src/zen/library/ZenLibraryWidget.sys.mjs:787` (Q1505 — size 4):
// `stacks.get(document)?.destroy(); stacks.delete(document);` —
// the OPTIONAL leg skips destroy; the delete leg runs
// UNCONDITIONALLY. Citation: ZenLibraryWidget.sys.mjs:787 — the
// queue row Q1505 (own line, exact, no range). Pins from probe
// b206_probe.js P6 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::on_destroyed;
use std::cell::Cell;

/// The IN-TEST reference — an independent optional-leg model.
fn ref_destroyed(
    present: Option<u64>,
    destroyed: &mut Cell<bool>,
    handle: &mut Cell<u64>,
    removed: &mut Cell<bool>,
) {
    // JS: stacks.get(document)?.destroy(); — skip when absent.
    if let Some(stack) = present {
        handle.set(stack);
        destroyed.set(true);
    }
    // JS: stacks.delete(document); — UNCONDITIONAL.
    removed.set(true);
}

#[test]
fn unit_present_stack_destroys_with_handle() {
    // P6: a present stack — the destroy leg runs and receives the
    // stack handle.
    let handle = Cell::new(0);
    on_destroyed(7, |_| Some(42), |s| handle.set(s), |_| ());
    assert_eq!(handle.get(), 42);
}

#[test]
fn unit_absent_stack_skips_destroy() {
    // P6 witness: an ABSENT stack (the ?. leg) SKIPS the destroy
    // seam entirely.
    let calls = Cell::new(0);
    on_destroyed(7, |_| None, |_| calls.set(calls.get() + 1), |_| ());
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_delete_unconditional_even_when_absent() {
    // P6 witness: the delete leg runs WHETHER OR NOT a stack
    // existed (the map entry goes away either way).
    let removed = Cell::new(0);
    on_destroyed(7, |_| None, |_| (), |_| removed.set(removed.get() + 1));
    assert_eq!(removed.get(), 1);
}

#[test]
fn unit_document_passthrough_both_legs() {
    // The document handle reaches BOTH seams verbatim (the port
    // performs no rewriting).
    let get_arg = Cell::new(0);
    let del_arg = Cell::new(0);
    on_destroyed(
        123,
        |d| {
            get_arg.set(d);
            None
        },
        |_| (),
        |d| del_arg.set(d),
    );
    assert_eq!(get_arg.get(), 123);
    assert_eq!(del_arg.get(), 123);
}

#[test]
fn unit_order_get_then_destroy_then_delete() {
    // The order witness: get FIRST; destroy in the middle (when
    // present); delete LAST.
    let seen = std::cell::RefCell::new(Vec::new());
    on_destroyed(
        1,
        |_| {
            seen.borrow_mut().push("get");
            Some(1)
        },
        |_| seen.borrow_mut().push("destroy"),
        |_| seen.borrow_mut().push("delete"),
    );
    assert_eq!(*seen.borrow(), vec!["get", "destroy", "delete"]);
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one get + one destroy + one delete (no
    // duplication, no retry).
    let calls = Cell::new(0);
    on_destroyed(
        1,
        |_| {
            calls.set(calls.get() + 1);
            Some(1)
        },
        |_| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_max_handle_no_panic() {
    // Security pin: the extreme document handle (u64::MAX) and
    // stack handle pass through cleanly.
    let handle = Cell::new(0);
    on_destroyed(u64::MAX, |_| Some(u64::MAX), |s| handle.set(s), |_| ());
    assert_eq!(handle.get(), u64::MAX);
}

#[test]
fn family_pair_optional_chain_differs_from_b205_command() {
    // Family pin: the optional-chain family — the B205 `command`
    // port skips the SECOND leg entirely on an absent element;
    // THIS port skips destroy BUT the delete leg still runs
    // (witness: command on None fires zero legs; on_destroyed on
    // None fires exactly one — the unconditional delete).
    let cmd_calls = Cell::new(0);
    rewritten_rust::zen::common::command(
        "id",
        |_| None,
        |_| {
            cmd_calls.set(cmd_calls.get() + 1);
        },
    );
    assert_eq!(cmd_calls.get(), 0);
    let removed = Cell::new(0);
    on_destroyed(1, |_| None, |_| (), |_| removed.set(removed.get() + 1));
    assert_eq!(removed.get(), 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every presence shape matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let present = if i % 2 == 0 { Some(i as u64) } else { None };
        let mut expect_destroyed = Cell::new(false);
        let mut expect_handle = Cell::new(0);
        let mut expect_removed = Cell::new(false);
        ref_destroyed(
            present,
            &mut expect_destroyed,
            &mut expect_handle,
            &mut expect_removed,
        );
        let actual_destroyed = Cell::new(false);
        let actual_handle = Cell::new(0);
        let actual_removed = Cell::new(false);
        on_destroyed(
            i as u64,
            move |_| present,
            |s| {
                actual_handle.set(s);
                actual_destroyed.set(true);
            },
            |_| actual_removed.set(true),
        );
        assert_eq!(actual_destroyed.get(), expect_destroyed.get(), "case {i}");
        assert_eq!(actual_handle.get(), expect_handle.get(), "case {i}");
        assert_eq!(actual_removed.get(), expect_removed.get(), "case {i}");
    }
}
