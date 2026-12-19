// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B372 (2026-12-20): backs queue Q2716 unloadAllOtherWorkspaces —
// original ZenSpaceManager.mjs:1798. Ground truth: probe
// b372_probe.js 16/16 (pins O1-O7 + X1-X2). The unloadWorkspace
// sibling (Q2715 — the === MIRROR leg) is imported as the X1
// witness (the B369 W2 / B370 W1 precedent — the B348
// self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::unload_all_other_workspaces;
use rewritten_rust::zen::spaces::unload_workspace;
use std::cell::RefCell;
use std::collections::HashMap;

const A: &str = "ws-a";
const B: &str = "ws-b";

/// The tab store stand-in (the MIRROR sibling bin shares the
/// shape — name-only citation, the B348 discipline).
type Store = RefCell<HashMap<u64, HashMap<String, String>>>;

fn mk_store(entries: Vec<(u64, Vec<(&str, &str)>)>) -> Store {
    let mut root: HashMap<u64, HashMap<String, String>> = HashMap::new();
    for (id, attrs) in entries {
        let mut m: HashMap<String, String> = HashMap::new();
        for (k, v) in attrs {
            m.insert(k.to_string(), v.to_string());
        }
        root.insert(id, m);
    }
    RefCell::new(root)
}

fn get_attr(store: &Store, id: u64, name: &str) -> Option<String> {
    store.borrow().get(&id).and_then(|m| m.get(name).cloned())
}

fn has_attr(store: &Store, id: u64, name: &str) -> bool {
    store
        .borrow()
        .get(&id)
        .map_or(false, |m| m.contains_key(name))
}

#[test]
fn behavioral_mirror_filter() {
    // O1 — the MIRROR !==: ws=B passes, ws=A excluded, the
    // NO-attribute tab PASSES (null !== A is TRUE — :1803
    // faithful quirk).
    let store = mk_store(vec![
        (1, vec![("zen-workspace-id", A)]),
        (2, vec![("zen-workspace-id", B)]),
        (3, vec![]),
    ]);
    let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    unload_all_other_workspaces(
        &[1, 2, 3],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |ids| got.borrow_mut().extend_from_slice(ids),
    );
    assert_eq!(got.borrow().clone(), vec![2, 3]);
}

#[test]
fn behavioral_negative_attributes() {
    // O2 — the 3 negative attributes EACH exclude (the SAME
    // VERBATIM names as the MIRROR leg).
    let negatives: Vec<(&str, &str)> = vec![
        ("zen-empty-tab", ""),
        ("zen-essential", ""),
        ("pending", ""),
    ];
    for (bad_name, bad_value) in negatives {
        let store = mk_store(vec![
            (9, vec![("zen-workspace-id", B), (bad_name, bad_value)]),
            (10, vec![("zen-workspace-id", B)]),
        ]);
        let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
        unload_all_other_workspaces(
            &[9, 10],
            A,
            |id, n| get_attr(&store, id, n),
            |id, n| has_attr(&store, id, n),
            |ids| got.borrow_mut().extend_from_slice(ids),
        );
        assert_eq!(got.borrow().clone(), vec![10], "negative {bad_name}");
    }
}

#[test]
fn behavioral_unconditional_ffi() {
    // O3 — the UNCONDITIONAL FFI: the empty list STILL calls the
    // seam (:1810 — the W4 contrast: NO early return in this leg).
    let ffis = RefCell::new(0u32);
    let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    unload_all_other_workspaces(
        &[],
        A,
        |_id, _n| None,
        |_id, _n| false,
        |ids| {
            *ffis.borrow_mut() += 1;
            got.borrow_mut().extend_from_slice(ids);
        },
    );
    assert_eq!(*ffis.borrow(), 1);
    assert!(got.borrow().is_empty());
}

#[test]
fn behavioral_verbatim_names() {
    // O4 — the attribute-name capture: the seams receive EXACTLY
    // the 4 VERBATIM names (:1803-1806 — the call log).
    let reads: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let ids = [1u64];
    unload_all_other_workspaces(
        &ids,
        A,
        |_id, n| {
            reads.borrow_mut().push(format!("get:{n}"));
            if n == "zen-workspace-id" {
                Some(B.to_string())
            } else {
                None
            }
        },
        |_id, n| {
            reads.borrow_mut().push(format!("has:{n}"));
            false
        },
        |_| {},
    );
    assert_eq!(
        reads.borrow().clone(),
        vec![
            "get:zen-workspace-id".to_string(),
            "has:zen-empty-tab".to_string(),
            "has:zen-essential".to_string(),
            "has:pending".to_string(),
        ]
    );
}

#[test]
fn purity_deterministic() {
    // O5 — purity: identical inputs, identical logs (x2).
    let run = || {
        let store = mk_store(vec![
            (1, vec![("zen-workspace-id", A)]),
            (2, vec![("zen-workspace-id", B)]),
        ]);
        let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
        unload_all_other_workspaces(
            &[1, 2],
            A,
            |id, n| get_attr(&store, id, n),
            |id, n| has_attr(&store, id, n),
            |ids| got.borrow_mut().extend_from_slice(ids),
        );
        let out = got.borrow().clone();
        out
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_leg_order() {
    // O6 — the leg order: the filter get-read FIRST, the FFI LAST
    // (:1801-1810 — the call log).
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let ids = [1u64];
    unload_all_other_workspaces(
        &ids,
        A,
        |_id, n| {
            order.borrow_mut().push(format!("get:{n}"));
            Some(B.to_string())
        },
        |_id, _n| false,
        |ids2| order.borrow_mut().push(format!("ffi:{}", ids2.len())),
    );
    assert_eq!(
        order.borrow().clone(),
        vec!["get:zen-workspace-id".to_string(), "ffi:1".to_string()]
    );
}

#[test]
fn behavioral_negatives_apply_to_no_id() {
    // O7 — the no-attribute tab with OTHER attributes: the
    // !==-leg passes it (null !== id), BUT the negative attributes
    // still apply (the && chain — :1804-1806).
    let store = mk_store(vec![(1, vec![("usercontextid", "7"), ("pending", "")])]);
    let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    unload_all_other_workspaces(
        &[1],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |ids| got.borrow_mut().extend_from_slice(ids),
    );
    assert!(got.borrow().is_empty());
}

#[test]
fn behavioral_mirror_complementarity() {
    // X1 — the MIRROR complementarity: over the tabs WITHOUT the
    // 3 negative attributes, the ===-leg and the !==-leg are
    // DISJOINT and their UNION is the whole clean set (:1783 vs
    // :1803 — the sibling is the witness, the B369 W2 precedent).
    let store = mk_store(vec![
        (1, vec![("zen-workspace-id", A)]),
        (2, vec![("zen-workspace-id", B)]),
        (3, vec![]),
        (4, vec![("zen-workspace-id", "ws-c")]),
    ]);
    let leg1: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    let leg2: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    unload_workspace(
        &[1, 2, 3, 4],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |ids| leg1.borrow_mut().extend_from_slice(ids),
        false,
        |_| {},
    );
    unload_all_other_workspaces(
        &[1, 2, 3, 4],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |ids| leg2.borrow_mut().extend_from_slice(ids),
    );
    let l1 = leg1.borrow().clone();
    let l2 = leg2.borrow().clone();
    let mut union = l1.clone();
    union.extend_from_slice(&l2);
    union.sort_unstable();
    let disjoint = l1.iter().all(|id| !l2.contains(id));
    assert_eq!(union, vec![1, 2, 3, 4]);
    assert!(disjoint);
    assert_eq!(l1.len() + l2.len(), 4);
}

#[test]
fn purity_family() {
    // X2 — family purity: the whole family x2 deep-equal (the two
    // legs over the SAME tab set — deterministic).
    let run = || {
        let store = mk_store(vec![
            (1, vec![("zen-workspace-id", A)]),
            (2, vec![("zen-workspace-id", B)]),
            (3, vec![("pending", "")]),
        ]);
        let l1: RefCell<Vec<u64>> = RefCell::new(Vec::new());
        let l2: RefCell<Vec<u64>> = RefCell::new(Vec::new());
        unload_workspace(
            &[1, 2, 3],
            A,
            |id, n| get_attr(&store, id, n),
            |id, n| has_attr(&store, id, n),
            |ids| l1.borrow_mut().extend_from_slice(ids),
            false,
            |_| {},
        );
        unload_all_other_workspaces(
            &[1, 2, 3],
            A,
            |id, n| get_attr(&store, id, n),
            |id, n| has_attr(&store, id, n),
            |ids| l2.borrow_mut().extend_from_slice(ids),
        );
        let o1 = l1.borrow().clone();
        let o2 = l2.borrow().clone();
        (o1, o2)
    };
    assert_eq!(run(), run());
}
