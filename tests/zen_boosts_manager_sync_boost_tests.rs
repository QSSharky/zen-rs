// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `syncBoostToBackend(domain)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:55` (Q0525 — size 9, SYNC):
// the pref + safe-mode gate, the registered-boost SET branch (the load
// chain + setBoostForDomain) vs the REMOVE branch. Pins from probe
// b296_probe.js P1-P9 (9/9; Node v24 host-language reimplementation
// with deterministic mocks). Citation: ZenBoostsManager.sys.mjs:55 —
// the queue row Q0525.
//
// The CHAIN-WITNESS is STRUCTURAL: the harness wires the REAL
// registered_boost_for_domain (Q0559 DONE — the getDomainEntry guard +
// the changeWasMade rideback) into the branch seam — the B285
// callee-seam convention; the null-route witness mirrors the
// update_boost :1148 caller precedent (#syncBoostToBackend(null)).
// The log is a plain RefCell (all the seams are NON-'static FnOnce —
// the B290/B295 pattern).

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{registered_boost_for_domain, sync_boost_to_backend, BoostEntry};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The raw-domain log formatter (the «null» rides VERBATIM — the
/// update_boost caller precedent).
fn dom(domain: Option<&str>) -> String {
    domain
        .map(str::to_string)
        .unwrap_or_else(|| "null".to_string())
}

/// The MOCKED run — the four seams log their legs (the probe mirror);
/// the `registered` answer drives the branch.
fn run_mocked(
    log: &RefCell<Vec<String>>,
    domain: Option<&str>,
    pref: bool,
    safe: bool,
    registered: bool,
) {
    sync_boost_to_backend(
        domain,
        pref,
        safe,
        |d| {
            log.borrow_mut().push(format!("registered:{}", dom(d)));
            registered
        },
        |d| {
            log.borrow_mut().push(format!("load-boost-data:{}", dom(d)));
            "carrier".to_string()
        },
        |d, data| {
            log.borrow_mut()
                .push(format!("set-boost:{}:{}", dom(d), data));
        },
        |d| {
            log.borrow_mut().push(format!("remove-boost:{}", dom(d)));
        },
    );
}

// The opaque carrier for the identity witness (the generic <D>).
struct TestCarrier {
    tag: u32,
}

// P1 — the FULL SET path (pref=true, safe=false, registered=true):
// the registered leg RAN then load + set (3 legs), NO remove.
#[test]
fn unit_leg_order_set_path() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), true, false, true);
    assert_legs(
        &log,
        &[
            "registered:example.com",
            "load-boost-data:example.com",
            "set-boost:example.com:carrier",
        ],
    );
}

// P2 — pref=FALSE: the && SHORT-CIRCUIT — the registered leg NEVER
// fires (the port takes the eager bools — the read-side difference is
// unobservable); the remove leg only.
#[test]
fn behavioral_pref_false_short_circuit() {
    let log = new_leg_log();
    // safe=true would matter IF the pref passed — the short-circuit
    // means neither operand's consumer runs.
    run_mocked(&log, Some("example.com"), false, true, true);
    let legs = log.borrow();
    assert!(
        !legs.iter().any(|l| l.starts_with("registered:")),
        "the short-circuit let the registered leg through: {:?}",
        legs
    );
    assert_legs(&log, &["remove-boost:example.com"]);
}

// P3 — safe-mode=TRUE (pref=true): enabled=false — the registered leg
// NEVER fires (the && short-circuit on enabled); remove only.
#[test]
fn behavioral_safe_mode_short_circuit() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), true, true, true);
    assert_legs(&log, &["remove-boost:example.com"]);
}

// P4 — enabled=true but registered=FALSE: the registered leg RAN
// (1 leg) THEN the remove path — load/set NEVER fire.
#[test]
fn behavioral_registered_false_path() {
    let log = new_leg_log();
    run_mocked(&log, Some("example.com"), true, false, false);
    let legs = log.borrow();
    assert!(
        !legs.iter().any(|l| l.starts_with("load-boost-data:")),
        "registered-false let the load leg through"
    );
    assert!(
        !legs.iter().any(|l| l.starts_with("set-boost:")),
        "registered-false let the set leg through"
    );
    assert_legs(
        &log,
        &["registered:example.com", "remove-boost:example.com"],
    );
}

// P5 — the NULL domain RIDES VERBATIM through every seam (the
// update_boost :1127 caller precedent — raw falsy domain flows in).
// BOTH branches: registered=true → set path; registered=false →
// remove path (the real JS semantics make registered(null)=false —
// the mock drives the port contract, not the JS guarantee).
#[test]
fn edge_null_domain_rides() {
    let log_set = new_leg_log();
    run_mocked(&log_set, None, true, false, true);
    assert_legs(
        &log_set,
        &[
            "registered:null",
            "load-boost-data:null",
            "set-boost:null:carrier",
        ],
    );
    let log_remove = new_leg_log();
    run_mocked(&log_remove, None, true, false, false);
    assert_legs(&log_remove, &["registered:null", "remove-boost:null"]);
}

// P9 — the EMPTY-string domain: NO falsy guard in the body — «» rides
// like any string (the B238 truthiness family differential).
#[test]
fn edge_empty_domain_rides() {
    let log = new_leg_log();
    run_mocked(&log, Some(""), true, false, true);
    assert_legs(
        &log,
        &["registered:", "load-boost-data:", "set-boost::carrier"],
    );
}

// P8 — the OPAQUE carrier: the load result rides to the set seam
// UNTOUCHED (the generic <D> — Rc identity witness; the clone-outside
// pattern — lesson 26).
#[test]
fn behavioral_carrier_identity() {
    let log = new_leg_log();
    let original = Rc::new(TestCarrier { tag: 7 });
    let for_load = original.clone();
    sync_boost_to_backend(
        Some("example.com"),
        true,
        false,
        |_| true,
        |_| for_load.clone(),
        |d, data| {
            log.borrow_mut().push(format!(
                "set-boost:{}:same={}",
                dom(d),
                Rc::ptr_eq(&data, &original)
            ));
        },
        |_| {},
    );
    assert_legs(&log, &["set-boost:example.com:same=true"]);
}

// CHAIN-WITNESS — the REAL registered_boost_for_domain (Q0559 DONE)
// in the branch seam: (A) the set path via the REAL guard logic
// (entry present + changeWasMade rideback true); (B) the NULL route —
// get_domain_entry(None) → None → the real guard returns false → the
// remove path (the update_boost :1148 caller precedent —
// #syncBoostToBackend(null)).
#[test]
fn chain_witness_real_registered_branch() {
    // (A) the SET path via the real Q0559 logic.
    let log_set = new_leg_log();
    sync_boost_to_backend(
        Some("example.com"),
        true,
        false,
        |d| {
            registered_boost_for_domain(
                d,
                |entry_domain| {
                    log_set
                        .borrow_mut()
                        .push(format!("get-entry:{}", dom(entry_domain)));
                    Some(BoostEntry)
                },
                |cwm_domain| {
                    log_set
                        .borrow_mut()
                        .push(format!("cwm:{}", dom(cwm_domain)));
                    true
                },
            )
        },
        |d| {
            log_set
                .borrow_mut()
                .push(format!("load-boost-data:{}", dom(d)));
            "carrier".to_string()
        },
        |d, data| {
            log_set
                .borrow_mut()
                .push(format!("set-boost:{}:{}", dom(d), data));
        },
        |d| {
            log_set
                .borrow_mut()
                .push(format!("remove-boost:{}", dom(d)));
        },
    );
    assert_legs(
        &log_set,
        &[
            "get-entry:example.com",
            "cwm:example.com",
            "load-boost-data:example.com",
            "set-boost:example.com:carrier",
        ],
    );
    // (B) the NULL route — the real guard returns false.
    let log_null = new_leg_log();
    sync_boost_to_backend(
        None,
        true,
        false,
        |d| {
            registered_boost_for_domain(
                d,
                |entry_domain| {
                    log_null
                        .borrow_mut()
                        .push(format!("get-entry:{}", dom(entry_domain)));
                    None::<BoostEntry>
                },
                |_| true,
            )
        },
        |d| {
            log_null
                .borrow_mut()
                .push(format!("load-boost-data:{}", dom(d)));
            "carrier".to_string()
        },
        |d, data| {
            log_null
                .borrow_mut()
                .push(format!("set-boost:{}:{}", dom(d), data));
        },
        |d| {
            log_null
                .borrow_mut()
                .push(format!("remove-boost:{}", dom(d)));
        },
    );
    assert_legs(&log_null, &["get-entry:null", "remove-boost:null"]);
}

// P6 — the PURITY: the P1 matrix ×1000 — identical legs.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, Some("example.com"), true, false, true);
        log.into_inner()
    });
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[0], "registered:example.com");
    assert_eq!(legs[1], "load-boost-data:example.com");
    assert_eq!(legs[2], "set-boost:example.com:carrier");
}
