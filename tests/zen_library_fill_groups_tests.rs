// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#fillGroups()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:461`
// (Q1737 — size 11): the while-shift drain loop, the Q1742
// copyFolderIcon delegation, the inner-children loop with the
// «zen-tab-group-start» class filter and the appendCopy
// delegation. Citation: ZenLibrarySpacesSection.mjs:461 — the
// queue row Q1737 (own line, exact, no range). Pins from probe
// b218_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::fill_groups;
use std::cell::RefCell;
use std::collections::VecDeque;

/// The IN-TEST reference — the drain sequence for the given
/// pending pairs + children + start-set.
fn ref_fill(pending: &[(u64, u64)], children: &[(u64, Vec<u64>)], starts: &[u64]) -> Vec<String> {
    let mut legs = Vec::new();
    for (copy, inner) in pending {
        legs.push(format!("shift:{copy}:{inner}"));
        legs.push(format!("copyFolderIcon:{copy}"));
        let kids = children
            .iter()
            .find(|(i, _)| *i == *inner)
            .map(|(_, kids)| kids.clone())
            .unwrap_or_default();
        for child in kids {
            legs.push(format!("classContains:{child}:zen-tab-group-start"));
            if !starts.contains(&child) {
                legs.push(format!("appendCopy:{copy}:{child}"));
            }
        }
    }
    legs
}

/// The harness — the pending queue (FIFO drain) + the order log.
fn run_fill(
    order: &RefCell<Vec<String>>,
    pending: Vec<(u64, u64)>,
    children: Vec<(u64, Vec<u64>)>,
    starts: Vec<u64>,
) {
    let pending: VecDeque<(u64, u64)> = pending.into();
    let pending = RefCell::new(pending);
    fill_groups(
        move || {
            let pair = pending.borrow_mut().pop_front();
            if let Some((copy, inner)) = &pair {
                order.borrow_mut().push(format!("shift:{copy}:{inner}"));
            }
            pair
        },
        |copy| order.borrow_mut().push(format!("copyFolderIcon:{copy}")),
        move |inner| {
            children
                .iter()
                .find(|(i, _)| *i == inner)
                .map(|(_, kids)| kids.clone())
                .unwrap_or_default()
        },
        move |child, cls| {
            order
                .borrow_mut()
                .push(format!("classContains:{child}:{cls}"));
            starts.contains(&child)
        },
        |copy, child| {
            order
                .borrow_mut()
                .push(format!("appendCopy:{copy}:{child}"))
        },
    );
}

#[test]
fn unit_reference_drain() {
    // P4: the reference sequence for 2 pending pairs matches.
    let pending = vec![(11u64, 22u64), (33, 44)];
    let children = vec![(22u64, vec![5u64, 6u64]), (44, vec![7u64])];
    let starts = vec![6u64];
    let expected = ref_fill(&pending, &children, &starts);
    let order = RefCell::new(Vec::new());
    run_fill(&order, pending, children, starts);
    assert_eq!(*order.borrow(), expected);
    assert_eq!(expected.len(), 9);
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT leg order — shift → copyFolderIcon → per-child
    // classContains → appendCopy (non-start only).
    let order = RefCell::new(Vec::new());
    run_fill(
        &order,
        vec![(11, 22), (33, 44)],
        vec![(22, vec![5, 6]), (44, vec![7])],
        vec![6],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "shift:11:22",
            "copyFolderIcon:11",
            "classContains:5:zen-tab-group-start",
            "appendCopy:11:5",
            "classContains:6:zen-tab-group-start",
            "shift:33:44",
            "copyFolderIcon:33",
            "classContains:7:zen-tab-group-start",
            "appendCopy:33:7",
        ]
    );
}

#[test]
fn verbatim_class_literal() {
    // P4: «zen-tab-group-start» is VERBATIM (the port-side literal
    // through the seam — the leg carries it).
    let order = RefCell::new(Vec::new());
    run_fill(&order, vec![(1, 2)], vec![(2, vec![3])], vec![]);
    let legs = order.borrow();
    assert!(legs.contains(&"classContains:3:zen-tab-group-start".to_string()));
    assert!(!legs
        .iter()
        .any(|l| l.contains("start") && !l.contains("zen-tab-group-start")));
}

#[test]
fn empty_pending_zero_legs() {
    // P4: the empty pending queue → the shift seam returns None
    // immediately → ZERO legs.
    let order = RefCell::new(Vec::new());
    run_fill(&order, vec![], vec![(99, vec![1, 2])], vec![]);
    assert!(order.borrow().is_empty());
}

#[test]
fn start_children_filtered() {
    // P4: ALL children start-class → the classContains legs run but
    // NO appendCopy (the filter witness).
    let order = RefCell::new(Vec::new());
    run_fill(&order, vec![(1, 2)], vec![(2, vec![3, 4])], vec![3, 4]);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert!(!legs.iter().any(|l| l.starts_with("appendCopy")));
    assert_eq!(legs[2], "classContains:3:zen-tab-group-start");
    assert_eq!(legs[3], "classContains:4:zen-tab-group-start");
}

#[test]
fn shift_order_fifo() {
    // The drain order: shift pops in FIFO order (the queue
    // semantics — the host wires VecDeque::pop_front).
    let order = RefCell::new(Vec::new());
    run_fill(
        &order,
        vec![(7, 8), (9, 10)],
        vec![(8, vec![]), (10, vec![])],
        vec![],
    );
    let legs = order.borrow();
    assert_eq!(legs[0], "shift:7:8");
    assert_eq!(legs[1], "copyFolderIcon:7");
    assert_eq!(legs[2], "shift:9:10");
    assert_eq!(legs[3], "copyFolderIcon:9");
}

#[test]
fn family_copy_folder_icon_delegation() {
    // The family pin: EVERY shift delegates copyFolderIcon BEFORE
    // the children loop (the Q1742 sibling — the B217-family
    // delegation shape); EXACTLY one cfi leg per shift.
    let order = RefCell::new(Vec::new());
    run_fill(
        &order,
        vec![(1, 2), (3, 4), (5, 6)],
        vec![(2, vec![7]), (4, vec![8]), (6, vec![9])],
        vec![],
    );
    let legs = order.borrow();
    assert_eq!(legs.iter().filter(|l| *l == "copyFolderIcon:1").count(), 1);
    assert_eq!(legs.iter().filter(|l| *l == "copyFolderIcon:3").count(), 1);
    assert_eq!(legs.iter().filter(|l| *l == "copyFolderIcon:5").count(), 1);
    // The cfi leg precedes its children's classContains legs.
    let cfi1 = legs.iter().position(|l| *l == "copyFolderIcon:1").unwrap();
    let cc7 = legs
        .iter()
        .position(|l| l.starts_with("classContains:7:"))
        .unwrap();
    assert!(cfi1 < cc7);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — 1 pending pair + 2 children (1 start) →
    // ALWAYS 5 legs (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_fill(
            &order,
            vec![(i, i + 1)],
            vec![(i + 1, vec![i + 2, i + 3])],
            vec![i + 3],
        );
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(legs[0], format!("shift:{}:{}", i, i + 1), "iteration {i}");
        assert_eq!(
            legs[3],
            format!("appendCopy:{}:{}", i, i + 2),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + empty children list.
    let order = RefCell::new(Vec::new());
    run_fill(&order, vec![(u64::MAX, 0)], vec![(0, vec![])], vec![]);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("shift:{}:0", u64::MAX));
    assert_eq!(legs[1], format!("copyFolderIcon:{}", u64::MAX));
    // Zero handles — also fine (no guards in the body).
    let zero = RefCell::new(Vec::new());
    run_fill(&zero, vec![(0, 1)], vec![(1, vec![0])], vec![]);
    // shift + cfi + classContains + appendCopy = 4 legs.
    assert_eq!(zero.borrow().len(), 4);
}
