// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#propagateWorkspaceData()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1556` (Q2706 — the
// propagation half of the B218 pair; the sibling
// `_invalidateBookmarkContainers` (Q2752, :2828) is covered by
// zen_spaces_manager_invalidate_bookmark_containers_tests.rs). The
// name is UNIQUE on the original side — the name-match confirms the
// row. Citations: ZenSpaceManager.mjs:1556 — the queue row Q2706
// (own line, exact, no range). Pins from probe b218_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 11 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::{propagate_workspace_data, Workspace};

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

// D1: guard !hasInitialized -> ранний выход (ноль dispatch и
// ноль propagate — :1557-1559).
#[test]
fn d1_not_initialized_early_return() {
    let calls = std::cell::Cell::new(0u32);
    propagate_workspace_data(
        false,
        false,
        None,
        &[ws("cache")],
        |_, _| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 0);
}

// D2: guard privateWindowOrDisabled -> ранний выход (:1557-1559).
#[test]
fn d2_private_window_early_return() {
    let calls = std::cell::Cell::new(0u32);
    propagate_workspace_data(
        true,
        true,
        None,
        &[ws("cache")],
        |_, _| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 0);
}

// D3: оба guard ложны -> РОВНО ОДИН dispatch + ОДИН propagate
// (:1560-1565).
#[test]
fn d3_one_dispatch_one_propagate() {
    let calls = std::cell::Cell::new(0u32);
    propagate_workspace_data(
        true,
        false,
        None,
        &[ws("cache")],
        |_, _| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

// D4: имя события «ZenWorkspaceDataChanged» VERBATIM (:1560).
#[test]
fn d4_event_name_verbatim() {
    let names = std::cell::RefCell::new(Vec::<String>::new());
    propagate_workspace_data(
        true,
        false,
        None,
        &[],
        |n, _| names.borrow_mut().push(n.to_string()),
        |_| {},
    );
    assert_eq!(*names.borrow(), ["ZenWorkspaceDataChanged"]);
}

// D5: bubbles === true VERBATIM (:1561 — жёстко, не параметр).
#[test]
fn d5_bubbles_true_verbatim() {
    let bubbles = std::cell::RefCell::new(Vec::<bool>::new());
    propagate_workspace_data(
        true,
        false,
        None,
        &[],
        |_, b| bubbles.borrow_mut().push(b),
        |_| {},
    );
    assert_eq!(*bubbles.borrow(), [true]);
}

// D6: aSpaceData NULL -> cache (:1564 — ?? fallback).
#[test]
fn d6_null_falls_back_to_cache() {
    let passed = std::cell::RefCell::new(Vec::<String>::new());
    propagate_workspace_data(
        true,
        false,
        None,
        &[ws("cache1"), ws("cache2")],
        |_, _| {},
        |arr| {
            passed.borrow_mut().push(
                arr.iter()
                    .map(|w| w.uuid.clone())
                    .collect::<Vec<_>>()
                    .join("+"),
            );
        },
    );
    assert_eq!(*passed.borrow(), ["cache1+cache2"]);
}

// D7: Some(data) -> data (:1564); Some(EMPTY) -> EMPTY БЕЗ
// fallback (?? — не ||).
#[test]
fn d7_data_and_empty_passthrough() {
    let passed = std::cell::RefCell::new(Vec::<String>::new());
    propagate_workspace_data(
        true,
        false,
        Some(&[ws("data1")]),
        &[ws("cache")],
        |_, _| {},
        |arr| {
            passed.borrow_mut().push(
                arr.iter()
                    .map(|w| w.uuid.clone())
                    .collect::<Vec<_>>()
                    .join("+"),
            );
        },
    );
    assert_eq!(*passed.borrow(), ["data1"]);
    let passed2 = std::cell::RefCell::new(Vec::<usize>::new());
    propagate_workspace_data(
        true,
        false,
        Some(&[]),
        &[ws("cache")],
        |_, _| {},
        |arr| passed2.borrow_mut().push(arr.len()),
    );
    assert_eq!(*passed2.borrow(), [0usize]);
}

// D8: PURE — два прогона идентичны (полная последовательность ног).
#[test]
fn d8_pure_two_runs() {
    let r1 = std::cell::RefCell::new(Vec::<String>::new());
    let r2 = std::cell::RefCell::new(Vec::<String>::new());
    let run = |sink: &std::cell::RefCell<Vec<String>>| {
        propagate_workspace_data(
            true,
            false,
            None,
            &[ws("c")],
            |n, b| sink.borrow_mut().push(format!("{n}:{b}")),
            |arr| sink.borrow_mut().push(format!("p:{}", arr.len())),
        );
    };
    run(&r1);
    run(&r2);
    assert_eq!(*r1.borrow(), *r2.borrow());
}
