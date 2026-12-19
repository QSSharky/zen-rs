// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#cancelDownload(download)` —
// `src/zen/library/ZenLibraryWidget.sys.mjs:321` (Q1477 — size
// 10): the `!download || download.stopped` guard + the B240
// FIVE-LEG promise chain (the approved QUESTIONS.md #5 default).
// Citation: ZenLibraryWidget.sys.mjs:321 — the queue row Q1477
// (own line, exact, no range). Pins from probe b338_probe.js CD1-CD6
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::cancel_download as section_cancel_download;
use rewritten_rust::zen::library::widget::cancel_download;
use std::cell::RefCell;

fn run_cancel(download: u64, stopped: bool, log: &RefCell<Vec<String>>) {
    cancel_download(
        download,
        stopped,
        |d| {
            log.borrow_mut().push(format!("cancel-call:{d}"));
            51
        },
        |h| {
            log.borrow_mut().push(format!("noop:{h}"));
        },
        |d| {
            log.borrow_mut().push(format!("remove-call:{d}"));
            52
        },
        |h| {
            log.borrow_mut().push(format!("console:{h}"));
            h
        },
        |h| {
            log.borrow_mut().push(format!("refresh:{h}"));
        },
    );
}

/// The IN-TEST reference — the guard-then-five-legs sequence model.
fn ref_cancel(download: u64, stopped: bool) -> Vec<String> {
    if download == 0 || stopped {
        return vec!["guard".to_string()];
    }
    vec![
        "cancel-call:5".to_string(),
        "noop:51".to_string(),
        "remove-call:5".to_string(),
        "console:52".to_string(),
        "refresh:52".to_string(),
    ]
}

#[test]
fn unit_main_behavior() {
    // CD3: truthy download + not stopped -> ALL FIVE legs in order.
    let log = RefCell::new(Vec::<String>::new());
    run_cancel(5, false, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "cancel-call:5",
            "noop:51",
            "remove-call:5",
            "console:52",
            "refresh:52"
        ]
    );
}

#[test]
fn unit_guard_zero() {
    // CD1: the falsy download (the handle 0) -> the guard returns
    // WITHOUT any leg.
    let log = RefCell::new(Vec::<String>::new());
    run_cancel(0, false, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_guard_stopped() {
    // CD2: stopped TRUE -> the guard returns WITHOUT any leg.
    let log = RefCell::new(Vec::<String>::new());
    run_cancel(5, true, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the guard domain.
    let cases = [(5u64, false), (0, false), (5, true), (0, true)];
    for (download, stopped) in cases {
        let expected = ref_cancel(download, stopped);
        let log = RefCell::new(Vec::<String>::new());
        run_cancel(download, stopped, &log);
        // The guard path leaves the log EMPTY (the legs never run);
        // the pass path matches the five-leg reference.
        if download == 0 || stopped {
            assert!(
                log.borrow().is_empty(),
                "guard {:?} {:?}",
                download,
                stopped
            );
        } else {
            assert_eq!(*log.borrow(), expected);
        }
    }
}

#[test]
fn edge_handle_threading() {
    // CD4: the catch-chained handle THREADS — catch-noop receives
    // the cancel result; catch-console and finally receive the
    // remove result (the chain passes it through).
    let log = RefCell::new(Vec::<String>::new());
    run_cancel(5, false, &log);
    let entries = log.borrow();
    assert_eq!(entries[0], "cancel-call:5");
    assert_eq!(entries[1], "noop:51");
    assert_eq!(entries[2], "remove-call:5");
    assert_eq!(entries[3], "console:52");
    assert_eq!(entries[4], "refresh:52");
}

#[test]
fn edge_once_each() {
    // CD5: each leg EXACTLY ONCE per invocation.
    let log = RefCell::new(Vec::<String>::new());
    run_cancel(5, false, &log);
    let entries = log.borrow();
    assert_eq!(entries.len(), 5);
    let mut sorted: Vec<String> = entries.clone();
    sorted.sort();
    let before = sorted.len();
    sorted.dedup();
    assert_eq!(sorted.len(), before, "no leg repeats");
}

#[test]
fn edge_guard_regardless_stopped() {
    // CD6: the guard outcome does NOT depend on `stopped` when the
    // download is falsy (the eager-param quirk: the JS short-circuit
    // never reads .stopped; the port's answer is the same either way).
    let log1 = RefCell::new(Vec::<String>::new());
    let log2 = RefCell::new(Vec::<String>::new());
    run_cancel(0, true, &log1);
    run_cancel(0, false, &log2);
    assert!(log1.borrow().is_empty());
    assert!(log2.borrow().is_empty());
}

#[test]
fn family_contrast_section_twin() {
    // The section-side twin (Q1565 — downloads.rs, full module
    // path): NO guard — the legs run even for the falsy download.
    // The DIFFERENTIAL: the widget guard (CD1) vs the section
    // run-through — the family contrast witness.
    let widget_log = RefCell::new(Vec::<String>::new());
    run_cancel(0, false, &widget_log);
    assert!(widget_log.borrow().is_empty(), "widget: guard skips");

    let section_log = RefCell::new(Vec::<String>::new());
    section_cancel_download(
        0,
        |d| {
            section_log.borrow_mut().push(format!("s-cancel:{d}"));
            51
        },
        |h| {
            section_log.borrow_mut().push(format!("s-noop:{h}"));
        },
        |d| {
            section_log.borrow_mut().push(format!("s-remove:{d}"));
            52
        },
        |h| {
            section_log.borrow_mut().push(format!("s-console:{h}"));
            h
        },
        |h| {
            section_log.borrow_mut().push(format!("s-refresh:{h}"));
        },
    );
    assert_eq!(
        *section_log.borrow(),
        vec![
            "s-cancel:0",
            "s-noop:51",
            "s-remove:0",
            "s-console:52",
            "s-refresh:52"
        ],
        "section: NO guard — legs run"
    );
}
