// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#syncItemForAllWindows(aItem,
// flags = 0)` — `src/zen/sessionstore/ZenWindowSync.sys.mjs:762`
// (Q2118 — size 11): the run-seam with aWindow = the item window
// (identity skip host-side) + the per-window item/sync legs.
// Citation: ZenWindowSync.sys.mjs:762 — the queue row Q2118
// (own line, exact, no range). Pins from probe b238_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::sessionstore::sync_item_for_all_windows;
use std::cell::RefCell;

struct ItemEnv {
    item: u64,
    item_window: u64,
    item_id: u64,
    flags: u64,
    windows: Vec<u64>,
    targets: Vec<(u64, Option<u64>)>,
}

fn run_sia(order: &RefCell<Vec<String>>, env: &ItemEnv) {
    sync_item_for_all_windows(
        env.item,
        env.item_window,
        env.item_id,
        env.flags,
        |excluded, callback| {
            order.borrow_mut().push(format!("run:{excluded}"));
            // The host wiring mirrors the Q2104 identity filter:
            // the excluded window (the item's own) NEVER visits.
            for &window in &env.windows {
                if window != excluded {
                    callback(window);
                }
            }
        },
        |window, item_id| {
            order.borrow_mut().push(format!("item:{window}:{item_id}"));
            env.targets
                .iter()
                .find(|(target, _)| *target == window)
                .map(|(_, found)| *found)
                .unwrap_or(None)
        },
        |item, target, window, flags| {
            order.borrow_mut().push(format!(
                "sync:{item}:{}:{window}:{flags}",
                match target {
                    Some(target) => target.to_string(),
                    None => "null".to_string(),
                },
            ));
        },
    );
}

fn reference_sia(order: &RefCell<Vec<String>>, env: &ItemEnv) {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:762-772): the run leg + the per-
    // window item/sync legs (the identity window excluded).
    order.borrow_mut().push(format!("run:{}", env.item_window));
    for &window in &env.windows {
        if window != env.item_window {
            order
                .borrow_mut()
                .push(format!("item:{window}:{}", env.item_id));
            let target = env
                .targets
                .iter()
                .find(|(target, _)| *target == window)
                .map(|(_, found)| *found)
                .unwrap_or(None);
            order.borrow_mut().push(format!(
                "sync:{}:{}:{window}:{}",
                env.item,
                match target {
                    Some(target) => target.to_string(),
                    None => "null".to_string(),
                },
                env.flags,
            ));
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (multi-window /
    // identity-only / null-target matrices).
    let cases = [
        ItemEnv {
            item: 1,
            item_window: 6,
            item_id: 42,
            flags: 3,
            windows: vec![5, 6, 7],
            targets: vec![(5, Some(500)), (7, None)],
        },
        ItemEnv {
            item: 2,
            item_window: 1,
            item_id: 43,
            flags: 0,
            windows: vec![1],
            targets: vec![],
        },
        ItemEnv {
            item: 3,
            item_window: 9,
            item_id: 44,
            flags: 1,
            windows: vec![],
            targets: vec![],
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_sia(&port, &env);
        reference_sia(&reference, &env);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn run_leg_carries_window() {
    // The run seam records the EXCLUDED window (the item's own —
    // aWindow; probe P3 run-first witness).
    let order = RefCell::new(Vec::new());
    run_sia(
        &order,
        &ItemEnv {
            item: 1,
            item_window: 6,
            item_id: 42,
            flags: 3,
            windows: vec![5, 6, 7],
            targets: vec![],
        },
    );
    assert_eq!(order.borrow()[0], "run:6");
}

#[test]
fn identity_skip() {
    // The item's own window NEVER visits (the identity leg —
    // host-side filter; probe P3 identity-skip witness).
    let order = RefCell::new(Vec::new());
    run_sia(
        &order,
        &ItemEnv {
            item: 1,
            item_window: 6,
            item_id: 42,
            flags: 3,
            windows: vec![5, 6, 7],
            targets: vec![(6, Some(999))],
        },
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 5); // run + 2×(item+sync)
    for leg in legs.iter() {
        assert!(!leg.contains(":6:"));
    }
    assert!(legs.iter().any(|leg| leg.starts_with("item:5:")));
    assert!(legs.iter().any(|leg| leg.starts_with("item:7:")));
}

#[test]
fn per_window_leg_order() {
    // The item leg fires BEFORE the sync leg per window (the JS
    // left-to-right argument evaluation; probe P3 item5/sync5
    // witnesses).
    let order = RefCell::new(Vec::new());
    run_sia(
        &order,
        &ItemEnv {
            item: 1,
            item_window: 0,
            item_id: 42,
            flags: 3,
            windows: vec![5],
            targets: vec![(5, Some(500))],
        },
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "run:0".to_string(),
            "item:5:42".to_string(),
            "sync:1:500:5:3".to_string(),
        ]
    );
}

#[test]
fn null_target_flow() {
    // The absent target (getItemFromWindow null) flows into the
    // sync leg as «null» — NO port-side guard (the Q2114 guard
    // handles it; probe P3 sync7-null witness).
    let order = RefCell::new(Vec::new());
    run_sia(
        &order,
        &ItemEnv {
            item: 1,
            item_window: 0,
            item_id: 42,
            flags: 3,
            windows: vec![7],
            targets: vec![],
        },
    );
    assert_eq!(order.borrow()[2], "sync:1:null:7:3");
}

#[test]
fn flags_flow_verbatim() {
    // The flags ride verbatim into every sync leg (u64::MAX).
    let order = RefCell::new(Vec::new());
    run_sia(
        &order,
        &ItemEnv {
            item: 1,
            item_window: 0,
            item_id: 2,
            flags: u64::MAX,
            windows: vec![5],
            targets: vec![],
        },
    );
    assert_eq!(order.borrow()[2], format!("sync:1:null:5:{}", u64::MAX));
}

#[test]
fn literal_leg_counts() {
    // The counts: 1 (run) + 2 per visiting window.
    let full = RefCell::new(Vec::new());
    run_sia(
        &full,
        &ItemEnv {
            item: 1,
            item_window: 0,
            item_id: 2,
            flags: 0,
            windows: vec![5, 6, 7],
            targets: vec![],
        },
    );
    assert_eq!(full.borrow().len(), 7); // run + 3×2
    let empty = RefCell::new(Vec::new());
    run_sia(
        &empty,
        &ItemEnv {
            item: 1,
            item_window: 0,
            item_id: 2,
            flags: 0,
            windows: vec![],
            targets: vec![],
        },
    );
    assert_eq!(empty.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_sia(
            &order,
            &ItemEnv {
                item: i,
                item_window: i + 5,
                item_id: i + 2,
                flags: i,
                windows: vec![i, i + 1],
                targets: vec![],
            },
        );
        // windows [i, i+1]; itemWindow i+5 → both visit → 1 + 2×2.
        assert_eq!(order.borrow().len(), 5, "iteration {i}");
        assert_eq!(order.borrow()[0], format!("run:{}", i + 5), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through every leg.
    let order = RefCell::new(Vec::new());
    run_sia(
        &order,
        &ItemEnv {
            item: u64::MAX,
            item_window: u64::MAX,
            item_id: u64::MAX,
            flags: u64::MAX,
            windows: vec![u64::MAX - 1],
            targets: vec![],
        },
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[1], format!("item:{}:{}", u64::MAX - 1, u64::MAX));
    assert_eq!(
        legs[2],
        format!("sync:{}:null:{}:{}", u64::MAX, u64::MAX - 1, u64::MAX)
    );
}
