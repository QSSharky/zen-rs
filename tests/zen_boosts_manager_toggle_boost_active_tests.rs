// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `toggleBoostActiveForDomain(domain, id)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:423` (Q0546 — size 23, SYNC):
// the nested entry/has guards around the TOGGLE branch (activeBoostId
// === id → OFF / else → ON) + the THREE tail legs INSIDE the has guard
// (the Q0545 DIFFERENTIAL — there the tail was UNCONDITIONAL). Pins
// from probe b298_probe.js T1-T10 (12/12; Node v24 host-language
// reimplementation with deterministic mocks). Citation:
// ZenBoostsManager.sys.mjs:423 — the queue row Q0546.
//
// The CHAIN-WITNESS is STRUCTURAL: the harness wires the REAL
// get_active_boost_id (Q0527-era DONE :156 — the toggle read, host
// adaptation: the seam closure re-resolves by domain + provides the
// DomainEntry carrier) AND witnesses the REAL notify() (Q0550 DONE)
// composed inside the port (the B246 precedent). The log is a plain
// RefCell (all the seams are NON-'static FnOnce — the B290/B295/B296
// pattern).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::{
    get_active_boost_id, toggle_boost_active_for_domain, DomainEntry,
};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The raw-domain/id log formatter (the «null» rides VERBATIM — the
/// load-position RAW precedent).
fn dom(value: Option<&str>) -> String {
    value
        .map(str::to_string)
        .unwrap_or_else(|| "null".to_string())
}

/// The subject formatter (None → «null» — the K1 differential).
fn subj(value: Option<u64>) -> String {
    value
        .map(|v| v.to_string())
        .unwrap_or_else(|| "null".to_string())
}

/// The MOCKED run — the eight seams log their legs (the probe mirror);
/// the `entry`/`has` answers drive the guards + `active` is the current
/// activeBoostId (the === comparison input).
fn run_mocked(
    log: &RefCell<Vec<String>>,
    domain: Option<&str>,
    id: Option<&str>,
    entry: bool,
    has: bool,
    active: Option<&str>,
) {
    toggle_boost_active_for_domain(
        domain,
        id,
        |d| {
            log.borrow_mut().push(format!("get-entry:{}", dom(d)));
            entry
        },
        |i| {
            log.borrow_mut().push(format!("has-boost:{}", dom(i)));
            has
        },
        || {
            let value = active.map(str::to_string);
            log.borrow_mut().push(format!("get-active:{}", dom(active)));
            value
        },
        |v| {
            log.borrow_mut().push(format!("set-active:{}", dom(v)));
        },
        |s, topic, data| {
            log.borrow_mut()
                .push(format!("notify-active:{}:{}:{}", subj(s), topic, dom(data)));
        },
        || {
            log.borrow_mut().push("write-to-disk".to_string());
        },
        |d| {
            log.borrow_mut().push(format!("sync-backend:{}", dom(d)));
        },
        |s, topic| {
            log.borrow_mut()
                .push(format!("notify:{}:{}", subj(s), topic));
        },
    );
}

// T1 — the TOGGLE-OFF path (activeBoostId === id): set null + notify
// {id:null} + the THREE tail legs INSIDE the has guard (8 total).
#[test]
fn unit_leg_order_toggle_off() {
    let log = new_leg_log();
    run_mocked(
        &log,
        Some("example.com"),
        Some("boost-1"),
        true,
        true,
        Some("boost-1"),
    );
    assert_legs(
        &log,
        &[
            "get-entry:example.com",
            "has-boost:boost-1",
            "get-active:boost-1",
            "set-active:null",
            "notify-active:null:zen-boosts-active-change:null",
            "write-to-disk",
            "sync-backend:example.com",
            "notify:null:zen-boosts-update",
        ],
    );
}

// T2 — the TOGGLE-ON path (activeBoostId !== id): set id + notify {id}
// + the THREE tail legs (8 total).
#[test]
fn behavioral_toggle_on() {
    let log = new_leg_log();
    run_mocked(
        &log,
        Some("example.com"),
        Some("boost-2"),
        true,
        true,
        Some("boost-1"),
    );
    assert_legs(
        &log,
        &[
            "get-entry:example.com",
            "has-boost:boost-2",
            "get-active:boost-1",
            "set-active:boost-2",
            "notify-active:null:zen-boosts-active-change:boost-2",
            "write-to-disk",
            "sync-backend:example.com",
            "notify:null:zen-boosts-update",
        ],
    );
}

// T3 — entry ABSENT: ZERO legs beyond the presence read (the tail is
// INSIDE the has guard; the whole block is skipped — the Q0545
// DIFFERENTIAL).
#[test]
fn behavioral_entry_absent_zero() {
    let log = new_leg_log();
    run_mocked(
        &log,
        Some("example.com"),
        Some("boost-1"),
        false,
        true,
        Some("boost-1"),
    );
    assert_legs(&log, &["get-entry:example.com"]);
}

// T4 — has FALSE: the branch + tail SKIPPED (only get-entry + has-boost
// legs — the tail is INSIDE the has guard).
#[test]
fn behavioral_has_false_skips_tail() {
    let log = new_leg_log();
    run_mocked(
        &log,
        Some("example.com"),
        Some("boost-1"),
        true,
        false,
        Some("boost-1"),
    );
    assert_legs(&log, &["get-entry:example.com", "has-boost:boost-1"]);
}

// T5 — the === STRICT comparison matrix: null===null OFF (T5a),
// "a"!=="b" ON (T5b), null!=="a" ON (T5c).
#[test]
fn behavioral_eq_strict_matrix() {
    // null === null → toggle-OFF (set null).
    let log_off = new_leg_log();
    run_mocked(&log_off, Some("d"), None, true, true, None);
    let legs = log_off.borrow();
    assert!(
        legs.contains(&"set-active:null".to_string()),
        "null===null did not take the OFF branch: {:?}",
        legs
    );
    drop(legs);
    // "a" !== "b" → toggle-ON (set "b").
    let log_on = new_leg_log();
    run_mocked(&log_on, Some("d"), Some("b"), true, true, Some("a"));
    let legs = log_on.borrow();
    assert!(
        legs.contains(&"set-active:b".to_string()),
        "a!==b did not take the ON branch: {:?}",
        legs
    );
    drop(legs);
    // null !== "a" → toggle-ON (set "a").
    let log_on2 = new_leg_log();
    run_mocked(&log_on2, Some("d"), Some("a"), true, true, None);
    let legs = log_on2.borrow();
    assert!(
        legs.contains(&"set-active:a".to_string()),
        "null!==a did not take the ON branch: {:?}",
        legs
    );
}

// T6 — the data variant: OFF → `{ id: null }`, ON → `{ id }` (the
// notify data DIFFERS by branch).
#[test]
fn behavioral_data_variant() {
    let log_off = new_leg_log();
    run_mocked(&log_off, Some("d"), Some("x"), true, true, Some("x"));
    let legs = log_off.borrow();
    assert!(
        legs.contains(&"notify-active:null:zen-boosts-active-change:null".to_string()),
        "OFF data variant wrong: {:?}",
        legs
    );
    drop(legs);
    let log_on = new_leg_log();
    run_mocked(&log_on, Some("d"), Some("x"), true, true, Some("y"));
    let legs = log_on.borrow();
    assert!(
        legs.contains(&"notify-active:null:zen-boosts-active-change:x".to_string()),
        "ON data variant wrong: {:?}",
        legs
    );
}

// T7 — the NULL domain + NULL id ride VERBATIM (the load-position RAW
// precedent); entry present + has true + active null === id null →
// toggle-OFF.
#[test]
fn edge_null_domain_id_rides() {
    let log = new_leg_log();
    run_mocked(&log, None, None, true, true, None);
    let legs = log.borrow();
    assert!(legs.contains(&"get-entry:null".to_string()), "domain lost");
    assert!(legs.contains(&"has-boost:null".to_string()), "id lost");
    assert!(
        legs.contains(&"set-active:null".to_string()),
        "OFF write lost"
    );
    assert!(
        legs.contains(&"sync-backend:null".to_string()),
        "sync domain lost"
    );
}

// T10 — the tail order INSIDE the has guard: write THEN sync THEN
// notify (the source order :440/:441/:442).
#[test]
fn behavioral_tail_order_inside_guard() {
    let log = new_leg_log();
    run_mocked(
        &log,
        Some("example.com"),
        Some("boost-1"),
        true,
        true,
        Some("boost-1"),
    );
    let legs = log.borrow();
    let i_write = legs
        .iter()
        .position(|l| l == "write-to-disk")
        .expect("write leg");
    let i_sync = legs
        .iter()
        .position(|l| l.starts_with("sync-backend:"))
        .expect("sync leg");
    let i_notify = legs
        .iter()
        .position(|l| l.starts_with("notify:"))
        .expect("notify leg");
    assert!(
        i_write < i_sync && i_sync < i_notify,
        "order: write {} sync {} notify {}",
        i_write,
        i_sync,
        i_notify
    );
}

// CHAIN-WITNESS — the REAL get_active_boost_id (Q0527-era DONE :156 —
// `get_domain_entry(domain).and_then(|e| e.active_boost_id)`) as the
// toggle read: the host adaptation — the seam closure re-resolves by
// domain + provides the DomainEntry carrier. active_boost_id
// "boost-1" === id "boost-1" → the OFF branch (set null).
#[test]
fn chain_witness_real_get_active_boost_id() {
    let log = new_leg_log();
    toggle_boost_active_for_domain(
        Some("example.com"),
        Some("boost-1"),
        |_| true,
        |_| true,
        || {
            // The REAL Q0527-era port — reads the entry's active_boost_id
            // (the host adaptation: re-resolve by domain + the carrier).
            let result = get_active_boost_id("example.com", |_| {
                Some(DomainEntry {
                    active_boost_id: Some("boost-1".to_string()),
                })
            });
            log.borrow_mut()
                .push(format!("real-get-active:{:?}", result));
            result
        },
        |v| {
            log.borrow_mut().push(format!("set-active:{}", dom(v)));
        },
        |_, _, _| {},
        || {},
        |d| {
            log.borrow_mut().push(format!("sync-backend:{}", dom(d)));
        },
        |_, _| {},
    );
    let legs = log.borrow();
    assert!(
        legs.contains(&"real-get-active:Some(\"boost-1\")".to_string()),
        "the real Q0527-era read did not ride: {:?}",
        legs
    );
    assert!(
        legs.contains(&"set-active:null".to_string()),
        "the real read did not drive the OFF branch: {:?}",
        legs
    );
}

// CHAIN-WITNESS — the REAL notify() (Q0550 DONE :826) COMPOSED inside
// the port (the B246 update_boost :1137 precedent): the notify_observers
// seam receives (None, «zen-boosts-update») — the subject None (the K1
// differential) + the topic VERBATIM (the body exists exactly once
// here — the composition witness).
#[test]
fn chain_witness_real_notify_composition() {
    let log = new_leg_log();
    toggle_boost_active_for_domain(
        Some("example.com"),
        Some("boost-1"),
        |_| true,
        |_| true,
        || Some("boost-1".to_string()),
        |_| {},
        |_, _, _| {},
        || {},
        |_| {},
        |s, topic| {
            log.borrow_mut()
                .push(format!("notify-subject:{}:topic:{}", subj(s), topic));
        },
    );
    assert_legs(&log, &["notify-subject:null:topic:zen-boosts-update"]);
}

// T8 — the PURITY: the T1 matrix ×1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(
            &log,
            Some("example.com"),
            Some("boost-1"),
            true,
            true,
            Some("boost-1"),
        );
        log.into_inner()
    });
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[0], "get-entry:example.com");
    assert_eq!(legs[3], "set-active:null");
    assert_eq!(legs[7], "notify:null:zen-boosts-update");
}
