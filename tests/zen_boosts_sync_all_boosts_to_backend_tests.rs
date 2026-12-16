// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `syncAllBoostsToBackend()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:65` (Q0526):
// `lazy.backend.removeAllBoosts()` FIRST (observed order), then
// `#syncBoostToBackend(domain)` per registeredDomains key in Map
// INSERTION order. Probe pins (/tmp/opencode/b101_probe.js P6/P7/P8;
// Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::sync_all_boosts_to_backend;
use std::cell::Cell;
use std::cell::RefCell;

/// The port consumes owned keys (Map insertion order supplied by the
/// caller) — the helper keeps the test literals readable.
fn keys(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn unit_remove_fires_before_every_sync() {
    // Probe P6 order witness: "remove" is the FIRST recorded event —
    // before any per-domain sync (a swapped order fails the compare).
    let order = RefCell::new(Vec::<String>::new());
    sync_all_boosts_to_backend(
        || order.borrow_mut().push("remove".to_string()),
        keys(&["b", "a", "c"]),
        |domain| order.borrow_mut().push(format!("sync:{domain}")),
    );
    assert_eq!(order.borrow().first().map(String::as_str), Some("remove"));
    assert_eq!(
        *order.borrow(),
        vec![
            "remove".to_string(),
            "sync:b".to_string(),
            "sync:a".to_string(),
            "sync:c".to_string()
        ]
    );
}

#[test]
fn unit_insertion_order_preserved() {
    // Probe P6: the syncs receive the keys in the GIVEN order (the
    // caller supplies Map insertion order — b, a, c — and the port
    // preserves it; no sorting).
    let syncs = RefCell::new(Vec::<String>::new());
    sync_all_boosts_to_backend(
        || {},
        keys(&["example.com", "aaa.example", "zzz.example"]),
        |domain| syncs.borrow_mut().push(domain.to_string()),
    );
    assert_eq!(
        *syncs.borrow(),
        vec![
            "example.com".to_string(),
            "aaa.example".to_string(),
            "zzz.example".to_string()
        ]
    );
}

#[test]
fn edge_empty_keys_remove_only() {
    // Probe P7: empty domain keys — removeAllBoosts fires exactly
    // once, ZERO syncs (the loop body never runs).
    let removes = Cell::new(0usize);
    let syncs = Cell::new(0usize);
    sync_all_boosts_to_backend(
        || removes.set(removes.get() + 1),
        Vec::<String>::new(),
        |_domain| syncs.set(syncs.get() + 1),
    );
    assert_eq!(removes.get(), 1);
    assert_eq!(syncs.get(), 0);
}

#[test]
fn unit_single_key() {
    // A single key: remove + exactly one sync with that key.
    let syncs = RefCell::new(Vec::<String>::new());
    sync_all_boosts_to_backend(
        || {},
        keys(&["only.example"]),
        |domain| syncs.borrow_mut().push(domain.to_string()),
    );
    assert_eq!(*syncs.borrow(), vec!["only.example".to_string()]);
}

#[test]
fn unit_syncs_receive_exact_keys() {
    // Every key arrives byte-for-byte (unicode, empty string — the
    // unit performs no transformation).
    let syncs = RefCell::new(Vec::<String>::new());
    sync_all_boosts_to_backend(
        || {},
        keys(&["домен.рф", "", "a b"]),
        |domain| syncs.borrow_mut().push(domain.to_string()),
    );
    assert_eq!(
        *syncs.borrow(),
        vec!["домен.рф".to_string(), String::new(), "a b".to_string()]
    );
}

#[test]
fn family_pin_iteration_convention() {
    // The iteration follows the same insertion-order convention as
    // `load_boosts_from_store`'s Map-pair visit order (Q0538 family):
    // a 2-key set keeps the given order in both units' semantics.
    let order = RefCell::new(Vec::<String>::new());
    sync_all_boosts_to_backend(
        || {},
        keys(&["z", "y"]),
        |domain| order.borrow_mut().push(domain.to_string()),
    );
    assert_eq!(*order.borrow(), vec!["z".to_string(), "y".to_string()]);
}

#[test]
fn purity_two_runs_identical_sequences() {
    // Probe P8: the unit is stateless — two runs over the same keys
    // record identical sequences (remove-first each time).
    let run = || {
        let order = RefCell::new(Vec::<String>::new());
        sync_all_boosts_to_backend(
            || order.borrow_mut().push("remove".to_string()),
            keys(&["a", "b"]),
            |domain| order.borrow_mut().push(format!("sync:{domain}")),
        );
        // let-binding: the Ref temporary must not outlive `order` in
        // tail position (E0597 pattern).
        let snapshot = order.borrow().clone();
        snapshot
    };
    assert_eq!(run(), run());
}

#[test]
fn security_thousand_keys_all_synced() {
    // Probe P8 scale: 1000 keys — every one synced, remove fires
    // EXACTLY once (not per key), no crash.
    let removes = Cell::new(0usize);
    let syncs = Cell::new(0usize);
    let keys: Vec<String> = (0..1000).map(|k| format!("dom-{k}")).collect();
    sync_all_boosts_to_backend(
        || removes.set(removes.get() + 1),
        keys,
        |_domain| syncs.set(syncs.get() + 1),
    );
    assert_eq!(syncs.get(), 1000);
    assert_eq!(removes.get(), 1);
}
