// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabGroupMoved(aEvent)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1739` (Q2160 — size
// 3): `return this.on_TabMove(aEvent);` — the pure pass-through.
// Citation: ZenWindowSync.sys.mjs:1739 — the queue row Q2160 (own
// line, exact, no range). Pins from probe b196_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::on_tab_group_moved;
use std::cell::Cell;

/// The IN-TEST reference — an independent pass-through model: the
/// event is forwarded once, the seam's result flows back unchanged.
fn ref_pass_through<T>(event: u64, seam: impl FnOnce(u64) -> T) -> (u64, T) {
    (event, seam(event))
}

#[test]
fn unit_seam_receives_event_handle_verbatim() {
    // P3: the sibling seam receives the EXACT event handle — no
    // transformation, across edge values.
    for event in [0u64, 42, u64::MAX] {
        let seen = Cell::new(u64::MAX);
        let out = on_tab_group_moved(event, |e| {
            seen.set(e);
            ()
        });
        assert_eq!(seen.get(), event);
        let _ = out;
    }
}

#[test]
fn unit_return_passthrough_any_type() {
    // P3: the seam's result flows back UNCHANGED — the generic T
    // carries it (String, numbers, Option).
    assert_eq!(on_tab_group_moved(1, |_| 42), 42);
    assert_eq!(on_tab_group_moved(1, |_| String::from("moved")), "moved");
    assert_eq!(on_tab_group_moved(1, |_| Some(7)), Some(7));
    assert_eq!(on_tab_group_moved(1, |_| ()), ());
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one seam invocation out; no duplication.
    let calls = Cell::new(0);
    on_tab_group_moved(5, |_| {
        calls.set(calls.get() + 1);
        ()
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_no_flags_at_group_level() {
    // Family pin: the group-moved seam is EVENT-ONLY (no flags
    // parameter — its type is FnOnce(u64)). The SYNC_FLAG_MOVE=4
    // appears only DOWNSTREAM, inside the on_tab_move leg (Q2148) —
    // witnessed by wiring the pair: the flags the delegate sees come
    // from the move leg, not from this handler.
    let flags = Cell::new(u32::MAX);
    on_tab_group_moved(3, |e| {
        rewritten_rust::zen::sessionstore::on_tab_move(e, |_ev, f| flags.set(f), || ())
    });
    assert_eq!(flags.get(), 4);
}

#[test]
fn unit_security_edge_handles_no_panic() {
    // Security pin: extreme handles never panic (opaque input).
    let out = on_tab_group_moved(u64::MAX, |e| e);
    assert_eq!(out, u64::MAX);
    let out0 = on_tab_group_moved(0, |e| e);
    assert_eq!(out0, 0);
}

#[test]
fn reference_matches_port_on_sample_events() {
    // Independent-reference agreement on a sample of events.
    for event in [0u64, 1, 2, 123, u64::MAX] {
        let (ref_event, ref_out) = ref_pass_through(event, |e| e.wrapping_mul(3));
        let port_out = on_tab_group_moved(event, |e| e.wrapping_mul(3));
        assert_eq!(ref_event, event);
        assert_eq!(port_out, ref_out);
    }
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: stable answers, no drift.
    for i in 0..1000 {
        let mut seen = Vec::new();
        let out = on_tab_group_moved(i as u64, |e| {
            seen.push(e);
            i
        });
        assert_eq!(seen, vec![i as u64], "case {i}");
        assert_eq!(out, i, "case {i}");
    }
}
