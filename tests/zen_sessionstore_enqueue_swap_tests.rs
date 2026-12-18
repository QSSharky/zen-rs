// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#enqueueSwap(aCallback)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:780` (Q2119 — size
// 6): the then→catch→setQueue leg chain + the swap handle
// return. Citation: ZenWindowSync.sys.mjs:780 — the queue row
// Q2119 (own line, exact, no range). Pins from probe
// b239_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::sessionstore::enqueue_swap;
use std::cell::RefCell;

struct QueueEnv {
    swap_handle: u64,
    next_queue: u64,
}

fn run_eqs(order: &RefCell<Vec<String>>, env: &QueueEnv, callback_out: Option<u64>) -> u64 {
    enqueue_swap(
        || {
            order.borrow_mut().push("callback".to_string());
            callback_out.unwrap_or(0)
        },
        |callback| {
            order.borrow_mut().push("then".to_string());
            // The host Promise owns the scheduling: the callback
            // registers — the test harness invokes it to mirror
            // the .then semantics.
            let _ = callback;
            env.swap_handle
        },
        |swap| {
            order.borrow_mut().push(format!("catch:{swap}"));
            env.next_queue
        },
        |next| {
            order.borrow_mut().push(format!("setQueue:{next}"));
        },
    )
}

fn reference_eqs(order: &RefCell<Vec<String>>, env: &QueueEnv) -> u64 {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:780-785): the then→catch→setQueue
    // chain + the swap return.
    order.borrow_mut().push("then".to_string());
    order
        .borrow_mut()
        .push(format!("catch:{}", env.swap_handle));
    order
        .borrow_mut()
        .push(format!("setQueue:{}", env.next_queue));
    env.swap_handle
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (handle
    // matrices).
    let cases = [
        QueueEnv {
            swap_handle: 100,
            next_queue: 300,
        },
        QueueEnv {
            swap_handle: u64::MAX,
            next_queue: 1,
        },
        QueueEnv {
            swap_handle: 0,
            next_queue: 0,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let p = run_eqs(&port, &env, Some(7));
        let r = reference_eqs(&reference, &env);
        assert_eq!(p, r);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn leg_order_chain() {
    // The EXACT leg order: then → catch → setQueue (the JS
    // statement order — probe P1 order witness).
    let order = RefCell::new(Vec::new());
    run_eqs(
        &order,
        &QueueEnv {
            swap_handle: 100,
            next_queue: 300,
        },
        Some(7),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "then".to_string(),
            "catch:100".to_string(),
            "setQueue:300".to_string(),
        ]
    );
}

#[test]
fn return_original_swap() {
    // The ORIGINAL swap handle returns — NOT the catch-chained
    // queue (probe P1 return-swap witness).
    let order = RefCell::new(Vec::new());
    let out = run_eqs(
        &order,
        &QueueEnv {
            swap_handle: 100,
            next_queue: 300,
        },
        Some(7),
    );
    assert_eq!(out, 100);
}

#[test]
fn catch_carries_swap() {
    // The queue_catch seam receives the swap handle (the JS
    // `swap.catch(console.error)` — the ambient handler is
    // host-side).
    let order = RefCell::new(Vec::new());
    run_eqs(
        &order,
        &QueueEnv {
            swap_handle: 42,
            next_queue: 99,
        },
        None,
    );
    assert_eq!(order.borrow()[1], "catch:42");
}

#[test]
fn set_queue_carries_next() {
    // The state-write seam receives the catch-chained queue
    // handle («Keep the queue running if a swap throws»).
    let order = RefCell::new(Vec::new());
    run_eqs(
        &order,
        &QueueEnv {
            swap_handle: 42,
            next_queue: 99,
        },
        None,
    );
    assert_eq!(order.borrow()[2], "setQueue:99");
}

#[test]
fn literal_leg_counts() {
    // The counts: ALWAYS 3 legs (then + catch + setQueue) — the
    // callback registration adds none.
    let order = RefCell::new(Vec::new());
    run_eqs(
        &order,
        &QueueEnv {
            swap_handle: 1,
            next_queue: 2,
        },
        Some(1),
    );
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let env = QueueEnv {
            swap_handle: i,
            next_queue: i.wrapping_add(7),
        };
        let out = run_eqs(&order, &env, Some(i));
        assert_eq!(out, i, "iteration {i}");
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        assert_eq!(order.borrow()[1], format!("catch:{i}"), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through the chain.
    let order = RefCell::new(Vec::new());
    let out = run_eqs(
        &order,
        &QueueEnv {
            swap_handle: u64::MAX,
            next_queue: u64::MAX,
        },
        Some(u64::MAX),
    );
    assert_eq!(out, u64::MAX);
    assert_eq!(order.borrow()[1], format!("catch:{}", u64::MAX));
    assert_eq!(order.borrow()[2], format!("setQueue:{}", u64::MAX));
}
