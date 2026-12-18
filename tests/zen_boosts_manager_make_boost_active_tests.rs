// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `makeBoostActiveForDomain(domain, id)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:401` (Q0545 — size 15,
// SYNC): the nested entry/has guards around the activeBoostId write +
// the FOUR unconditional tail legs (notify-active data form,
// writeToDisk, syncBoostToBackend, notify). Pins from probe
// b297_probe.js P1-P9 (9/9; Node v24 host-language reimplementation
// with deterministic mocks). Citation: ZenBoostsManager.sys.mjs:401 —
// the queue row Q0545.
//
// The CHAIN-WITNESS is STRUCTURAL: the harness wires the REAL
// get_domain_entry (Q0532 DONE — the has+get guard, presence
// adaptation) AND witnesses the REAL notify() (Q0550 DONE) composed
// inside the port (the B246 update_boost precedent — the subject None
// + the «zen-boosts-update» topic ride through the seam). The log is
// a plain RefCell (all the seams are NON-'static FnOnce — the
// B290/B295/B296 pattern).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::{get_domain_entry, make_boost_active_for_domain};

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

/// The MOCKED run — the seven seams log their legs (the probe mirror);
/// the `entry`/`has` answers drive the guards.
fn run_mocked(
    log: &RefCell<Vec<String>>,
    domain: Option<&str>,
    id: Option<&str>,
    entry: bool,
    has: bool,
) {
    make_boost_active_for_domain(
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
        |i| {
            log.borrow_mut().push(format!("set-active:{}", dom(i)));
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

// P1 — the FULL path (entry present + has true): the write leg + the
// FOUR unconditional tail legs (7 total).
#[test]
fn unit_leg_order_full_path() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), Some("boost-1"), true, true);
    assert_legs(
        &log,
        &[
            "get-entry:example.com",
            "has-boost:boost-1",
            "set-active:boost-1",
            "notify-active:null:zen-boosts-active-change:boost-1",
            "write-to-disk",
            "sync-backend:example.com",
            "notify:null:zen-boosts-update",
        ],
    );
}

// P2 — entry ABSENT: the has-boost + set-active legs NEVER fire (the
// nested guard); the FOUR tail legs still fire (5 total).
#[test]
fn behavioral_entry_absent_skips_guards() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), Some("boost-1"), false, true);
    let legs = log.borrow();
    assert!(
        !legs.iter().any(|l| l.starts_with("has-boost:")),
        "entry-absent let the has-boost leg through"
    );
    assert!(
        !legs.iter().any(|l| l.starts_with("set-active:")),
        "entry-absent let the write leg through"
    );
    assert_legs(
        &log,
        &[
            "get-entry:example.com",
            "notify-active:null:zen-boosts-active-change:boost-1",
            "write-to-disk",
            "sync-backend:example.com",
            "notify:null:zen-boosts-update",
        ],
    );
}

// P3 — entry present but has FALSE: the set-active leg NEVER fires;
// the has-boost leg RAN (1 leg); the tail still fires (6 total).
#[test]
fn behavioral_has_false_skips_write() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), Some("boost-1"), true, false);
    let legs = log.borrow();
    assert!(
        !legs.iter().any(|l| l.starts_with("set-active:")),
        "has-false let the write leg through"
    );
    assert_legs(
        &log,
        &[
            "get-entry:example.com",
            "has-boost:boost-1",
            "notify-active:null:zen-boosts-active-change:boost-1",
            "write-to-disk",
            "sync-backend:example.com",
            "notify:null:zen-boosts-update",
        ],
    );
}

// P4 — the topic VERBATIM «zen-boosts-active-change» (the FAMILY
// DIFFERENTIAL vs the notify() «zen-boosts-update») + the subject
// null → «null» + the data { id } rides.
#[test]
fn behavioral_topic_and_data_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), Some("boost-9"), true, true);
    let legs = log.borrow();
    let active = legs
        .iter()
        .find(|l| l.starts_with("notify-active:"))
        .expect("the active-change leg");
    assert_eq!(
        active,
        "notify-active:null:zen-boosts-active-change:boost-9"
    );
}

// P5 — the NULL domain + NULL id ride VERBATIM through every seam
// (the load-position RAW precedent — falsy domain flows in).
#[test]
fn edge_null_domain_id_rides() {
    let log = new_leg_log();
    run_mocked(&log, None, None, true, true);
    assert_legs(
        &log,
        &[
            "get-entry:null",
            "has-boost:null",
            "set-active:null",
            "notify-active:null:zen-boosts-active-change:null",
            "write-to-disk",
            "sync-backend:null",
            "notify:null:zen-boosts-update",
        ],
    );
}

// P9 — the EMPTY-string id rides like any string (the update_boost U3
// precedent — the Map key accepts the null/empty id VERBATIM).
#[test]
fn edge_empty_id_rides() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), Some(""), true, true);
    let legs = log.borrow();
    assert!(legs.contains(&"has-boost:".to_string()), "empty id lost");
    assert!(legs.contains(&"set-active:".to_string()), "write lost");
}

// P8 — the ORDER: the FOUR tail legs fire in the SOURCE order
// (notify-active THEN write-to-disk THEN sync-backend THEN notify)
// and AFTER the guard block.
#[test]
fn behavioral_tail_order_source() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), Some("boost-1"), true, true);
    let legs = log.borrow();
    let i_active = legs
        .iter()
        .position(|l| l.starts_with("notify-active:"))
        .expect("active leg");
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
        i_active < i_write && i_write < i_sync && i_sync < i_notify,
        "order: active {} write {} sync {} notify {}",
        i_active,
        i_write,
        i_sync,
        i_notify
    );
}

// CHAIN-WITNESS — the REAL get_domain_entry (Q0532 DONE :301 — the
// has+get guard) in the presence seam (the host adaptation: the raw
// Option flows through unwrap_or + .is_some()): (A) the domain PRESENT
// in the mock map → the real guard returns true → the full path; (B)
// the domain ABSENT → the real guard returns false → the guards skip.
#[test]
fn chain_witness_real_get_domain_entry() {
    let map: Vec<(String, u32)> = vec![("example.com".to_string(), 42)];
    // (A) the domain PRESENT — the real Q0532 guard passes.
    let log_a = new_leg_log();
    make_boost_active_for_domain(
        Some("example.com"),
        Some("boost-1"),
        |d| {
            let present = get_domain_entry(
                d.unwrap_or(""),
                |dom| map.iter().any(|(k, _)| k == dom),
                |dom| {
                    map.iter()
                        .find(|(k, _)| k == dom)
                        .map(|(_, v)| *v)
                        .unwrap_or(0)
                },
            )
            .is_some();
            log_a
                .borrow_mut()
                .push(format!("real-get-entry:{}", present));
            present
        },
        |i| {
            log_a.borrow_mut().push(format!("has-boost:{}", dom(i)));
            true
        },
        |i| {
            log_a.borrow_mut().push(format!("set-active:{}", dom(i)));
        },
        |_, _, _| {},
        || {},
        |d| {
            log_a.borrow_mut().push(format!("sync-backend:{}", dom(d)));
        },
        |_, _| {},
    );
    let legs = log_a.borrow();
    assert!(
        legs.iter()
            .position(|l| l == "real-get-entry:true")
            .is_some(),
        "the real Q0532 guard did not pass: {:?}",
        legs
    );
    assert!(
        legs.iter().any(|l| l == "set-active:boost-1"),
        "the real guard skipped the write: {:?}",
        legs
    );
    drop(legs);
    // (B) the domain ABSENT — the real Q0532 guard fails → skip.
    let log_b = new_leg_log();
    make_boost_active_for_domain(
        Some("missing.com"),
        Some("boost-1"),
        |d| {
            let present = get_domain_entry(
                d.unwrap_or(""),
                |dom| map.iter().any(|(k, _)| k == dom),
                |dom| {
                    map.iter()
                        .find(|(k, _)| k == dom)
                        .map(|(_, v)| *v)
                        .unwrap_or(0)
                },
            )
            .is_some();
            log_b
                .borrow_mut()
                .push(format!("real-get-entry:{}", present));
            present
        },
        |i| {
            log_b.borrow_mut().push(format!("has-boost:{}", dom(i)));
            true
        },
        |i| {
            log_b.borrow_mut().push(format!("set-active:{}", dom(i)));
        },
        |_, _, _| {},
        || {},
        |d| {
            log_b.borrow_mut().push(format!("sync-backend:{}", dom(d)));
        },
        |_, _| {},
    );
    let legs = log_b.borrow();
    assert!(
        legs.iter().any(|l| l == "real-get-entry:false"),
        "the real Q0532 guard passed for an absent domain: {:?}",
        legs
    );
    assert!(
        !legs.iter().any(|l| l.starts_with("has-boost:")),
        "the real guard let the has-boost leg through: {:?}",
        legs
    );
}

// CHAIN-WITNESS — the REAL notify() (Q0550 DONE :826) COMPOSED inside
// the port (the B246 update_boost :1137 precedent): the notify_observers
// seam receives (None, «zen-boosts-update») — the subject None (the
// K1 differential) + the topic VERBATIM (the body exists exactly once
// here — the composition witness).
#[test]
fn chain_witness_real_notify_composition() {
    let log = new_leg_log();
    make_boost_active_for_domain(
        Some("example.com"),
        Some("boost-1"),
        |_| true,
        |_| true,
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

// P6 — the PURITY: the P1 matrix ×1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, Some("example.com"), Some("boost-1"), true, true);
        log.into_inner()
    });
    assert_eq!(legs.len(), 7);
    assert_eq!(legs[0], "get-entry:example.com");
    assert_eq!(legs[2], "set-active:boost-1");
    assert_eq!(legs[6], "notify:null:zen-boosts-update");
}
