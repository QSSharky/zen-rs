// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabMove(aEvent)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1532` (Q2148 — size
// 4): the delegate(Q2133) with SYNC_FLAG_MOVE + `return
// Promise.resolve();`. Citation: ZenWindowSync.sys.mjs:1532 — the
// queue row Q2148 (own line, exact, no range). Pins from probe
// b196_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::sessionstore::on_tab_move;
use std::cell::Cell;

/// The IN-TEST reference — an independent delegate-then-resolve
/// model. Returns the recorded order.
fn ref_on_tab_move(move_flag: u32, order: &mut Vec<String>) -> String {
    // JS: this.#delegateGenericSyncEvent(aEvent, SYNC_FLAG_MOVE);
    order.push(format!("del:{move_flag}"));
    // JS: return Promise.resolve();
    order.push("res".to_string());
    "promise".to_string()
}

/// Runs the port; returns (order log, resolve result).
fn port_run(event: u64, resolve_value: &'static str) -> (Vec<String>, String) {
    let order = std::cell::RefCell::new(Vec::new());
    let out = on_tab_move(
        event,
        |_e, f| order.borrow_mut().push(format!("del:{f}")),
        || {
            order.borrow_mut().push("res".to_string());
            resolve_value.to_string()
        },
    );
    let log = order.borrow().to_vec();
    (log, out)
}

#[test]
fn unit_delegate_receives_move_flag_verbatim() {
    // P2: the delegate leg sees SYNC_FLAG_MOVE — the VERBATIM value
    // 4 (ZenWindowSync.sys.mjs:83 `1 << 2`), and the constant agrees.
    let flags = Cell::new(u32::MAX);
    on_tab_move(1, |_e, f| flags.set(f), || ());
    assert_eq!(flags.into_inner(), 4);
    assert_eq!(
        rewritten_rust::zen::sessionstore::zen_window_sync_handlers::SYNC_FLAG_MOVE,
        4
    );
}

#[test]
fn unit_order_delegate_then_resolve() {
    // P2 order witness: the delegate runs FIRST, the resolve seam
    // SECOND (the B133 linearization — sync port, host chains).
    let (order, _) = port_run(1, "promise");
    assert_eq!(order, vec!["del:4", "res"]);
}

#[test]
fn unit_returns_resolve_result() {
    // P2: the returned value is the Promise.resolve() seam's result
    // (the host owns the Promise shape).
    let (_, out) = port_run(9, "promise-A");
    assert_eq!(out, "promise-A");
    let (_, out2) = port_run(9, "");
    assert_eq!(out2, "");
}

#[test]
fn unit_seams_called_exactly_once() {
    // Each seam fires exactly once per call — no double delegation.
    let del = Cell::new(0);
    let res = Cell::new(0);
    on_tab_move(
        3,
        |_e, _f| del.set(del.get() + 1),
        || {
            res.set(res.get() + 1);
            ()
        },
    );
    assert_eq!(del.get(), 1);
    assert_eq!(res.get(), 1);
}

#[test]
fn unit_security_edge_handles_no_panic() {
    // Security pin: extreme event handles never panic (opaque input).
    for event in [0u64, u64::MAX] {
        let flags = Cell::new(0);
        on_tab_move(event, |_e, f| flags.set(f), || event);
        assert_eq!(flags.get(), 4);
    }
}

#[test]
fn family_pair_group_moved_end_to_end() {
    // Family pin (Q2160 — on_TabGroupMoved): the group-moved handler
    // wires THIS function as its seam; the event flows through and
    // the MOVE flag appears only at this leg, the resolve result
    // passes back through the pair.
    let event = 42u64;
    let (order, out) = {
        let order = std::cell::RefCell::new(Vec::new());
        let result = rewritten_rust::zen::sessionstore::on_tab_group_moved(event, |e| {
            on_tab_move(
                e,
                |_ev, f| order.borrow_mut().push(format!("del:{f}")),
                || {
                    order.borrow_mut().push("res".to_string());
                    "via-pair"
                },
            )
        });
        let log = order.borrow().to_vec();
        (log, result)
    };
    assert_eq!(order, vec!["del:4", "res"]);
    assert_eq!(out, "via-pair");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: stable answers, no drift — the order log always
    // matches the independent reference.
    for i in 0..1000 {
        let mut expect_order = Vec::new();
        let expect_out = ref_on_tab_move(4, &mut expect_order);
        let (order, out) = port_run(i, "promise");
        assert_eq!(order, expect_order, "case {i}");
        assert_eq!(out, expect_out, "case {i}");
    }
}
