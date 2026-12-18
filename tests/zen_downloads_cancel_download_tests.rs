// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#cancelDownload(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:437`
// (Q1565 — size 7): the five-link cancel chain (the B239
// async-convention — the Promise wrapper host-side). Citation:
// ZenLibraryDownloadsSection.mjs:437 — the queue row Q1565 (own
// line, exact, no range). Pins from probe b240_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::downloads::cancel_download;
use std::cell::RefCell;

struct CancelEnv {
    download: u64,
    cancel_handle: u64,
    remove_handle: u64,
    chained_handle: u64,
}

fn run_can(order: &RefCell<Vec<String>>, env: &CancelEnv) {
    cancel_download(
        env.download,
        |handle| {
            order.borrow_mut().push(format!("cancel:{handle}"));
            env.cancel_handle
        },
        |cancelled| {
            order.borrow_mut().push(format!("catchNoop:{cancelled}"));
        },
        |handle| {
            order.borrow_mut().push(format!("remove:{handle}"));
            env.remove_handle
        },
        |removed| {
            order.borrow_mut().push(format!("catchConsole:{removed}"));
            env.chained_handle
        },
        |chained| {
            order.borrow_mut().push(format!("finally:{chained}"));
        },
    );
}

fn reference_can(order: &RefCell<Vec<String>>, env: &CancelEnv) {
    // Independent test reference for the original body
    // (ZenLibraryDownloadsSection.mjs:437-443): statement 1 —
    // cancel + EMPTY catch; statement 2 — remove + catch +
    // finally (the chain threads the handles).
    order.borrow_mut().push(format!("cancel:{}", env.download));
    order
        .borrow_mut()
        .push(format!("catchNoop:{}", env.cancel_handle));
    order.borrow_mut().push(format!("remove:{}", env.download));
    order
        .borrow_mut()
        .push(format!("catchConsole:{}", env.remove_handle));
    order
        .borrow_mut()
        .push(format!("finally:{}", env.chained_handle));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (handle
    // matrices).
    let cases = [
        CancelEnv {
            download: 9,
            cancel_handle: 100,
            remove_handle: 200,
            chained_handle: 300,
        },
        CancelEnv {
            download: 0,
            cancel_handle: 0,
            remove_handle: 0,
            chained_handle: 0,
        },
        CancelEnv {
            download: u64::MAX,
            cancel_handle: u64::MAX,
            remove_handle: 1,
            chained_handle: u64::MAX,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_can(&port, &env);
        reference_can(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn five_leg_order() {
    // The EXACT leg order: cancel → catchNoop → remove →
    // catchConsole → finally (probe P3 order witness).
    let order = RefCell::new(Vec::new());
    let env = CancelEnv {
        download: 9,
        cancel_handle: 100,
        remove_handle: 200,
        chained_handle: 300,
    };
    run_can(&order, &env);
    assert_eq!(
        *order.borrow(),
        vec![
            "cancel:9".to_string(),
            "catchNoop:100".to_string(),
            "remove:9".to_string(),
            "catchConsole:200".to_string(),
            "finally:300".to_string(),
        ]
    );
}

#[test]
fn cancel_result_to_catch_noop() {
    // The cancel-leg handle flows into the EMPTY catch attach
    // (the fire-and-forget statement 1).
    let order = RefCell::new(Vec::new());
    let env = CancelEnv {
        download: 5,
        cancel_handle: 77,
        remove_handle: 88,
        chained_handle: 99,
    };
    run_can(&order, &env);
    assert_eq!(order.borrow()[1], "catchNoop:77");
}

#[test]
fn chain_threads_to_finally() {
    // The catch-chained handle (the catchConsole RESULT) flows
    // into the finally attach — the statement-2 chain threading.
    let order = RefCell::new(Vec::new());
    let env = CancelEnv {
        download: 5,
        cancel_handle: 77,
        remove_handle: 88,
        chained_handle: 424242,
    };
    run_can(&order, &env);
    assert_eq!(order.borrow()[4], "finally:424242");
}

#[test]
fn statement_two_order_within() {
    // Within statement 2: remove BEFORE catchConsole BEFORE
    // finally (the left-to-right chain evaluation).
    let order = RefCell::new(Vec::new());
    let env = CancelEnv {
        download: 1,
        cancel_handle: 2,
        remove_handle: 3,
        chained_handle: 4,
    };
    run_can(&order, &env);
    let legs = order.borrow();
    let remove_pos = legs.iter().position(|leg| leg.starts_with("remove:"));
    let catch_pos = legs.iter().position(|leg| leg.starts_with("catchConsole:"));
    let finally_pos = legs.iter().position(|leg| leg.starts_with("finally:"));
    assert!(remove_pos.is_some());
    assert!(catch_pos.is_some());
    assert!(finally_pos.is_some());
    assert!(remove_pos < catch_pos);
    assert!(catch_pos < finally_pos);
}

#[test]
fn literal_leg_counts() {
    // The counts: ALWAYS 5 legs (cancel + catchNoop + remove +
    // catchConsole + finally).
    let order = RefCell::new(Vec::new());
    let env = CancelEnv {
        download: 1,
        cancel_handle: 1,
        remove_handle: 1,
        chained_handle: 1,
    };
    run_can(&order, &env);
    assert_eq!(order.borrow().len(), 5);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the chain stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let env = CancelEnv {
            download: i,
            cancel_handle: i.wrapping_add(1),
            remove_handle: i.wrapping_add(2),
            chained_handle: i.wrapping_add(3),
        };
        run_can(&order, &env);
        assert_eq!(order.borrow().len(), 5, "iteration {i}");
        assert_eq!(order.borrow()[0], format!("cancel:{i}"), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through the whole chain.
    let order = RefCell::new(Vec::new());
    let env = CancelEnv {
        download: u64::MAX,
        cancel_handle: u64::MAX,
        remove_handle: u64::MAX,
        chained_handle: u64::MAX,
    };
    run_can(&order, &env);
    assert_eq!(order.borrow()[4], format!("finally:{}", u64::MAX));
}
