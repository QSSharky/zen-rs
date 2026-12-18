// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#showInFolder(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:395`
// (Q1561 — size 6): the !#hasFile guard + the file/show legs.
// Citation: ZenLibraryDownloadsSection.mjs:395 — the queue row
// Q1561 (own line, exact, no range). Pins from probe
// b240_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::sections::downloads::show_in_folder;
use std::cell::RefCell;

struct SifEnv {
    download: u64,
    has_file_result: bool,
    file_result: u64,
}

fn run_sif(order: &RefCell<Vec<String>>, env: &SifEnv) {
    show_in_folder(
        env.download,
        |handle| {
            order.borrow_mut().push(format!("has:{handle}"));
            env.has_file_result
        },
        |handle| {
            order.borrow_mut().push(format!("file:{handle}"));
            env.file_result
        },
        |path| {
            order.borrow_mut().push(format!("show:{path}"));
        },
    );
}

fn reference_sif(order: &RefCell<Vec<String>>, env: &SifEnv) {
    // Independent test reference for the original body
    // (ZenLibraryDownloadsSection.mjs:395-400): the guard + the
    // file-then-show legs (the argument evaluates first).
    order.borrow_mut().push(format!("has:{}", env.download));
    if !env.has_file_result {
        return;
    }
    order.borrow_mut().push(format!("file:{}", env.download));
    order.borrow_mut().push(format!("show:{}", env.file_result));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (guard
    // matrices).
    let cases = [
        SifEnv {
            download: 7,
            has_file_result: true,
            file_result: 500,
        },
        SifEnv {
            download: 7,
            has_file_result: false,
            file_result: 500,
        },
        SifEnv {
            download: 0,
            has_file_result: false,
            file_result: 0,
        },
        SifEnv {
            download: 1,
            has_file_result: true,
            file_result: 0,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_sif(&port, &env);
        reference_sif(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn guard_false_single_leg() {
    // The guard-FALSE arm — the has leg ONLY (the file/show legs
    // NEVER run; probe P1 false witness).
    let order = RefCell::new(Vec::new());
    run_sif(
        &order,
        &SifEnv {
            download: 7,
            has_file_result: false,
            file_result: 500,
        },
    );
    assert_eq!(*order.borrow(), vec!["has:7".to_string()]);
}

#[test]
fn guard_true_leg_order() {
    // The guard-TRUE arm — 3 legs in the EXACT order: has →
    // file → show (the file argument evaluates FIRST; probe P1
    // true witness).
    let order = RefCell::new(Vec::new());
    run_sif(
        &order,
        &SifEnv {
            download: 7,
            has_file_result: true,
            file_result: 500,
        },
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "has:7".to_string(),
            "file:7".to_string(),
            "show:500".to_string(),
        ]
    );
}

#[test]
fn file_path_flows_to_show() {
    // The file-leg path handle flows VERBATIM into the show leg
    // (the argument passthrough).
    let order = RefCell::new(Vec::new());
    run_sif(
        &order,
        &SifEnv {
            download: 3,
            has_file_result: true,
            file_result: 999,
        },
    );
    assert_eq!(order.borrow()[2], "show:999");
}

#[test]
fn in_family_seam_wiring() {
    // The has_file seam receives the download handle (the
    // in-family Q1546/Q1547 delegation rides the seam — the
    // B233/B238 convention).
    let order = RefCell::new(Vec::new());
    run_sif(
        &order,
        &SifEnv {
            download: u64::MAX,
            has_file_result: true,
            file_result: 1,
        },
    );
    assert_eq!(order.borrow()[0], format!("has:{}", u64::MAX));
    assert_eq!(order.borrow()[1], format!("file:{}", u64::MAX));
}

#[test]
fn literal_leg_counts() {
    // The counts: guard-false 1; guard-true 3.
    let false_case = RefCell::new(Vec::new());
    run_sif(
        &false_case,
        &SifEnv {
            download: 1,
            has_file_result: false,
            file_result: 1,
        },
    );
    assert_eq!(false_case.borrow().len(), 1);
    let true_case = RefCell::new(Vec::new());
    run_sif(
        &true_case,
        &SifEnv {
            download: 1,
            has_file_result: true,
            file_result: 1,
        },
    );
    assert_eq!(true_case.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_sif(
            &order,
            &SifEnv {
                download: i,
                has_file_result: i % 2 == 0,
                file_result: i,
            },
        );
        let expected = if i % 2 == 0 { 3 } else { 1 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through the legs.
    let order = RefCell::new(Vec::new());
    run_sif(
        &order,
        &SifEnv {
            download: u64::MAX,
            has_file_result: true,
            file_result: u64::MAX,
        },
    );
    assert_eq!(order.borrow()[2], format!("show:{}", u64::MAX));
}
