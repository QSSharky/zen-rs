// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#delegateGenericSyncEvent(aEvent,
// flags = 0)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs:1256`
// (Q2133 — size 7): the target extraction + the
// gSyncOnlyPinnedTabs && !pinned guard + the
// #syncItemForAllWindows delegation. Citation: ZenWindowSync.sys.mjs:1256
// — the queue row Q2133 (own line, exact, no range). Pins from
// probe b196_probe.js P1 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::sessionstore::delegate_generic_sync_event;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard+delegate model.
/// Returns the flags the sync leg saw (None = the guard skipped).
/// The `&&` short-circuit is modelled: the pinned read happens ONLY
/// when the ambient flag is true.
fn ref_delegate(
    g_sync: bool,
    pinned_val: bool,
    flags: u32,
    pinned_reads: &Cell<usize>,
) -> Option<u32> {
    // JS: if (lazy.gSyncOnlyPinnedTabs && !item.pinned) { return; }
    if g_sync {
        pinned_reads.set(pinned_reads.get() + 1);
        if !pinned_val {
            return None;
        }
    }
    // JS: this.#syncItemForAllWindows(item, flags);
    Some(flags)
}

/// Runs the port with witness counters; returns the sync-leg flags
/// (None = skipped) and the pinned-read count.
fn port_run(g_sync: bool, pinned_val: bool, flags: u32) -> (Option<u32>, usize) {
    let pinned_reads = Cell::new(0);
    let synced = Cell::new(None::<u32>);
    delegate_generic_sync_event(
        7,
        g_sync,
        flags,
        |_| {
            pinned_reads.set(pinned_reads.get() + 1);
            pinned_val
        },
        |_target, f| synced.set(Some(f)),
    );
    (synced.into_inner(), pinned_reads.get())
}

#[test]
fn unit_guard_skips_sync_when_flag_true_and_not_pinned() {
    // P1: (g=true, pinned=false) — the guard fires: the sync leg
    // NEVER runs, the pinned read DOES (it is what decided).
    let (synced, reads) = port_run(true, false, 3);
    assert_eq!(synced, None);
    assert_eq!(reads, 1);
}

#[test]
fn unit_pinned_syncs_flags_verbatim() {
    // P1: (g=true, pinned=true) — the guard passes: the sync leg
    // sees the flags UNCHANGED across edge values.
    for flags in [0u32, 1, 2, 3, 4, 7, u32::MAX] {
        let (synced, reads) = port_run(true, true, flags);
        assert_eq!(synced, Some(flags));
        assert_eq!(reads, 1);
    }
}

#[test]
fn unit_short_circuit_flag_false_never_reads_pinned() {
    // P1 witness: (g=false, *) — the && SHORT-CIRCUITS: the pinned
    // read NEVER happens (the reads-counter stays 0) and the sync
    // leg runs with the flags.
    let (synced, reads) = port_run(false, false, 4);
    assert_eq!(reads, 0);
    assert_eq!(synced, Some(4));
    // and with pinned=true the same — the second leg is unreachable.
    let (synced2, reads2) = port_run(false, true, 1);
    assert_eq!(reads2, 0);
    assert_eq!(synced2, Some(1));
}

#[test]
fn unit_order_guard_before_sync() {
    // P1 order witness: the pinned read happens BEFORE the sync leg.
    let order = std::cell::RefCell::new(Vec::new());
    delegate_generic_sync_event(
        7,
        true,
        2,
        |_| {
            order.borrow_mut().push("pinned");
            true
        },
        |_t, _f| order.borrow_mut().push("sync"),
    );
    assert_eq!(*order.borrow(), vec!["pinned", "sync"]);
}

#[test]
fn unit_family_flag_literals_pass_through_unchanged() {
    // Family pin: the four call-site flag literals of the handler
    // family (LABEL=1 Q2145, ICON=2 Q2144, MOVE=4 Q2148,
    // ICON|LABEL=3 Q2161 — ZenWindowSync.sys.mjs:81-83) reach the
    // sync leg unchanged when the guard passes.
    for flags in [1u32, 2, 3, 4] {
        let (synced, _) = port_run(false, false, flags);
        assert_eq!(synced, Some(flags));
    }
    // and the constants themselves:
    assert_eq!(
        rewritten_rust::zen::sessionstore::zen_window_sync_handlers::SYNC_FLAG_LABEL,
        1
    );
    assert_eq!(
        rewritten_rust::zen::sessionstore::zen_window_sync_handlers::SYNC_FLAG_ICON,
        2
    );
    assert_eq!(
        rewritten_rust::zen::sessionstore::zen_window_sync_handlers::SYNC_FLAG_MOVE,
        4
    );
}

#[test]
fn unit_security_edge_handles_no_panic() {
    // Security pin: extreme handle values never panic (the handle is
    // opaque — the port only forwards it).
    for target in [0u64, u64::MAX] {
        let synced = Cell::new(None::<u32>);
        delegate_generic_sync_event(
            target,
            false,
            0,
            |_| true,
            |t, f| {
                assert_eq!(t, target);
                synced.set(Some(f));
            },
        );
        assert_eq!(synced.into_inner(), Some(0));
    }
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (g, pinned, flags) combination matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let g = i % 2 == 0;
        let pinned = i % 3 == 0;
        let flags = (i % 8) as u32;
        let reads = Cell::new(0);
        let expect = ref_delegate(g, pinned, flags, &reads);
        let (synced, actual_reads) = port_run(g, pinned, flags);
        assert_eq!(synced, expect, "case {i}");
        assert_eq!(actual_reads, reads.get(), "case {i} reads");
    }
}
