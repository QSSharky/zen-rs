// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#collectGroupItems(group, opts =
// {})` — `src/zen/folders/ZenFolders.mjs:1518` (Q1172 — size
// 40): the child item collector (the opts accumulators, the
// PORT-OWNED folders map, the filter, the map dispatch) — AND
// the map CALLBACK `map` — `src/zen/folders/ZenFolders.mjs:1527`
// (Q1173 — size 30): the per-item normalizer. Pins from probe
// b161_probe.js C1–C10, P20–P21 (Node v24 host-language
// reimplementation; NOT original-code runs). Citations:
// ZenFolders.mjs:1518 — the queue row Q1172; ZenFolders.mjs:1527
// — the queue row Q1173 (exact lines, no ranges).
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::{collect_group_items, map};

/// The scenario — all host-side state. The handle spaces are
/// DISJOINT (items 10–12, groups 5–8, parents 90–92) — the
/// unified groups-of table serves BOTH the item.group and the
/// group.group property reads (the host resolves the handle).
#[derive(Debug, Clone)]
struct Scen {
    child_items: Vec<u64>,
    zen_empty: Vec<u64>,
    groups_of: Vec<(u64, Option<u64>)>,
    split_view_groups: Vec<u64>,
    ids: Vec<(u64, Option<u64>)>,
    first_active: Vec<(u64, Option<u64>)>,
    multiselected: Vec<u64>,
    selected: Vec<u64>,
    folder_active: Vec<u64>,
    tab_group_labels: Vec<u64>,
    parents: Vec<(u64, u64)>,
}

fn opt_str(o: Option<u64>) -> String {
    match o {
        Some(v) => v.to_string(),
        None => "none".to_string(),
    }
}

fn lookup(table: &[(u64, Option<u64>)], g: u64) -> Option<u64> {
    table.iter().find(|(k, _)| *k == g).and_then(|(_, v)| *v)
}

fn lookup_parent(table: &[(u64, u64)], g: u64) -> u64 {
    table
        .iter()
        .find(|(k, _)| *k == g)
        .map(|(_, v)| *v)
        .expect("the host contract: the label's parent exists")
}

fn scen() -> Scen {
    Scen {
        child_items: vec![],
        zen_empty: vec![],
        groups_of: vec![],
        split_view_groups: vec![],
        ids: vec![],
        first_active: vec![],
        multiselected: vec![],
        selected: vec![],
        folder_active: vec![],
        tab_group_labels: vec![],
        parents: vec![],
    }
}

fn log() -> Rc<RefCell<Vec<String>>> {
    Rc::new(RefCell::new(Vec::new()))
}

fn join_handles(items: &[u64]) -> String {
    items
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// The harness — the thirteen flat seams of collect_group_items,
/// each logging its probe in the port's call order. (The seams
/// carry NO 'static bound — the &Scen capture is fine.)
#[allow(clippy::too_many_arguments)]
fn run_collect(
    s: &Scen,
    group: u64,
    log: &Rc<RefCell<Vec<String>>>,
) -> Vec<(u64, Option<u64>, Option<u64>)> {
    let l0 = Rc::clone(log);
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    let l11 = Rc::clone(log);
    collect_group_items(
        group,
        move |g| {
            l0.borrow_mut().push(format!(
                "children-read:{g}:{}",
                join_handles(&s.child_items)
            ));
            s.child_items.clone()
        },
        move |g, name| {
            let (has, label) = match name {
                "zen-empty-tab" => (s.zen_empty.contains(&g), "filter-probe"),
                "split-view-group" => (s.split_view_groups.contains(&g), "split-probe"),
                "folder-active" => (s.folder_active.contains(&g), "folder-active-probe"),
                _ => unreachable!(),
            };
            l1.borrow_mut().push(format!("{label}:{g}:{has}"));
            has
        },
        move |g| {
            let v = lookup(&s.groups_of, g);
            l2.borrow_mut()
                .push(format!("group-read:{g}:{}", opt_str(v)));
            v
        },
        move |t| {
            let has = s.multiselected.contains(&t);
            l3.borrow_mut()
                .push(format!("multiselected-probe:{t}:{has}"));
            has
        },
        move |t| {
            let has = s.selected.contains(&t);
            l4.borrow_mut().push(format!("selected-probe:{t}:{has}"));
            has
        },
        move |g| {
            let v = lookup(&s.ids, g);
            l5.borrow_mut().push(format!("id-read:{g}:{}", opt_str(v)));
            v
        },
        move |g| {
            let v = lookup(&s.first_active, g);
            l6.borrow_mut()
                .push(format!("first-active:{g}:{}", opt_str(v)));
            v
        },
        move |i| {
            let has = s.tab_group_labels.contains(&i);
            l7.borrow_mut().push(format!("label-probe:{i}:{has}"));
            has
        },
        move |i| {
            let p = lookup_parent(&s.parents, i);
            l8.borrow_mut().push(format!("parent-read:{i}:{p}"));
            p
        },
        move |item| {
            l9.borrow_mut().push(format!("push-selected:{item}"));
        },
        move |id| {
            l10.borrow_mut().push(format!("add-split:{id}"));
        },
        move |id| {
            l11.borrow_mut().push(format!("add-active:{id}"));
        },
    )
}

/// The harness — the DIRECT map call (the Q1173 function on its
/// own — the folders map passed by the caller).
#[allow(clippy::too_many_arguments)]
fn run_map(
    s: &Scen,
    item: u64,
    group: u64,
    folders: &mut HashMap<Option<u64>, Option<u64>>,
    log: &Rc<RefCell<Vec<String>>>,
) -> (u64, Option<u64>, Option<u64>) {
    let l0 = Rc::clone(log);
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    let l11 = Rc::clone(log);
    map(
        item,
        group,
        folders,
        move |g, name| {
            let (has, label) = match name {
                "split-view-group" => (s.split_view_groups.contains(&g), "split-probe"),
                "folder-active" => (s.folder_active.contains(&g), "folder-active-probe"),
                _ => unreachable!(),
            };
            l0.borrow_mut().push(format!("{label}:{g}:{has}"));
            has
        },
        move |g| {
            let v = lookup(&s.groups_of, g);
            l1.borrow_mut()
                .push(format!("group-read:{g}:{}", opt_str(v)));
            v
        },
        move |t| {
            let has = s.multiselected.contains(&t);
            l2.borrow_mut()
                .push(format!("multiselected-probe:{t}:{has}"));
            has
        },
        move |t| {
            let has = s.selected.contains(&t);
            l3.borrow_mut().push(format!("selected-probe:{t}:{has}"));
            has
        },
        move |g| {
            let v = lookup(&s.ids, g);
            l4.borrow_mut().push(format!("id-read:{g}:{}", opt_str(v)));
            v
        },
        move |g| {
            let v = lookup(&s.first_active, g);
            l5.borrow_mut()
                .push(format!("first-active:{g}:{}", opt_str(v)));
            v
        },
        move |i| {
            let has = s.tab_group_labels.contains(&i);
            l6.borrow_mut().push(format!("label-probe:{i}:{has}"));
            has
        },
        move |i| {
            let p = lookup_parent(&s.parents, i);
            l7.borrow_mut().push(format!("parent-read:{i}:{p}"));
            p
        },
        move |item| {
            l8.borrow_mut().push(format!("push-selected:{item}"));
        },
        move |id| {
            l9.borrow_mut().push(format!("add-split:{id}"));
        },
        move |id| {
            l10.borrow_mut().push(format!("add-active:{id}"));
        },
    )
}

/// The effect-order reference — a DIFFERENT shape (the match-
/// guard combinatorics; the family via nested if-else; the
/// folders map via entry/or_insert_with — the SAME laziness).
fn reference_collect(s: &Scen, group: u64) -> (Vec<(u64, Option<u64>, Option<u64>)>, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let mut folders: HashMap<Option<u64>, Option<u64>> = HashMap::new();
    let mut out: Vec<(u64, Option<u64>, Option<u64>)> = Vec::new();
    log.push(format!(
        "children-read:{group}:{}",
        join_handles(&s.child_items)
    ));
    // (the filter — COMPLETES before ANY map read.)
    let mut kept: Vec<u64> = Vec::new();
    for &item in &s.child_items {
        let has = s.zen_empty.contains(&item);
        log.push(format!("filter-probe:{item}:{has}"));
        if !has {
            kept.push(item);
        }
    }
    for &item in &kept {
        // (the map body.)
        let item_group_opt = lookup(&s.groups_of, item);
        log.push(format!("group-read:{item}:{}", opt_str(item_group_opt)));
        let is_split_view = match item_group_opt {
            Some(g) => {
                let has = s.split_view_groups.contains(&g);
                log.push(format!("split-probe:{g}:{has}"));
                has
            }
            None => false,
        };
        let item_group = match item_group_opt {
            Some(g) if is_split_view => {
                let gg = lookup(&s.groups_of, g);
                log.push(format!("group-read:{g}:{}", opt_str(gg)));
                gg
            }
            _ => item_group_opt,
        };
        let key = match item_group {
            Some(g) => {
                let id = lookup(&s.ids, g);
                log.push(format!("id-read:{g}:{}", opt_str(id)));
                id
            }
            None => None,
        };
        folders.entry(key).or_insert_with(|| match item_group {
            Some(g) => {
                let fa = lookup(&s.first_active, g);
                log.push(format!("first-active:{g}:{}", opt_str(fa)));
                fa
            }
            None => None,
        });
        let stored = folders.get(&key).copied().flatten();
        let active_folder_id = match stored {
            Some(f) => {
                let id = lookup(&s.ids, f);
                log.push(format!("id-read:{f}:{}", opt_str(id)));
                id
            }
            None => None,
        };
        let split_view_id = match item_group_opt {
            Some(g) if is_split_view => {
                let id = lookup(&s.ids, g);
                log.push(format!("id-read:{g}:{}", opt_str(id)));
                id
            }
            _ => None,
        };
        // (the family — the Q1171 order via nested if-else.)
        let ms = s.multiselected.contains(&item);
        log.push(format!("multiselected-probe:{item}:{ms}"));
        let active = if ms {
            true
        } else {
            let sel = s.selected.contains(&item);
            log.push(format!("selected-probe:{item}:{sel}"));
            if sel {
                true
            } else {
                let fa = s.folder_active.contains(&item);
                log.push(format!("folder-active-probe:{item}:{fa}"));
                if !fa {
                    false
                } else {
                    let tg = lookup(&s.groups_of, item);
                    log.push(format!("group-read:{item}:{}", opt_str(tg)));
                    tg == Some(group)
                }
            }
        };
        if active {
            log.push(format!("push-selected:{item}"));
            if let Some(id) = split_view_id {
                log.push(format!("add-split:{id}"));
            }
            if let Some(id) = active_folder_id {
                log.push(format!("add-active:{id}"));
            }
        }
        // (the label reassignment.)
        let is_label = s.tab_group_labels.contains(&item);
        log.push(format!("label-probe:{item}:{is_label}"));
        let mut result_item = item;
        if is_label {
            if is_split_view {
                // (the host contract: the split-view item's group
                // exists — is_split_view proved it.)
                result_item = item_group_opt.expect("the split-view group");
            } else {
                let p = lookup_parent(&s.parents, item);
                log.push(format!("parent-read:{item}:{p}"));
                result_item = p;
            }
        }
        out.push((result_item, split_view_id, active_folder_id));
    }
    (out, log)
}

#[test]
fn unit_filter_before_map_and_literal() {
    // C1+C2: the filter COMPLETES before ANY map read; the
    // «zen-empty-tab» literal — a filtered-out item produces NO
    // map effects.
    let mut s = scen();
    s.child_items = vec![10, 11];
    s.zen_empty = vec![11];
    s.groups_of = vec![(10, Some(5)), (11, Some(6))];
    s.ids = vec![(5, Some(500)), (6, Some(600))];
    let l = log();
    let r = run_collect(&s, 100, &l);
    let rec = l.borrow().clone();
    let first_map = rec
        .iter()
        .position(|e| e.starts_with("group-read:"))
        .expect("map");
    let filters: Vec<usize> = rec
        .iter()
        .enumerate()
        .filter(|(_, e)| e.starts_with("filter-probe:"))
        .map(|(i, _)| i)
        .collect();
    assert!(
        filters.len() == 2 && filters.iter().all(|&i| i < first_map),
        "rec={rec:?}"
    );
    // (item 11 — filtered: NO group-read for it.)
    assert!(
        !rec.iter().any(|e| e == "group-read:11:none"),
        "rec={rec:?}"
    );
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].0, 10);
}

#[test]
fn unit_no_group_shortcircuits() {
    // C3: an absent group → NO split-probe; the key/first-active/
    // id chains SHORT-CIRCUIT (the JS ?. semantics).
    let mut s = scen();
    s.child_items = vec![10];
    // (no groups_of entry → no group.)
    let l = log();
    let r = run_collect(&s, 100, &l);
    let rec = l.borrow().clone();
    assert_eq!(rec[0], "children-read:100:10".to_string());
    assert_eq!(rec[1], "filter-probe:10:false".to_string()); // (has = zen-empty presence.)
    assert_eq!(rec[2], "group-read:10:none".to_string());
    // (NO split-probe; NO id-read; NO first-active.)
    assert!(
        !rec.iter().any(|e| e.starts_with("split-probe:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("id-read:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("first-active:")),
        "rec={rec:?}"
    );
    assert_eq!(r[0], (10, None, None));
}

#[test]
fn unit_split_view_group_of_group_and_id_distinction() {
    // C4+C7: split-view → itemGroup = item.group.group; the key
    // = itemGroup's id; splitViewId = item.group's id (the
    // DISTINCTION — different handles!).
    let mut s = scen();
    s.child_items = vec![10];
    s.groups_of = vec![(10, Some(5)), (5, Some(7))];
    s.split_view_groups = vec![5];
    s.ids = vec![(5, Some(500)), (7, Some(700))];
    s.first_active = vec![(7, None)];
    let l = log();
    let r = run_collect(&s, 100, &l);
    let rec = l.borrow().clone();
    assert!(rec.contains(&"group-read:5:7".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"id-read:7:700".to_string()), "rec={rec:?}");
    // (splitViewId = ids[5] = 500 — the item.group id.)
    assert_eq!(r[0].1, Some(500), "rec={rec:?}");
    assert_eq!(r[0].2, None, "rec={rec:?}"); // (first_active[7] = None.)
}

#[test]
fn unit_folders_first_seen_wins_lazy() {
    // C5: the FIRST-seen key wins; the value read ONLY at
    // set-time (the or_insert_with LAZINESS — the second item
    // with the SAME key reads NO first-active).
    let mut s = scen();
    s.child_items = vec![10, 11];
    s.groups_of = vec![(10, Some(5)), (11, Some(5))]; // (SAME group.)
    s.ids = vec![(5, Some(500))];
    s.first_active = vec![(5, Some(8))];
    let l = log();
    let r = run_collect(&s, 100, &l);
    let rec = l.borrow().clone();
    let first_actives: Vec<&String> = rec
        .iter()
        .filter(|e| e.starts_with("first-active:"))
        .collect();
    assert_eq!(first_actives.len(), 1, "rec={rec:?}");
    assert_eq!(first_actives[0].as_str(), "first-active:5:8", "rec={rec:?}");
    // (BOTH items see the STORED value → active_folder_id = ids[8] = 800.)
    s.ids.push((8, Some(800)));
    let l2 = log();
    let r2 = run_collect(&s, 100, &l2);
    assert_eq!(r2[0].2, Some(800), "rec2={:?}", l2.borrow());
    assert_eq!(r2[1].2, Some(800), "rec2={:?}", l2.borrow());
}

#[test]
fn unit_undefined_key_legal() {
    // C5b: the UNDEFINED key is LEGAL (the JS Map) — two items
    // without groups → ONE folders entry; the second item's
    // closure is skipped (laziness).
    let mut s = scen();
    s.child_items = vec![10, 11];
    // (no groups.)
    let l = log();
    let r = run_collect(&s, 100, &l);
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].2, None);
    assert_eq!(r[1].2, None);
    // (no first-active reads at all — item_group None.)
    let rec = l.borrow().clone();
    assert!(
        !rec.iter().any(|e| e.starts_with("first-active:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_family_order_and_effects() {
    // C8: the family order (multiselected → selected →
    // folder-active → tab.group) + the active effects (push +
    // the truthy adds).
    let mut s = scen();
    s.child_items = vec![10];
    s.groups_of = vec![(10, Some(5))];
    s.folder_active = vec![10];
    // (context group 5 === tab.group 5 → active.)
    let l = log();
    let r = run_collect(&s, 5, &l);
    let rec = l.borrow().clone();
    let i1 = rec
        .iter()
        .position(|e| e == "multiselected-probe:10:false")
        .expect("ms");
    let i2 = rec
        .iter()
        .position(|e| e == "selected-probe:10:false")
        .expect("sel");
    let i3 = rec
        .iter()
        .position(|e| e == "folder-active-probe:10:true")
        .expect("fa");
    // (the family's get_group read — the SECOND group-read:10:5,
    // AFTER the folder-active probe.)
    let i4 = rec[i3..]
        .iter()
        .position(|e| e == "group-read:10:5")
        .map(|p| i3 + p)
        .expect("tg");
    assert!(i1 < i2 && i2 < i3 && i3 < i4, "rec={rec:?}");
    assert!(rec.contains(&"push-selected:10".to_string()), "rec={rec:?}");
    assert_eq!(r[0].0, 10);
    // (the group mismatch → inactive.)
    let l2 = log();
    let r2 = run_collect(&s, 100, &l2);
    assert!(
        !l2.borrow().iter().any(|e| e.starts_with("push-selected:")),
        "rec2={:?}",
        l2.borrow()
    );
    assert_eq!(r2.len(), 1);
}

#[test]
fn unit_family_shortcircuit_multiselected() {
    // C8d: multiselected → selected NOT read (the Q1171 ||
    // precedent) → active → push.
    let mut s = scen();
    s.child_items = vec![10];
    s.multiselected = vec![10];
    let l = log();
    let r = run_collect(&s, 100, &l);
    let rec = l.borrow().clone();
    assert!(
        rec.contains(&"multiselected-probe:10:true".to_string()),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("selected-probe:")),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"push-selected:10".to_string()), "rec={rec:?}");
    assert_eq!(r.len(), 1);
}

#[test]
fn unit_label_reassignment() {
    // C9: the isTabGroupLabel reassignment — split-view →
    // item.group; else → parentElement.
    let mut s = scen();
    s.child_items = vec![10, 11];
    s.groups_of = vec![(10, Some(5)), (11, Some(6))];
    s.split_view_groups = vec![5];
    s.tab_group_labels = vec![10, 11];
    s.parents = vec![(11, 91)];
    s.ids = vec![(5, Some(500)), (6, Some(600))];
    let l = log();
    let r = run_collect(&s, 100, &l);
    let rec = l.borrow().clone();
    // (item 10 — split label → item.group = 5.)
    assert_eq!(r[0].0, 5, "rec={rec:?}");
    assert!(
        !rec.iter().any(|e| e.starts_with("parent-read:10")),
        "rec={rec:?}"
    );
    // (item 11 — plain label → parentElement = 91.)
    assert_eq!(r[1].0, 91, "rec={rec:?}");
    assert!(
        rec.contains(&"parent-read:11:91".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_triples_order() {
    // C10: the triples in item order.
    let mut s = scen();
    s.child_items = vec![10, 11, 12];
    s.groups_of = vec![(10, Some(5)), (11, Some(6)), (12, Some(7))];
    s.ids = vec![(5, Some(500)), (6, Some(600)), (7, Some(700))];
    s.first_active = vec![(5, Some(8)), (6, None), (7, Some(8))];
    s.ids.push((8, Some(800)));
    let l = log();
    let r = run_collect(&s, 100, &l);
    assert_eq!(
        r,
        vec![
            (10, None, Some(800)),
            (11, None, None),
            (12, None, Some(800)),
        ]
    );
}

#[test]
fn unit_map_direct_single_item() {
    // The DIRECT map call (Q1173) — the folders map passed by
    // the caller; the cross-call persistence + the laziness.
    let mut s = scen();
    s.groups_of = vec![(10, Some(5))];
    s.ids = vec![(5, Some(500)), (8, Some(800))];
    s.first_active = vec![(5, Some(8))];
    let mut folders: HashMap<Option<u64>, Option<u64>> = HashMap::new();
    let l = log();
    let r1 = run_map(&s, 10, 100, &mut folders, &l);
    assert_eq!(r1, (10, None, Some(800)), "rec={:?}", l.borrow());
    // (the SECOND call — the SAME key → the value read SKIPPED
    // (laziness) but the STORED value still serves.)
    let l2 = log();
    let r2 = run_map(&s, 10, 100, &mut folders, &l2);
    let rec2 = l2.borrow().clone();
    assert!(
        !rec2.iter().any(|e| e.starts_with("first-active:")),
        "rec2={rec2:?}"
    );
    assert_eq!(r2, (10, None, Some(800)), "rec2={rec2:?}");
}

#[test]
fn behavioral_equivalence_matrix() {
    // The matrix (item shapes × zen sets × group tables ×
    // split-view × context × family modes × labels) against the
    // independent reference.
    let item_shapes: Vec<Vec<u64>> = vec![
        vec![],
        vec![10],
        vec![10, 11],
        vec![10, 11, 12],
        vec![11, 12],
    ];
    let zen_options: Vec<Vec<u64>> = vec![vec![], vec![11], vec![10, 12], vec![10, 11, 12]];
    let g_options: Vec<Option<u64>> = vec![None, Some(5), Some(6), Some(7)];
    let split_options: Vec<Vec<u64>> = vec![vec![], vec![5], vec![6, 7], vec![5, 6, 7]];
    let ctx_options: Vec<u64> = vec![5, 100];
    let modes: Vec<u64> = vec![0, 1, 2, 3, 4];
    let label_options: Vec<Vec<u64>> = vec![vec![], vec![10], vec![11], vec![10, 11, 12]];
    for items in &item_shapes {
        for zen in &zen_options {
            for &g10 in &g_options {
                for &g11 in &g_options {
                    for &g12 in &g_options {
                        for split in &split_options {
                            for &ctx in &ctx_options {
                                for &mode in &modes {
                                    for labels in &label_options {
                                        let mut s = scen();
                                        s.child_items = items.clone();
                                        s.zen_empty = zen.clone();
                                        s.groups_of = vec![
                                            (10, g10),
                                            (11, g11),
                                            (12, g12),
                                            (5, Some(7)),
                                            (6, None),
                                            (7, None),
                                        ];
                                        s.split_view_groups = split.clone();
                                        s.ids = vec![
                                            (5, Some(500)),
                                            (6, Some(600)),
                                            (7, Some(700)),
                                            (8, Some(800)),
                                        ];
                                        s.first_active =
                                            vec![(5, Some(8)), (6, None), (7, Some(8))];
                                        s.tab_group_labels = labels.clone();
                                        s.parents = vec![(10, 90), (11, 91), (12, 92)];
                                        match mode {
                                            0 => {}
                                            1 => s.multiselected = vec![10],
                                            2 => s.selected = vec![11],
                                            3 => s.folder_active = vec![10],
                                            _ => s.folder_active = vec![11],
                                        }
                                        let l = log();
                                        let r = run_collect(&s, ctx, &l);
                                        let (want_r, want_log) = reference_collect(&s, ctx);
                                        assert_eq!(
                                            r,
                                            want_r,
                                            "items={items:?} zen={zen:?} g=({g10:?},{g11:?},{g12:?}) split={split:?} ctx={ctx} mode={mode} labels={labels:?}"
                                        );
                                        assert_eq!(
                                            *l.borrow(),
                                            want_log,
                                            "items={items:?} zen={zen:?} g=({g10:?},{g11:?},{g12:?}) split={split:?} ctx={ctx} mode={mode} labels={labels:?}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result + record each time.
    let mut s = scen();
    s.child_items = vec![10, 11];
    s.zen_empty = vec![12];
    s.groups_of = vec![(10, Some(5)), (11, Some(5)), (5, Some(7))];
    s.split_view_groups = vec![5];
    s.ids = vec![(5, Some(500)), (7, Some(700)), (8, Some(800))];
    s.first_active = vec![(7, None)];
    s.folder_active = vec![10];
    s.parents = vec![(10, 90), (11, 91)];
    let (want_r, want_log) = reference_collect(&s, 5);
    for i in 0..1000 {
        let l = log();
        let r = run_collect(&s, 5, &l);
        assert_eq!(r, want_r, "i={i}");
        assert_eq!(*l.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX item/group/id
    // travel verbatim (identities, never arithmetic).
    let mut s = scen();
    s.child_items = vec![u64::MAX];
    s.groups_of = vec![
        (u64::MAX, Some(u64::MAX - 1)),
        (u64::MAX - 1, Some(u64::MAX - 2)),
    ];
    s.split_view_groups = vec![u64::MAX - 1];
    s.ids = vec![
        (u64::MAX - 2, Some(u64::MAX - 3)),
        (u64::MAX - 1, Some(u64::MAX - 5)),
    ];
    s.first_active = vec![(u64::MAX - 1, None)];
    let l = log();
    let r = run_collect(&s, u64::MAX - 1, &l);
    let rec = l.borrow().clone();
    assert_eq!(
        rec[0],
        format!("children-read:{}:{}", u64::MAX - 1, u64::MAX)
    );
    // (the key = ids[MAX-2] = MAX-3; splitViewId = ids[MAX-1] =
    // MAX-5; the stored None → active_folder_id None.)
    assert_eq!(r[0], (u64::MAX, Some(u64::MAX - 5), None), "rec={rec:?}");
    assert!(
        rec.contains(&format!("id-read:{}:{}", u64::MAX - 2, u64::MAX - 3)),
        "rec={rec:?}"
    );
}
