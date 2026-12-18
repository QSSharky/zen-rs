// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#deleteDownloadFile(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:473`
// (Q1569 — size 6): the deleteDownloadFiles leg (the ambient flag
// rides as a PLAIN value) + the catch attach. Citation:
// ZenLibraryDownloadsSection.mjs:473 — the queue row Q1569 (own
// line, exact, no range). Pins from probe b240_probe.js P5
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::downloads::delete_download_file;
use std::cell::RefCell;

struct DelEnv {
    download: u64,
    flag: bool,
    pending_handle: u64,
}

fn run_del(order: &RefCell<Vec<String>>, env: &DelEnv) {
    delete_download_file(
        env.download,
        env.flag,
        |handle, flag| {
            order.borrow_mut().push(format!("delete:{handle}:{flag}"));
            env.pending_handle
        },
        |pending| {
            order.borrow_mut().push(format!("catch:{pending}"));
        },
    );
}

fn reference_del(order: &RefCell<Vec<String>>, env: &DelEnv) {
    // Independent test reference for the original body
    // (ZenLibraryDownloadsSection.mjs:473-478): the delete leg
    // carrying (download, flag) + the catch attach.
    order
        .borrow_mut()
        .push(format!("delete:{}:{}", env.download, env.flag));
    order
        .borrow_mut()
        .push(format!("catch:{}", env.pending_handle));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (flag +
    // handle matrices).
    let cases = [
        DelEnv {
            download: 11,
            flag: true,
            pending_handle: 55,
        },
        DelEnv {
            download: 11,
            flag: false,
            pending_handle: 55,
        },
        DelEnv {
            download: 0,
            flag: false,
            pending_handle: 0,
        },
        DelEnv {
            download: u64::MAX,
            flag: true,
            pending_handle: u64::MAX,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_del(&port, &env);
        reference_del(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn two_leg_order() {
    // The EXACT leg order: delete → catch (probe P5 order
    // witness).
    let order = RefCell::new(Vec::new());
    run_del(
        &order,
        &DelEnv {
            download: 11,
            flag: true,
            pending_handle: 55,
        },
    );
    assert_eq!(
        *order.borrow(),
        vec!["delete:11:true".to_string(), "catch:55".to_string()]
    );
}

#[test]
fn flag_true_flow() {
    // The flag TRUE rides the delete leg verbatim (the ambient
    // clearHistoryOnDelete as a PLAIN value).
    let order = RefCell::new(Vec::new());
    run_del(
        &order,
        &DelEnv {
            download: 3,
            flag: true,
            pending_handle: 7,
        },
    );
    assert_eq!(order.borrow()[0], "delete:3:true");
}

#[test]
fn flag_false_flow() {
    // The flag FALSE rides the delete leg verbatim too (the
    // value flows both ways — probe P5 flag-false witness).
    let order = RefCell::new(Vec::new());
    run_del(
        &order,
        &DelEnv {
            download: 3,
            flag: false,
            pending_handle: 7,
        },
    );
    assert_eq!(order.borrow()[0], "delete:3:false");
}

#[test]
fn delete_result_to_catch() {
    // The delete-leg pending handle flows into the catch attach
    // (the statement chain threading).
    let order = RefCell::new(Vec::new());
    run_del(
        &order,
        &DelEnv {
            download: 5,
            flag: true,
            pending_handle: 424242,
        },
    );
    assert_eq!(order.borrow()[1], "catch:424242");
}

#[test]
fn literal_leg_counts() {
    // The counts: ALWAYS 2 legs (delete + catch) — the flag is a
    // VALUE, NOT a leg (the serialize_tab plain-read precedent).
    let order = RefCell::new(Vec::new());
    run_del(
        &order,
        &DelEnv {
            download: 1,
            flag: true,
            pending_handle: 1,
        },
    );
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the chain stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_del(
            &order,
            &DelEnv {
                download: i,
                flag: i % 3 == 0,
                pending_handle: i.wrapping_add(9),
            },
        );
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        assert_eq!(
            order.borrow()[0],
            format!("delete:{}:{}", i, i % 3 == 0),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + flag flow verbatim through the chain.
    let order = RefCell::new(Vec::new());
    run_del(
        &order,
        &DelEnv {
            download: u64::MAX,
            flag: true,
            pending_handle: u64::MAX,
        },
    );
    let legs = order.borrow();
    assert_eq!(legs[0], format!("delete:{}:true", u64::MAX));
    assert_eq!(legs[1], format!("catch:{}", u64::MAX));
}
