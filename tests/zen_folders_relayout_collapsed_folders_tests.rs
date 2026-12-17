// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `relayoutCollapsedFolders()` —
// `src/zen/folders/ZenFolders.mjs:515` (Q1134 — size 16): the
// collapsed-relayout sweeper (filter zen && collapsed → sort
// DEEPEST FIRST via the Q1135 depth closure → enqueue per folder
// in sorted order). Pins from probe b147_probe.js P3–P5 (Node v24
// host-language reimplementation; NOT original-code runs). The
// SORT-COMPARATOR CALL ORDER is NOT pinned (the B145 sort lesson —
// Rust's sort_by calls it in insertion order; the FINAL order is
// the contract). Citation: ZenFolders.mjs:515 — the queue row
// Q1134 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::relayout_collapsed_folders;

/// The scenario — the group facts + the depth chain table.
#[derive(Debug)]
struct Scen {
    groups: Vec<u64>,
    zen: Vec<u64>,
    collapsed: Vec<u64>,
    group_of: Vec<(u64, Option<u64>)>,
    chain_zen: Vec<u64>, // the ancestors' zen facts for depth
}

fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) {
    relayout_collapsed_folders(
        &s.groups,
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("zen:{g}"));
                s.zen.contains(&g) || s.chain_zen.contains(&g)
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("col:{g}"));
                s.collapsed.contains(&g)
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("dgroup:{g}"));
                s.group_of
                    .iter()
                    .find(|(x, _)| *x == g)
                    .and_then(|(_, v)| *v)
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("enqueue:{g}"));
            }
        },
    );
}

/// Independent reference — the insertion sort (a STABLE algorithm
/// genuinely different from Rust's sort_by) over the depth KEY.
fn reference(s: &Scen) -> Vec<String> {
    // The depth of a group (the chain counter model).
    let depth_of = |g: u64| -> u32 {
        let mut level = 0;
        let mut owner = s
            .group_of
            .iter()
            .find(|(x, _)| *x == g)
            .and_then(|(_, v)| *v);
        while let Some(o) = owner {
            if !s.chain_zen.contains(&o) {
                break;
            }
            level += 1;
            owner = s
                .group_of
                .iter()
                .find(|(x, _)| *x == o)
                .and_then(|(_, v)| *v);
        }
        level
    };
    // Pass 1: the filter (zen && collapsed, && order — the SAME
    // fact resolution as the port's seam: zen ∪ chain_zen).
    let mut kept: Vec<u64> = vec![];
    for &g in &s.groups {
        if (s.zen.contains(&g) || s.chain_zen.contains(&g)) && s.collapsed.contains(&g) {
            kept.push(g);
        }
    }
    // Pass 2: the insertion sort (descending depth, STABLE).
    let mut sorted: Vec<u64> = vec![];
    for item in kept {
        let mut pos = sorted.len();
        for (i, cur) in sorted.iter().enumerate() {
            if depth_of(item) > depth_of(*cur) {
                pos = i;
                break;
            }
        }
        sorted.insert(pos, item);
    }
    sorted.iter().map(|g| format!("enqueue:{g}")).collect()
}

#[test]
fn unit_filter_keeps_zen_collapsed() {
    // P3a: only zen AND collapsed survives.
    let s = Scen {
        groups: vec![1, 2, 3, 4],
        zen: vec![1, 2],
        collapsed: vec![1, 3],
        group_of: vec![],
        chain_zen: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    // Only group 1 enqueued (2: not collapsed; 3: not zen; 4: neither).
    let enq: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("enqueue"))
        .cloned()
        .collect();
    assert_eq!(enq, vec!["enqueue:1".to_string()]);
}

#[test]
fn unit_filter_read_order_shortcircuit() {
    // P3b: the && SHORT-CIRCUITS — the collapsed read fires ONLY
    // for zen groups (the non-zen groups: zen read, NO col read).
    let s = Scen {
        groups: vec![1, 2, 3],
        zen: vec![1, 2],
        collapsed: vec![1],
        group_of: vec![],
        chain_zen: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| !e.starts_with("enqueue"))
        .cloned()
        .collect();
    // zen:1, col:1, zen:2, col:2, zen:3 — NO col:3 (the enqueue
    // entry is filtered out — this pin is about the FILTER reads).
    assert_eq!(
        rec,
        vec![
            "zen:1".to_string(),
            "col:1".to_string(),
            "zen:2".to_string(),
            "col:2".to_string(),
            "zen:3".to_string()
        ]
    );
}

#[test]
fn unit_sort_deepest_first() {
    // P4: the deepest group enqueues FIRST (the :523 comment —
    // «a parent measures its children already collapsed»).
    // Depths: 30 → 2 (chain), 20 → 1, 10 → 0.
    let s = Scen {
        groups: vec![10, 20, 30],
        zen: vec![10, 20, 30],
        collapsed: vec![10, 20, 30],
        group_of: vec![(20, Some(30)), (30, Some(40))],
        chain_zen: vec![30], // 40 NOT zen → 30's depth stops at 1
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let enq: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("enqueue"))
        .cloned()
        .collect();
    // Depths: 20 → chain 30 (zen) → 40 (NOT zen): depth(20) = 1.
    // 30 → owner 40 (not zen immediately): depth(30) = 0.
    // 10 → no group: depth(10) = 0. Deepest first: 20, then the
    // TIE 10/30 in INPUT order (stable).
    assert_eq!(enq, vec!["enqueue:20", "enqueue:10", "enqueue:30"]);
}

#[test]
fn unit_sort_stable_ties() {
    // P4: equal depths — the STABLE sort keeps the INPUT order.
    let s = Scen {
        groups: vec![5, 6, 7],
        zen: vec![5, 6, 7],
        collapsed: vec![5, 6, 7],
        group_of: vec![], // all depth 0 — the full tie
        chain_zen: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let enq: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("enqueue"))
        .cloned()
        .collect();
    assert_eq!(enq, vec!["enqueue:5", "enqueue:6", "enqueue:7"]);
}

#[test]
fn unit_enqueue_sorted_order() {
    // P5: the enqueue sequence IS the sorted order (deepest
    // first), one call per kept folder.
    let s = Scen {
        groups: vec![1, 2, 3, 4],
        zen: vec![1, 2, 3, 4],
        collapsed: vec![1, 2, 3, 4],
        group_of: vec![(2, Some(9)), (3, Some(9)), (9, Some(10))],
        chain_zen: vec![9], // 2 → 9 (zen) → 10 (not): depth 1; 3 same
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let enq: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("enqueue"))
        .cloned()
        .collect();
    // 2/3 depth 1 (tie — input order), 1/4 depth 0 (tie — input).
    assert_eq!(
        enq,
        vec!["enqueue:2", "enqueue:3", "enqueue:1", "enqueue:4"]
    );
}

#[test]
fn unit_empty_input_zero_calls() {
    // No groups — ZERO seam calls of any kind.
    let s = Scen {
        groups: vec![],
        zen: vec![1],
        collapsed: vec![1],
        group_of: vec![],
        chain_zen: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix against the insertion-sort reference
    // (a genuinely different algorithm — the final orders must
    // coincide).
    let scenarios = vec![
        Scen {
            groups: vec![],
            zen: vec![],
            collapsed: vec![],
            group_of: vec![],
            chain_zen: vec![],
        },
        Scen {
            groups: vec![1, 2, 3, 4, 5],
            zen: vec![1, 2, 3],
            collapsed: vec![2, 3, 4],
            group_of: vec![(2, Some(6)), (6, Some(7)), (3, Some(6))],
            chain_zen: vec![6],
        },
        Scen {
            groups: vec![8, 9],
            zen: vec![8, 9],
            collapsed: vec![8, 9],
            group_of: vec![(8, Some(9)), (9, None)],
            chain_zen: vec![9],
        },
    ];
    for (i, s) in scenarios.iter().enumerate() {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(s, &log);
        let got: Vec<String> = log
            .borrow()
            .iter()
            .filter(|e| e.starts_with("enqueue"))
            .cloned()
            .collect();
        assert_eq!(got, reference(s), "scenario {i}: {s:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 runs — the identical enqueue sequence each time.
    let s = Scen {
        groups: vec![1, 2, 3],
        zen: vec![1, 2, 3],
        collapsed: vec![1, 2, 3],
        group_of: vec![(2, Some(6)), (6, Some(7))],
        chain_zen: vec![6],
    };
    let want = reference(&s);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        let got: Vec<String> = log
            .borrow()
            .iter()
            .filter(|e| e.starts_with("enqueue"))
            .cloned()
            .collect();
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX chain travels verbatim
    // through the depth computation and the enqueue order.
    let s = Scen {
        groups: vec![u64::MAX],
        zen: vec![u64::MAX],
        collapsed: vec![u64::MAX],
        group_of: vec![(u64::MAX, Some(u64::MAX - 1))],
        chain_zen: vec![u64::MAX - 1],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let enq: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("enqueue"))
        .cloned()
        .collect();
    assert_eq!(enq, vec![format!("enqueue:{}", u64::MAX)]);
}
