// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadAdded(download, { insertBefore } = {})`
// — `src/zen/library/ZenLibraryWidget.sys.mjs:494` (Q1489 — size
// 15): the isFromLittleWindow guard + the insertBefore TRUTHINESS
// gate + the list branch + the loaded gate + the update leg.
// Citation: ZenLibraryWidget.sys.mjs:494 — the queue row Q1489
// (own line, exact, no range). Pins from probe b338_probe.js DA1-DA10
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::widget::{
    is_from_little_window, on_download_added, DownloadAddedState,
};
use std::cell::RefCell;

fn run_added(
    state: DownloadAddedState,
    download: u64,
    insert_before: Option<u64>,
    guard: impl FnOnce(u64) -> bool,
    update: &dyn Fn(),
) -> DownloadAddedState {
    on_download_added(state, download, insert_before, guard, update)
}

fn state_with(list: &[u64], loaded: bool, recent: bool) -> DownloadAddedState {
    DownloadAddedState {
        downloads: list.to_vec(),
        loaded,
        recent_new_download: recent,
    }
}

/// The IN-TEST reference — an independent indexOf/insert model.
fn ref_added(list: &[u64], download: u64, insert_before: Option<u64>) -> Vec<u64> {
    let mut next = list.to_vec();
    let index = match insert_before {
        Some(handle) if handle != 0 => next.iter().position(|&element| element == handle),
        _ => None,
    };
    match index {
        Some(position) => {
            next.insert(position, download);
        }
        None => {
            next.push(download);
        }
    }
    next
}

#[test]
fn unit_main_behavior() {
    // DA2: guard false + no insertBefore -> push at the END;
    // loaded false leaves the flag UNTOUCHED; update exactly once.
    let updates = RefCell::new(0u32);
    let res = run_added(
        state_with(&[1, 2, 3], false, false),
        9,
        None,
        |_| false,
        &|| *updates.borrow_mut() += 1,
    );
    assert_eq!(res.downloads, vec![1, 2, 3, 9]);
    assert_eq!(res.recent_new_download, false);
    assert_eq!(*updates.borrow(), 1);
}

#[test]
fn unit_guard_shortcircuit() {
    // DA1: guard TRUE -> the state UNTOUCHED (all fields) and the
    // update SKIPPED (the early return).
    let updates = RefCell::new(0u32);
    let res = run_added(
        state_with(&[1, 2], true, false),
        9,
        None,
        |_| true,
        &|| *updates.borrow_mut() += 1,
    );
    assert_eq!(res.downloads, vec![1, 2]);
    assert_eq!(res.loaded, true);
    assert_eq!(res.recent_new_download, false);
    assert_eq!(*updates.borrow(), 0);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the insert domain.
    let cases: Vec<(Vec<u64>, u64, Option<u64>)> = vec![
        (vec![], 9, None),
        (vec![1, 2, 3], 9, None),
        (vec![1, 2, 3], 9, Some(2)),
        (vec![1, 2, 3], 9, Some(9)),
        (vec![0, 5], 9, Some(0)),
        (vec![0, 5], 9, Some(5)),
    ];
    for (list, download, insert_before) in cases {
        let expected = ref_added(&list, download, insert_before);
        let res = run_added(
            state_with(&list, false, false),
            download,
            insert_before,
            |_| false,
            &|| {},
        );
        assert_eq!(res.downloads, expected, "case {:?}", (list, download, insert_before));
    }
}

#[test]
fn edge_falsy_zero_insert() {
    // DA3: the 0 handle is FALSY (the JS truthiness) -> the push
    // path even when the list HOLDS a 0 (the B320 DA4 precedent —
    // no indexOf search at all).
    let res = run_added(
        state_with(&[0, 5], false, false),
        9,
        Some(0),
        |_| false,
        &|| {},
    );
    assert_eq!(res.downloads, vec![0, 5, 9]);
}

#[test]
fn edge_insert_found_vs_absent() {
    // DA4/DA5: FOUND index inserts BEFORE that position; the
    // NOT-found sentinel (-1) CONVERGES with the absent case
    // (push at the end).
    let found = run_added(
        state_with(&[1, 2, 3], false, false),
        9,
        Some(2),
        |_| false,
        &|| {},
    );
    assert_eq!(found.downloads, vec![1, 9, 2, 3]);
    let absent = run_added(
        state_with(&[1, 2, 3], false, false),
        9,
        Some(9),
        |_| false,
        &|| {},
    );
    assert_eq!(absent.downloads, vec![1, 2, 3, 9]);
}

#[test]
fn edge_loaded_gate() {
    // DA6/DA7: loaded TRUE writes the flag; loaded FALSE leaves
    // it UNTOUCHED (both a true and a false initial value).
    let written = run_added(
        state_with(&[], true, false),
        9,
        None,
        |_| false,
        &|| {},
    );
    assert_eq!(written.recent_new_download, true);
    let kept_true = run_added(
        state_with(&[], false, true),
        9,
        None,
        |_| false,
        &|| {},
    );
    assert_eq!(kept_true.recent_new_download, true);
    let kept_false = run_added(
        state_with(&[], false, false),
        9,
        None,
        |_| false,
        &|| {},
    );
    assert_eq!(kept_false.recent_new_download, false);
}

#[test]
fn unit_order_legs() {
    // DA8/DA10: the list op FIRST, then the flag write, then the
    // update — the EXACT leg order.
    let log = RefCell::new(Vec::<String>::new());
    run_added(
        state_with(&[], true, false),
        9,
        None,
        |_| false,
        &|| log.borrow_mut().push("update".to_string()),
    );
    // The list/flag legs are not directly observable — the update
    // lands EXACTLY ONCE and AFTER the guard; the flag write is
    // witnessed via the result (edge_loaded_gate).
    assert_eq!(*log.borrow(), vec!["update"]);
    // The guard runs BEFORE everything: guard-true skips it all.
    let log2 = RefCell::new(Vec::<String>::new());
    run_added(
        state_with(&[], true, false),
        9,
        None,
        |_| {
            log2.borrow_mut().push("guard".to_string());
            true
        },
        &|| log2.borrow_mut().push("update".to_string()),
    );
    assert_eq!(*log2.borrow(), vec!["guard"]);
}

#[test]
fn chain_witness_guard_seam() {
    // CHAIN-WITNESS: the host composition — the REAL
    // is_from_little_window (Q1460, same batch) wired as the
    // guard seam: the memo-miss + flag-true path adds to the
    // WeakSet (host log) and the added-handler short-circuits.
    let log = RefCell::new(Vec::<String>::new());
    let guard = |download: u64| {
        is_from_little_window(
            download,
            Some(3),
            &|d| {
                log.borrow_mut().push(format!("has:{d}"));
                false
            },
            &|id| {
                log.borrow_mut().push(format!("get:{id}"));
                Some(30)
            },
            &|ctx| {
                log.borrow_mut().push(format!("chrome:{ctx}"));
                Some(40)
            },
            &|win| {
                log.borrow_mut().push(format!("flag:{win}"));
                true
            },
            &|d| {
                log.borrow_mut().push(format!("add:{d}"));
            },
        )
    };
    let updates = RefCell::new(0u32);
    let res = run_added(
        state_with(&[1], false, false),
        9,
        None,
        guard,
        &|| *updates.borrow_mut() += 1,
    );
    assert_eq!(res.downloads, vec![1], "guard true -> untouched");
    assert_eq!(*updates.borrow(), 0);
    assert_eq!(
        *log.borrow(),
        vec!["has:9", "get:3", "chrome:30", "flag:40", "add:9"]
    );
}