// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#normalizeGroupItems(items)` —
// `src/zen/folders/ZenFolders.mjs:1489` (Q1169 — size 16): the
// TWO-PASS item normalizer (filter !hasAttribute("zen-empty-tab")
// THEN map: isTabGroup → firstChild / isTabGroupLabel →
// split-view-group ? group : parentElement / identity). Pins from
// probe b147_probe.js P6–P8 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:1489 — the queue row Q1169 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::normalize_group_items;

/// The scenario — items + the fact tables.
#[derive(Debug)]
struct Scen {
    items: Vec<u64>,
    empty_tabs: Vec<u64>,
    tab_groups: Vec<u64>,
    first_children: Vec<(u64, u64)>,
    tab_group_labels: Vec<u64>,
    groups_of: Vec<(u64, Option<u64>)>,
    sg_groups: Vec<u64>,
    parents: Vec<(u64, u64)>,
}

fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    normalize_group_items(
        &s.items,
        {
            let l = Rc::clone(log);
            move |h, a| {
                l.borrow_mut().push(format!("attr:{h}:{a}"));
                if a == "zen-empty-tab" {
                    s.empty_tabs.contains(&h)
                } else {
                    s.sg_groups.contains(&h)
                }
            }
        },
        {
            let l = Rc::clone(log);
            move |i| {
                l.borrow_mut().push(format!("istg:{i}"));
                s.tab_groups.contains(&i)
            }
        },
        {
            let l = Rc::clone(log);
            move |i| {
                l.borrow_mut().push(format!("first:{i}"));
                s.first_children
                    .iter()
                    .find(|(x, _)| *x == i)
                    .map(|(_, v)| *v)
                    .unwrap_or(0)
            }
        },
        {
            let l = Rc::clone(log);
            move |i| {
                l.borrow_mut().push(format!("istgl:{i}"));
                s.tab_group_labels.contains(&i)
            }
        },
        {
            let l = Rc::clone(log);
            move |i| {
                l.borrow_mut().push(format!("gread:{i}"));
                s.groups_of
                    .iter()
                    .find(|(x, _)| *x == i)
                    .and_then(|(_, v)| *v)
            }
        },
        {
            let l = Rc::clone(log);
            move |i| {
                l.borrow_mut().push(format!("parent:{i}"));
                s.parents
                    .iter()
                    .find(|(x, _)| *x == i)
                    .map(|(_, v)| *v)
                    .unwrap_or(0)
            }
        },
    )
}

/// Independent reference — explicit two-pass loops (the port is an
/// iterator chain).
fn reference(s: &Scen) -> (Vec<u64>, Vec<String>) {
    let mut log = Vec::new();
    // Pass 1: the filter.
    let mut kept: Vec<u64> = vec![];
    for &item in &s.items {
        log.push(format!("attr:{item}:zen-empty-tab"));
        if !s.empty_tabs.contains(&item) {
            kept.push(item);
        }
    }
    // Pass 2: the map.
    let mut out: Vec<u64> = vec![];
    for &item in &kept {
        log.push(format!("istg:{item}"));
        if s.tab_groups.contains(&item) {
            log.push(format!("first:{item}"));
            out.push(
                s.first_children
                    .iter()
                    .find(|(x, _)| *x == item)
                    .map(|(_, v)| *v)
                    .unwrap_or(0),
            );
            continue;
        }
        log.push(format!("istgl:{item}"));
        if s.tab_group_labels.contains(&item) {
            log.push(format!("gread:{item}"));
            let g = s
                .groups_of
                .iter()
                .find(|(x, _)| *x == item)
                .and_then(|(_, v)| *v);
            if let Some(group) = g {
                log.push(format!("attr:{group}:split-view-group"));
                if s.sg_groups.contains(&group) {
                    out.push(group);
                    continue;
                }
            }
            log.push(format!("parent:{item}"));
            out.push(
                s.parents
                    .iter()
                    .find(|(x, _)| *x == item)
                    .map(|(_, v)| *v)
                    .unwrap_or(0),
            );
            continue;
        }
        out.push(item);
    }
    (out, log)
}

#[test]
fn unit_filter_pass_literal() {
    // P6: the zen-empty-tab items are DROPPED (the VERBATIM
    // literal — the log shows it) and NEVER reach the map.
    let s = Scen {
        items: vec![1, 2, 3],
        empty_tabs: vec![2],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![],
        groups_of: vec![],
        sg_groups: vec![],
        parents: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![1, 3]);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"attr:2:zen-empty-tab".to_string()));
    assert!(!rec.iter().any(|e| e.starts_with("istg:2")));
}

#[test]
fn unit_map_tab_group_first_child() {
    // P7 arm 1: isTabGroup → firstChild; the group/parent reads
    // NEVER fire for it.
    let s = Scen {
        items: vec![1],
        empty_tabs: vec![],
        tab_groups: vec![1],
        first_children: vec![(1, 10)],
        tab_group_labels: vec![],
        groups_of: vec![],
        sg_groups: vec![],
        parents: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![10]);
    let rec = log.borrow().clone();
    assert!(!rec.iter().any(|e| e.starts_with("gread:")));
    assert!(!rec.iter().any(|e| e.starts_with("parent:")));
}

#[test]
fn unit_map_label_split_view_group() {
    // P7 arm 2a: isTabGroupLabel + the group WITH split-view-group
    // → the GROUP replaces the item.
    let s = Scen {
        items: vec![3],
        empty_tabs: vec![],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![3],
        groups_of: vec![(3, Some(30))],
        sg_groups: vec![30],
        parents: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![30]);
    assert!(log
        .borrow()
        .contains(&"attr:30:split-view-group".to_string()));
}

#[test]
fn unit_map_label_without_attribute_parent() {
    // P7 arm 2b: the label's group WITHOUT the attribute →
    // parentElement.
    let s = Scen {
        items: vec![4],
        empty_tabs: vec![],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![4],
        groups_of: vec![(4, Some(40))],
        sg_groups: vec![30], // 40 does NOT carry it
        parents: vec![(4, 41)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![41]);
}

#[test]
fn unit_map_label_absent_group_parent() {
    // The absent group (undefined → None): the attribute probe
    // NEVER fires → the parentElement arm.
    let s = Scen {
        items: vec![5],
        empty_tabs: vec![],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![5],
        groups_of: vec![],
        sg_groups: vec![],
        parents: vec![(5, 51)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![51]);
    assert!(!log.borrow().iter().any(|e| e.contains("split-view-group")));
}

#[test]
fn unit_map_identity_arm() {
    // Neither isTabGroup nor isTabGroupLabel → the item as-is.
    let s = Scen {
        items: vec![7],
        empty_tabs: vec![],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![],
        groups_of: vec![],
        sg_groups: vec![],
        parents: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![7]);
}

#[test]
fn unit_two_pass_order() {
    // P8: the filter pass COMPLETES (all items) before ANY map
    // read (the JS array-method order).
    let s = Scen {
        items: vec![1, 2, 3],
        empty_tabs: vec![2],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![],
        groups_of: vec![],
        sg_groups: vec![],
        parents: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let _ = run(&s, &log);
    let rec = log.borrow().clone();
    // The three filter reads come FIRST, then the map reads.
    let first_map_pos = rec
        .iter()
        .position(|e| e.starts_with("istg:"))
        .expect("map read");
    let last_filter_pos = rec
        .iter()
        .rposition(|e| e.starts_with("attr:") && e.ends_with(":zen-empty-tab"))
        .expect("filter read");
    assert!(last_filter_pos < first_map_pos, "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix against the independent two-pass
    // reference (results AND seam order).
    let scenarios = vec![
        Scen {
            items: vec![],
            empty_tabs: vec![],
            tab_groups: vec![],
            first_children: vec![],
            tab_group_labels: vec![],
            groups_of: vec![],
            sg_groups: vec![],
            parents: vec![],
        },
        Scen {
            items: vec![1, 2, 3, 4, 5],
            empty_tabs: vec![2],
            tab_groups: vec![1],
            first_children: vec![(1, 10)],
            tab_group_labels: vec![3, 4],
            groups_of: vec![(3, Some(30)), (4, Some(40))],
            sg_groups: vec![30],
            parents: vec![(4, 41)],
        },
        Scen {
            items: vec![6, 7],
            empty_tabs: vec![6, 7],
            tab_groups: vec![6],
            first_children: vec![(6, 60)],
            tab_group_labels: vec![],
            groups_of: vec![],
            sg_groups: vec![],
            parents: vec![],
        },
    ];
    for (i, s) in scenarios.iter().enumerate() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(s, &log);
        let (want, want_log) = reference(s);
        assert_eq!(got, want, "scenario {i}: {s:?}");
        assert_eq!(*log.borrow(), want_log, "log scenario {i}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        items: vec![1, 2, 3, 4],
        empty_tabs: vec![2],
        tab_groups: vec![1],
        first_children: vec![(1, 10)],
        tab_group_labels: vec![3],
        groups_of: vec![(3, Some(30))],
        sg_groups: vec![30],
        parents: vec![],
    };
    let (want, want_log) = reference(&s);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, &log);
        assert_eq!(got, want, "i={i}");
        assert_eq!(*log.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_and_verbatim_literals() {
    // The handles are OPAQUE (u64::MAX travels verbatim); the TWO
    // attribute literals are the port's VERBATIM ("zen-empty-tab",
    // "split-view-group" — the log proves both).
    let s = Scen {
        items: vec![u64::MAX, u64::MAX - 1],
        empty_tabs: vec![u64::MAX - 1],
        tab_groups: vec![],
        first_children: vec![],
        tab_group_labels: vec![u64::MAX],
        groups_of: vec![(u64::MAX, Some(u64::MAX))],
        sg_groups: vec![u64::MAX],
        parents: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![u64::MAX]);
    let rec = log.borrow().clone();
    assert!(rec.contains(&format!("attr:{}:split-view-group", u64::MAX)));
    assert!(rec.contains(&format!("attr:{}:zen-empty-tab", u64::MAX - 1)));
}
