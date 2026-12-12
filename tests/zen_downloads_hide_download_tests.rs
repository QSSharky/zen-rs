// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{hide_download, DownloadRow};

#[test]
fn unit_ok_dependency_invoked_once_with_carrier() {
    // Independent reference model: the dependency contract as an explicit
    // recording closure — a distinct code path from the unit's single
    // call. The closure is constructed at the call site (a concrete
    // closure type satisfies the `impl FnOnce` parameter; an RPIT helper
    // returning it would trip E0700 lifetime capture).
    let row = DownloadRow;
    let mut calls: Vec<DownloadRow> = Vec::new();
    hide_download(&row, |r: &DownloadRow| -> Result<(), &'static str> {
        calls.push(*r);
        Ok(())
    });
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0], row);
}

#[test]
fn unit_err_is_consumed_not_propagated() {
    // Models `.catch(console.error)`: the rejection value is consumed and
    // the unit returns `undefined` of its own — no panic, no propagation.
    // Reaching the end of the test without a panic IS the assertion.
    let row = DownloadRow;
    hide_download(&row, |_| Err("download rejected"));
}

#[test]
fn behavioral_dependency_invoked_exactly_once_per_unit_call() {
    // The original body is a single expression — one dependency call per
    // invocation; no loop, no retry, no second call anywhere in the unit.
    let row = DownloadRow;
    let mut count = 0usize;
    hide_download(&row, |_| -> Result<(), &'static str> {
        count += 1;
        Ok(())
    });
    assert_eq!(count, 1);
    hide_download(&row, |_| -> Result<(), &'static str> {
        count += 1;
        Ok(())
    });
    assert_eq!(count, 2);
}

#[test]
fn edge_error_type_is_unconstrained() {
    // The rejection value's type is not constrained at the original
    // position (`.catch(console.error)` receives whatever rejects) — the
    // projection keeps `E` free: different `E` types all compile and are
    // consumed identically.
    let row = DownloadRow;
    hide_download(&row, |_| Err("a string rejection"));
    hide_download(&row, |_| Err(String::from("an owned rejection")));
    hide_download::<()>(&row, |_| Ok(()));
}

#[test]
#[should_panic(expected = "synchronous throw")]
fn edge_synchronous_throw_propagates_not_caught() {
    // `.catch` intercepts Promise rejections only; a synchronous throw
    // inside the dependency propagates past it (recorded mapping: a panic
    // propagates through the handle — the unit does not swallow it).
    let row = DownloadRow;
    hide_download(&row, |_| -> Result<(), &'static str> {
        panic!("synchronous throw inside the dependency");
    });
}

#[test]
fn family_carrier_is_opaque_zst_no_member_surface() {
    // The observed member set at this position is empty (the row is
    // forwarded unchanged): the B037 `DownloadRow` opaque handle is a
    // zero-field unit struct — pin that no member surface is demanded or
    // fabricated here (Q1487 carrier reuse, recorded convention).
    assert_eq!(std::mem::size_of::<DownloadRow>(), 0);
    let row = DownloadRow;
    hide_download::<()>(&row, |_| Ok(()));
}

#[test]
fn security_output_surface_is_unit_no_data_escapes() {
    // The unit returns `()` — the dependency's Ok payload and the
    // rejection value (carrying a unique marker) cannot escape into any
    // observable output; only the dependency's own invocation is
    // observable, exactly as in the original fire-and-forget contract.
    let row = DownloadRow;
    let mut seen_marker = false;
    let result = hide_download(&row, |_| {
        seen_marker = true;
        Err(String::from("marker-never-escapes"))
    });
    assert!(seen_marker);
    let (): () = result;
}
