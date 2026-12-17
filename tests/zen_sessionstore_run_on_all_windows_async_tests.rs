// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #runOnAllWindowsAsync
// (aWindow, aCallback)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs:374`
// (Q2105 — size 7): the identity-skip + closing-skip loop with
// the short-circuit. Citation: ZenWindowSync.sys.mjs:374 — the
// queue row Q2105 (own line, exact, no range). Pins from probe
// b195_probe.js P5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::sessionstore::run_on_all_windows_async;
use std::cell::Cell;
use std::cell::RefCell;

/// The IN-TEST reference — an independent filter+visit model.
fn ref_run(windows: &[u64], a_window: u64, closing: &[u64], visited: &mut Vec<u64>) {
    for &w in windows {
        if w != a_window && !closing.contains(&w) {
            visited.push(w);
        }
    }
}

#[test]
fn unit_identity_skip() {
    // P5: the aWindow entry is SKIPPED (identity leg).
    let visited = RefCell::new(Vec::<u64>::new());
    run_on_all_windows_async(
        &[1, 2, 3],
        &2,
        |_| false,
        |w| {
            visited.replace({
                let mut v = visited.take();
                v.push(*w);
                v
            });
        },
    );
    assert_eq!(*visited.borrow(), vec![1, 3]);
}

#[test]
fn unit_closing_skip() {
    // P5: the closing window is SKIPPED (the `!_zenClosingWindow`
    // leg).
    let visited = RefCell::new(Vec::<u64>::new());
    run_on_all_windows_async(
        &[1, 2, 3],
        &9,
        |w| *w == 2,
        |w| {
            visited.replace({
                let mut v = visited.take();
                v.push(*w);
                v
            });
        },
    );
    assert_eq!(*visited.borrow(), vec![1, 3]);
}

#[test]
fn unit_short_circuit_identity_never_reads_closing() {
    // P5: the identity leg SHORT-CIRCUITS — the aWindow entry
    // NEVER reaches the closing read (the read count).
    let reads = Cell::new(0);
    run_on_all_windows_async(
        &[1, 2, 3],
        &2,
        |_| {
            reads.set(reads.get() + 1);
            false
        },
        |_| {},
    );
    assert_eq!(reads.get(), 2); // only windows 1 and 3
}

#[test]
fn unit_absent_a_window_visits_all() {
    // P5: an aWindow absent from the list — every window visits.
    let visited = RefCell::new(Vec::<u64>::new());
    run_on_all_windows_async(
        &[5, 6],
        &99,
        |_| false,
        |w| {
            visited.replace({
                let mut v = visited.take();
                v.push(*w);
                v
            });
        },
    );
    assert_eq!(*visited.borrow(), vec![5, 6]);
}

#[test]
fn unit_empty_zero_calls() {
    // P5: the empty list — ZERO reads, ZERO visits.
    let reads = Cell::new(0);
    let visits = Cell::new(0);
    run_on_all_windows_async(
        &[],
        &1,
        |_| {
            reads.set(reads.get() + 1);
            false
        },
        |_| {
            visits.set(visits.get() + 1);
        },
    );
    assert_eq!(reads.get(), 0);
    assert_eq!(visits.get(), 0);
}

#[test]
fn unit_reference_equivalence() {
    // The port's visit sequence equals the IN-TEST reference's.
    for (windows, a_window, closing) in [
        (vec![1u64, 2, 3], 2u64, vec![3u64]),
        (vec![], 1u64, vec![]),
        (vec![7u64], 8u64, vec![7u64]),
        (vec![1u64, 1], 1u64, vec![]),
    ] {
        let mut port = Vec::new();
        run_on_all_windows_async(
            &windows,
            &a_window,
            |w| closing.contains(w),
            |w| {
                port.push(*w);
            },
        );
        let mut reference = Vec::new();
        ref_run(&windows, a_window, &closing, &mut reference);
        assert_eq!(port, reference);
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the visit count is exact every round
    // (the port holds no state).
    let visits = Cell::new(0);
    for i in 0..1000 {
        run_on_all_windows_async(
            &[i, i + 1],
            &i,
            |_| i % 3 == 0,
            |_| {
                visits.set(visits.get() + 1);
            },
        );
        // per round: window i skipped (identity); window i+1
        // visited unless closing (i % 3 == 0).
    }
    // expected: sum over i of !(i % 3 == 0) for i in 0..1000:
    let expected: usize = (0..1000).filter(|i| i % 3 != 0).count();
    assert_eq!(visits.get(), expected);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the window handles to the
    // injected seams — no ambient BrowserWindowTracker access at
    // this position (the generator is host-side). The handles are
    // inert data.
    let visited = RefCell::new(Vec::<u64>::new());
    run_on_all_windows_async(
        &[u64::MAX],
        &0,
        |_| false,
        |w| {
            visited.replace(vec![*w]);
        },
    );
    assert_eq!(*visited.borrow(), vec![u64::MAX]);
}
