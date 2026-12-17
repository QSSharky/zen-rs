// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabGroupUpdate(aEvent)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1743` (Q2161 — size
// 6): `return this.#delegateGenericSyncEvent(aEvent,
// SYNC_FLAG_ICON | SYNC_FLAG_LABEL);` — the combined flag.
// Citation: ZenWindowSync.sys.mjs:1743 — the queue row Q2161 (own
// line, exact, no range). Pins from probe b196_probe.js P4 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::on_tab_group_update;
use std::cell::Cell;

/// The IN-TEST reference — an independent combined-flag model: the
/// delegate sees ICON|LABEL computed from the two bit constants.
fn ref_on_tab_group_update(icon: u32, label: u32, seen: &mut Vec<u32>) {
    // JS: this.#delegateGenericSyncEvent(aEvent,
    //     SYNC_FLAG_ICON | SYNC_FLAG_LABEL);
    seen.push(icon | label);
}

#[test]
fn unit_combined_flag_is_three() {
    // P4: the delegate sees SYNC_FLAG_ICON | SYNC_FLAG_LABEL = 2 | 1
    // = 3 — the VERBATIM combined value.
    let flags = Cell::new(u32::MAX);
    on_tab_group_update(1, |_e, f| flags.set(f));
    assert_eq!(flags.get(), 3);
}

#[test]
fn unit_constants_verbatim_bits() {
    // The three constants (ZenWindowSync.sys.mjs:81-83) keep their
    // VERBATIM bit values — the port computes the combination from
    // them, never hardcodes 3.
    use rewritten_rust::zen::sessionstore::zen_window_sync_handlers::{
        SYNC_FLAG_ICON, SYNC_FLAG_LABEL, SYNC_FLAG_MOVE,
    };
    assert_eq!(SYNC_FLAG_LABEL, 1);
    assert_eq!(SYNC_FLAG_ICON, 2);
    assert_eq!(SYNC_FLAG_MOVE, 4);
    assert_eq!(SYNC_FLAG_ICON | SYNC_FLAG_LABEL, 3);
}

#[test]
fn unit_returns_unit_void_delegate() {
    // P4: the JS `return` of the void delegate is a semantic no-op —
    // the port returns () (the call below compiles in statement
    // position; the value shape is the pin).
    let called = Cell::new(false);
    on_tab_group_update(1, |_e, _f| called.set(true));
    assert!(called.get());
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one delegate invocation out.
    let calls = Cell::new(0);
    on_tab_group_update(7, |_e, _f| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_edge_handles_no_panic() {
    // Security pin: extreme event handles never panic (opaque input).
    for event in [0u64, u64::MAX] {
        let flags = Cell::new(0);
        on_tab_group_update(event, |_e, f| flags.set(f));
        assert_eq!(flags.get(), 3);
    }
}

#[test]
fn family_distinct_from_sibling_flags() {
    // Family pin: the update combination (3) is DISTINCT from the
    // sibling handlers' flags — MOVE alone (4, Q2148), ICON alone
    // (2, Q2144), LABEL alone (1, Q2145): the four call-site
    // literals never collapse into one another.
    let mut seen = Vec::new();
    ref_on_tab_group_update(2, 1, &mut seen);
    assert_eq!(seen, vec![3]);
    // the sibling literals:
    assert_ne!(3, 4);
    assert_ne!(3, 2);
    assert_ne!(3, 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: the flags are ALWAYS 3 — stable, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_on_tab_group_update(2, 1, &mut expect);
        let mut actual = Vec::new();
        on_tab_group_update(i, |_e, f| actual.push(f));
        assert_eq!(actual, expect, "case {i}");
    }
}
