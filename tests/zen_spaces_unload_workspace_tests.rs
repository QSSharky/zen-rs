// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B372 (2026-12-20): backs queue Q2715 unloadWorkspace — original
// ZenSpaceManager.mjs:1777. Ground truth: probe b372_probe.js
// 16/16 (pins W1-W7). The unloadAllOtherWorkspaces sibling (Q2716
// — the MIRROR leg) is name-only here (the B348 self-citation
// discipline); its own bin carries the X-cross witnesses.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::unload_workspace;
use std::cell::RefCell;
use std::collections::HashMap;

const A: &str = "ws-a";
const B: &str = "ws-b";

/// The tab store stand-in: id -> attribute table (the host owns
/// the DOM; the seams answer per the JS semantics — getAttribute
/// null-when-absent, hasAttribute presence).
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
fn behavioral_match_filter() {
    // W1 — the === filter: the tabs with ws=A pass; ws=B excluded
    // (:1781-1786 — the anchor Q2714 filter shape).
    let store = mk_store(vec![
        (1, vec![("zen-workspace-id", A)]),
        (2, vec![("zen-workspace-id", A)]),
        (3, vec![("zen-workspace-id", B)]),
    ]);
    let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    unload_workspace(
        &[1, 2, 3],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |ids| got.borrow_mut().extend_from_slice(ids),
        false,
        |_| {},
    );
    assert_eq!(got.borrow().clone(), vec![1, 2]);
}

#[test]
fn behavioral_null_excluded() {
    // W2 — the no-attribute tab: null === A is FALSE -> excluded
    // (:1783 STRICT — None never equals Some(id), the anchor P3).
    let store = mk_store(vec![(1, vec![]), (2, vec![("zen-workspace-id", A)])]);
    let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    unload_workspace(
        &[1, 2],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |ids| got.borrow_mut().extend_from_slice(ids),
        false,
        |_| {},
    );
    assert_eq!(got.borrow().clone(), vec![2]);
}

#[test]
fn behavioral_negative_attributes() {
    // W3 — the 3 negative attributes EACH exclude (:1784-1786 —
    // VERBATIM names).
    let negatives: Vec<(&str, &str)> = vec![
        ("zen-empty-tab", ""),
        ("zen-essential", ""),
        ("pending", ""),
    ];
    for (bad_name, bad_value) in negatives {
        let store = mk_store(vec![
            (9, vec![("zen-workspace-id", A), (bad_name, bad_value)]),
            (10, vec![("zen-workspace-id", A)]),
        ]);
        let got: RefCell<Vec<u64>> = RefCell::new(Vec::new());
        unload_workspace(
            &[9, 10],
            A,
            |id, n| get_attr(&store, id, n),
            |id, n| has_attr(&store, id, n),
            |ids| got.borrow_mut().extend_from_slice(ids),
            false,
            |_| {},
        );
        assert_eq!(got.borrow().clone(), vec![10], "negative {bad_name}");
    }
}

#[test]
fn behavioral_early_return() {
    // W4 — the early return: NO matching tabs -> NO log, NO FFI
    // (:1789-1791 — the counters stay zero).
    let store = mk_store(vec![(1, vec![("zen-workspace-id", B)])]);
    let logs = RefCell::new(0u32);
    let ffis = RefCell::new(0u32);
    unload_workspace(
        &[1],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |_| *ffis.borrow_mut() += 1,
        true,
        |_| *logs.borrow_mut() += 1,
    );
    assert_eq!((*logs.borrow(), *ffis.borrow()), (0, 0));
}

#[test]
fn behavioral_log_verbatim() {
    // W5 — the log leg: «Unloading workspace» VERBATIM + the
    // workspace_id, BEFORE the FFI (:1793 -> :1795 — the order
    // log; the INTERNAL Q2635 log delegation — the emit payload
    // carries the log-port VERBATIM prefix «[gZenWorkspaces]:» +
    // the spread args in order — the delegation faithfulness).
    let store = mk_store(vec![(1, vec![("zen-workspace-id", A)])]);
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    unload_workspace(
        &[1],
        A,
        |id, n| get_attr(&store, id, n),
        |id, n| has_attr(&store, id, n),
        |_| order.borrow_mut().push("ffi".to_string()),
        true,
        |args| {
            let mut o = order.borrow_mut();
            o.push(format!(
                "prefix:{}",
                args.first().cloned().unwrap_or_default()
            ));
            o.push(format!("msg:{}", args.get(1).cloned().unwrap_or_default()));
            o.push(format!("id:{}", args.get(2).cloned().unwrap_or_default()));
        },
    );
    assert_eq!(
        order.borrow().clone(),
        vec![
            "prefix:[gZenWorkspaces]:".to_string(),
            "msg:Unloading workspace".to_string(),
            "id:ws-a".to_string(),
            "ffi".to_string(),
        ]
    );
}

#[test]
fn behavioral_short_circuit() {
    // W6 — the && short-circuit: ws=A + zen-empty-tab -> the
    // «zen-essential»/«pending» reads NEVER fire (:1784-1786 —
    // the call log).
    let reads: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let ids = [1u64];
    unload_workspace(
        &ids,
        A,
        |_id, n| {
            if n == "zen-workspace-id" {
                Some(A.to_string())
            } else {
                None
            }
        },
        |_id, n| {
            reads.borrow_mut().push(n.to_string());
            n == "zen-empty-tab"
        },
        |_| {},
        false,
        |_| {},
    );
    assert_eq!(reads.borrow().clone(), vec!["zen-empty-tab".to_string()]);
}

#[test]
fn purity_deterministic() {
    // W7 — purity: identical inputs, identical logs (x2).
    let run = || {
        let store = mk_store(vec![
            (1, vec![("zen-workspace-id", A)]),
            (2, vec![("pending", "")]),
        ]);
        let got: RefCell<Vec<String>> = RefCell::new(Vec::new());
        unload_workspace(
            &[1, 2],
            A,
            |id, n| get_attr(&store, id, n),
            |id, n| has_attr(&store, id, n),
            |ids| {
                got.borrow_mut()
                    .push(format!("ffi:{:?}", ids.iter().collect::<Vec<_>>()))
            },
            true,
            |args| got.borrow_mut().push(format!("log:{:?}", args)),
        );
        let out = got.borrow().clone();
        out
    };
    assert_eq!(run(), run());
}
