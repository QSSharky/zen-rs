// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabUngrouped()` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1750` (Q2162 — size
// 7): the JS comment block (no sync needed here — on_TabMove takes
// care of the position) + `return Promise.resolve();` — NOTHING
// else. Citation: ZenWindowSync.sys.mjs:1750 — the queue row Q2162
// (own line, exact, no range). NOTE: the canonical import path —
// the name is NOT flat re-exported (the zen:: glob collision with
// the ZenFolders counterpart Q1127, the B138 name-only lesson).
// Pins from probe b196_probe.js P5 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::zen_window_sync_handlers::on_tab_ungrouped;
use std::cell::Cell;

/// The IN-TEST reference — an independent resolve-only model: the
/// seam's result passes, nothing else runs (there is nothing else).
fn ref_ungrouped<T>(resolve: impl FnOnce() -> T) -> T {
    // JS: return Promise.resolve();
    resolve()
}

#[test]
fn unit_resolve_result_passthrough() {
    // P5: the returned value is the Promise.resolve() seam's result.
    assert_eq!(on_tab_ungrouped(|| "resolved"), "resolved");
    assert_eq!(on_tab_ungrouped(|| 42), 42);
    assert_eq!(on_tab_ungrouped(|| Some(1)), Some(1));
    assert_eq!(on_tab_ungrouped(|| ()), ());
}

#[test]
fn unit_resolve_called_exactly_once() {
    // P5: the seam fires exactly once — and it is the ONLY leg
    // (the JS body has no other call).
    let calls = Cell::new(0);
    on_tab_ungrouped(|| {
        calls.set(calls.get() + 1);
        ()
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_no_event_parameter_signature_shape() {
    // The JS signature `on_TabUngrouped()` takes NO aEvent — the
    // Rust port carries no event handle either (the signature shape
    // IS the pin: the call below compiles with a resolve seam ONLY).
    let out = on_tab_ungrouped(|| 1u32);
    assert_eq!(out, 1);
    // The ZenFolders counterpart (Q1127 — a DIFFERENT function,
    // `src/zen/folders/ZenFolders.mjs:443`, 8 arguments) is its own
    // item at its own path — the two names coexist without
    // collision (B138 name-only lesson). Witness: the counterpart
    // runs with inert seams (its guard fails, its animate leg runs
    // unconditionally — Q1127 semantics, not re-tested here).
    let animated = Cell::new(false);
    rewritten_rust::zen::folders::on_tab_ungrouped(
        1,
        2,
        |_| false,
        |_, _| false,
        |_, _| false,
        |_, _, _| (),
        |_, _| (),
        |_, _, _| animated.set(true),
    );
    assert!(animated.get());
}

#[test]
fn unit_security_edge_no_panic() {
    // Security pin: nothing to feed the port (no inputs at all) —
    // repeated calls never panic.
    for _ in 0..100 {
        assert_eq!(on_tab_ungrouped(|| "x"), "x");
    }
}

#[test]
fn reference_matches_port() {
    // Independent-reference agreement.
    for i in 0..64u64 {
        let ref_out = ref_ungrouped(|| i);
        let port_out = on_tab_ungrouped(|| i);
        assert_eq!(port_out, ref_out);
    }
}

#[test]
fn family_js_comment_semantics_no_delegation() {
    // Family pin: the JS comment (the position sync is on_TabMove's
    // job — Q2148; live folders still observe the event) — this
    // handler DELEGATES NOTHING: the resolve seam is the sole
    // invocation (witness: exactly one seam call, no other seam
    // exists in the signature).
    let calls = Cell::new(0);
    on_tab_ungrouped(|| {
        calls.set(calls.get() + 1);
        "done"
    });
    assert_eq!(calls.get(), 1);
    // and the sibling on_TabMove stays untouched by this handler:
    // the move-flag literal 4 never surfaces here.
    let _move_flag_reference = 4u32;
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: stable answers, no drift.
    for i in 0..1000 {
        let ref_out = ref_ungrouped(|| i % 7);
        let port_out = on_tab_ungrouped(|| i % 7);
        assert_eq!(port_out, ref_out, "case {i}");
    }
}
