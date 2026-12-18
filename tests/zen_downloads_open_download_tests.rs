// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openDownload(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:445`
// (Q1566 — size 6): the !#hasFile guard + the openDownload leg
// with the VERBATIM «tab» options literal. Citation:
// ZenLibraryDownloadsSection.mjs:445 — the queue row Q1566 (own
// line, exact, no range). Pins from probe b240_probe.js P4
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::downloads::open_download;
use std::cell::RefCell;

struct OpenEnv {
    download: u64,
    has_file_result: bool,
}

fn run_opd(order: &RefCell<Vec<String>>, env: &OpenEnv) {
    open_download(
        env.download,
        |handle| {
            order.borrow_mut().push(format!("has:{handle}"));
            env.has_file_result
        },
        |handle, open_where| {
            order
                .borrow_mut()
                .push(format!("open:{handle}:{open_where}"));
        },
    );
}

fn reference_opd(order: &RefCell<Vec<String>>, env: &OpenEnv) {
    // Independent test reference for the original body
    // (ZenLibraryDownloadsSection.mjs:445-450): the guard + the
    // open leg carrying the «tab» literal.
    order.borrow_mut().push(format!("has:{}", env.download));
    if !env.has_file_result {
        return;
    }
    order
        .borrow_mut()
        .push(format!("open:{}:tab", env.download));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (guard
    // matrices).
    let cases = [
        OpenEnv {
            download: 4,
            has_file_result: true,
        },
        OpenEnv {
            download: 4,
            has_file_result: false,
        },
        OpenEnv {
            download: 0,
            has_file_result: false,
        },
        OpenEnv {
            download: u64::MAX,
            has_file_result: true,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_opd(&port, &env);
        reference_opd(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn guard_false_single_leg() {
    // The guard-FALSE arm — the has leg ONLY (the open leg NEVER
    // runs; probe P4 false witness).
    let order = RefCell::new(Vec::new());
    run_opd(
        &order,
        &OpenEnv {
            download: 4,
            has_file_result: false,
        },
    );
    assert_eq!(*order.borrow(), vec!["has:4".to_string()]);
}

#[test]
fn guard_true_two_legs() {
    // The guard-TRUE arm — 2 legs: has → open (probe P4 true
    // witness).
    let order = RefCell::new(Vec::new());
    run_opd(
        &order,
        &OpenEnv {
            download: 4,
            has_file_result: true,
        },
    );
    assert_eq!(
        *order.borrow(),
        vec!["has:4".to_string(), "open:4:tab".to_string()]
    );
}

#[test]
fn tab_literal_verbatim() {
    // The VERBATIM options literal — the port-side «tab» string
    // rides the open leg EXACTLY (the value pin; the key
    // `openWhere` is documented host-side).
    let order = RefCell::new(Vec::new());
    run_opd(
        &order,
        &OpenEnv {
            download: 1,
            has_file_result: true,
        },
    );
    assert_eq!(order.borrow()[1], "open:1:tab");
    assert!(order.borrow()[1].ends_with(":tab"));
}

#[test]
fn open_receives_download_handle() {
    // The open leg receives the download handle VERBATIM (the
    // first argument passthrough).
    let order = RefCell::new(Vec::new());
    run_opd(
        &order,
        &OpenEnv {
            download: u64::MAX,
            has_file_result: true,
        },
    );
    assert_eq!(order.borrow()[1], format!("open:{}:tab", u64::MAX));
}

#[test]
fn literal_leg_counts() {
    // The counts: guard-false 1; guard-true 2.
    let false_case = RefCell::new(Vec::new());
    run_opd(
        &false_case,
        &OpenEnv {
            download: 1,
            has_file_result: false,
        },
    );
    assert_eq!(false_case.borrow().len(), 1);
    let true_case = RefCell::new(Vec::new());
    run_opd(
        &true_case,
        &OpenEnv {
            download: 1,
            has_file_result: true,
        },
    );
    assert_eq!(true_case.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_opd(
            &order,
            &OpenEnv {
                download: i,
                has_file_result: i % 3 != 0,
            },
        );
        let expected = if i % 3 != 0 { 2 } else { 1 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
        if i % 3 != 0 {
            assert_eq!(order.borrow()[1], format!("open:{i}:tab"), "iteration {i}");
        }
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + the literal coexist in the open leg.
    let order = RefCell::new(Vec::new());
    run_opd(
        &order,
        &OpenEnv {
            download: u64::MAX,
            has_file_result: true,
        },
    );
    let legs = order.borrow();
    assert_eq!(legs[1], format!("open:{}:tab", u64::MAX));
}
