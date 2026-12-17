// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_TabGrouped(event)` —
// `src/zen/folders/ZenFolders.mjs:322` (Q1122): the
// TAB-GROUPING handler — the largest of the family (size 41):
// the collapsible-pins guard (the Q1111 REAL port composed
// directly), the pinned copy, the activeGroups loop (Set-dedup
// merge + stable index sort + write-back + the Q1159
// indentation seam), the GROUP-level attribute swap (the same
// direction as the Q1128 family pair), the session branch
// (owner ternary + the Q1133 method seam) and the else-if
// collapsed refresh. Family imports: queue_collapsed_relayout
// (Q1133 — the real port wired as the family test). Pins from
// probe b143_probe.js P1–P7b (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:322 — the queue row Q1122 (exact line, no
// ranges; siblings are name-only per the B138 lesson).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_tab_grouped, queue_collapsed_relayout};

/// The scenario — every seam input in one place.
struct Scen {
    tab: u64,
    group: Option<u64>,
    tag: String,
    tab_pinned: bool,
    active_groups: Vec<u64>,
    folder_tabs: Vec<(u64, Vec<u64>)>,
    indices: Vec<(u64, u64)>,
    attrs: Vec<(u64, String)>,
    session: bool,
    is_zen_folder: bool,
    group_group: Option<u64>,
    root_most: Option<u64>,
    collapsed: bool,
    is_live: bool,
    creating: bool,
    has_active: bool,
}

fn base() -> Scen {
    Scen {
        tab: 5,
        group: Some(6),
        tag: "zen-folder".to_string(),
        tab_pinned: false,
        active_groups: vec![],
        folder_tabs: vec![],
        indices: vec![],
        attrs: vec![],
        session: false,
        is_zen_folder: false,
        group_group: None,
        root_most: None,
        collapsed: false,
        is_live: false,
        creating: false,
        has_active: false,
    }
}

fn folder_tabs_of(s: &Scen, f: u64) -> Vec<u64> {
    s.folder_tabs
        .iter()
        .find(|(x, _)| *x == f)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
}

fn idx(s: &Scen, t: u64) -> u64 {
    s.indices
        .iter()
        .find(|(x, _)| *x == t)
        .map(|(_, i)| *i)
        .unwrap_or(0)
}

fn csv(v: &[u64]) -> String {
    v.iter()
        .map(|t| t.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Run the port; every seam effect lands in `log` (a separate
/// Rc::clone per closure — the B142 E0382 lesson).
fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) {
    on_tab_grouped(
        s.tab,
        {
            let l = Rc::clone(log);
            move |t| {
                l.borrow_mut().push(format!("grp:{}", t));
                s.group
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("tag:{}:{}", g, s.tag));
                s.tag.clone()
            }
        },
        {
            let l = Rc::clone(log);
            move |t| {
                l.borrow_mut().push(format!("pinRead:{}", t));
                s.tab_pinned
            }
        },
        {
            let l = Rc::clone(log);
            move |g, v| {
                l.borrow_mut().push(format!("pinSet:{}:{}", g, v));
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("agroups:{}", g));
                s.active_groups.clone()
            }
        },
        {
            let l = Rc::clone(log);
            move |f| {
                l.borrow_mut().push(format!("atabs:{}", f));
                folder_tabs_of(s, f)
            }
        },
        {
            let l = Rc::clone(log);
            move |f, v| {
                l.borrow_mut().push(format!("setatabs:{}:{}", f, csv(&v)));
            }
        },
        { move |t| idx(s, t) },
        {
            let l = Rc::clone(log);
            move |tabs, f, v| {
                l.borrow_mut()
                    .push(format!("indent:[{}]:{}:{}", csv(&tabs), f, v));
            }
        },
        {
            let l = Rc::clone(log);
            move |g, a| {
                l.borrow_mut().push(format!("has:{}:{}", g, a));
                if a == "has-active" {
                    s.has_active
                } else {
                    s.attrs.contains(&(g, a.to_string()))
                }
            }
        },
        {
            let l = Rc::clone(log);
            move |g, a| {
                l.borrow_mut().push(format!("rm:{}:{}", g, a));
            }
        },
        {
            let l = Rc::clone(log);
            move |g, a, v| {
                l.borrow_mut().push(format!("set:{}:{}:{}", g, a, v));
            }
        },
        s.session,
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("zen:{}", g));
                s.is_zen_folder
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("ggrp:{}", g));
                s.group_group
            }
        },
        {
            let l = Rc::clone(log);
            move |o| {
                l.borrow_mut().push(format!("rootMost:{}", o));
                s.root_most
            }
        },
        {
            let l = Rc::clone(log);
            move |r| {
                l.borrow_mut().push(format!("queue:{}", r));
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("collapsed:{}", g));
                s.collapsed
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("live:{}", g));
                s.is_live
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("creating:{}", g));
                s.creating
            }
        },
        {
            let l = Rc::clone(log);
            move |g, v| {
                l.borrow_mut().push(format!("setCollapsed:{}:{}", g, v));
            }
        },
    );
}

/// Independent reference (the JS statement order of
/// `on_TabGrouped`): group read → collapsible guard (None →
/// false, then the B126 no-op) → pinned copy → activeGroups
/// loop (folder tabs ++ [tab], first-occurrence dedup, stable
/// index sort, write-back, indentation) → the attribute swap
/// (&& short-circuit in order) → session XOR else-if.
fn reference(s: &Scen) -> Vec<String> {
    let mut rec = vec![format!("grp:{}", s.tab)];
    let group = match s.group {
        None => return rec,
        Some(g) => g,
    };
    rec.push(format!("tag:{}:{}", group, s.tag));
    if s.tag.to_lowercase() == "zen-workspace-collapsible-pins" {
        return rec;
    }
    rec.push(format!("pinRead:{}", s.tab));
    rec.push(format!("pinSet:{}:{}", group, s.tab_pinned));
    rec.push(format!("agroups:{}", group));
    if !s.active_groups.is_empty() {
        for &folder in &s.active_groups {
            rec.push(format!("atabs:{}", folder));
            let mut merged: Vec<u64> = Vec::new();
            let start = folder_tabs_of(s, folder);
            for t in start.into_iter().chain(std::iter::once(s.tab)) {
                if !merged.contains(&t) {
                    merged.push(t);
                }
            }
            merged.sort_by(|a, b| idx(s, *a).cmp(&idx(s, *b)));
            rec.push(format!("setatabs:{}:{}", folder, csv(&merged)));
            rec.push(format!("indent:[{}]:{}:true", s.tab, folder));
        }
    }
    rec.push(format!("has:{}:split-view-group", group));
    if s.attrs.contains(&(group, "split-view-group".to_string())) {
        rec.push(format!("has:{}:zen-pinned-changed", group));
        if s.attrs.contains(&(group, "zen-pinned-changed".to_string())) {
            rec.push(format!("rm:{}:zen-pinned-changed", group));
            rec.push(format!("set:{}:had-zen-pinned-changed:true", group));
        }
    }
    if s.session {
        rec.push(format!("zen:{}", group));
        let owner = if s.is_zen_folder {
            Some(group)
        } else {
            rec.push(format!("ggrp:{}", group));
            s.group_group
        };
        if let Some(o) = owner {
            rec.push(format!("rootMost:{}", o));
            if let Some(r) = s.root_most {
                rec.push(format!("queue:{}", r));
            }
        }
    } else {
        rec.push(format!("collapsed:{}", group));
        if s.collapsed {
            rec.push(format!("live:{}", group));
            if !s.is_live {
                rec.push(format!("creating:{}", group));
                if !s.creating {
                    rec.push(format!("has:{}:has-active", group));
                    rec.push(format!("setCollapsed:{}:{}", group, s.has_active));
                }
            }
        }
    }
    rec
}

#[test]
fn unit_guard_collapsible_pins_zero_effects() {
    // P2a: the Q1111 guard — the collapsible tag RETURNS with
    // ZERO effects (only the group read + the tag probe).
    let mut s = base();
    s.tag = "zen-workspace-collapsible-pins".to_string();
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "grp:5".to_string(),
            "tag:6:zen-workspace-collapsible-pins".to_string()
        ]
    );
    // P2b: case-insensitive — the port lowercases (ASCII
    // caveat, B139); the guard still fires.
    let mut s2 = base();
    s2.tag = "ZEN-WORKSPACE-COLLAPSIBLE-PINS".to_string();
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, &log2);
    assert_eq!(
        log2.borrow().clone(),
        vec![
            "grp:5".to_string(),
            "tag:6:ZEN-WORKSPACE-COLLAPSIBLE-PINS".to_string()
        ]
    );
}

#[test]
fn unit_absent_group_noop() {
    // P3: the B126 contract — group None: the guard is false
    // (the REAL Q1111 port returns false for None WITHOUT the
    // tag probe), then the direct dereference would THROW in
    // JS (latent) — the port is TOTAL-by-contract: no-op.
    let mut s = base();
    s.group = None;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(log.borrow().clone(), vec!["grp:5".to_string()]);
}

#[test]
fn unit_pinned_copy_both_literals() {
    // P4a/P4b: group.pinned = tab.pinned — the copy carries
    // BOTH literals (read BEFORE the write — FIXED order).
    for pinned in [false, true] {
        let mut s = base();
        s.tab_pinned = pinned;
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        assert_eq!(
            log.borrow().clone(),
            vec![
                "grp:5".to_string(),
                "tag:6:zen-folder".to_string(),
                format!("pinRead:{}", 5),
                format!("pinSet:{}:{}", 6, pinned),
                "agroups:6".to_string(),
                "has:6:split-view-group".to_string(),
                "collapsed:6".to_string(),
            ]
        );
    }
}

#[test]
fn unit_active_groups_loop_order() {
    // P1: the loop per folder — atabs read, merged (tab LAST,
    // sorted), write-back, THEN indentation (FIXED order);
    // folders iterate in activeGroups order.
    let mut s = base();
    s.active_groups = vec![30, 31];
    s.folder_tabs = vec![(30, vec![33, 32]), (31, vec![])];
    s.indices = vec![(5, 20), (32, 10), (33, 30), (34, 40)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    let expected_mid = vec![
        "agroups:6".to_string(),
        "atabs:30".to_string(),
        "setatabs:30:32,5,33".to_string(),
        "indent:[5]:30:true".to_string(),
        "atabs:31".to_string(),
        "setatabs:31:5".to_string(),
        "indent:[5]:31:true".to_string(),
    ];
    assert_eq!(
        &rec[4..4 + expected_mid.len()],
        &expected_mid[..],
        "rec={rec:?}"
    );
}

#[test]
fn unit_dedup_identity() {
    // P1c: the tab ALREADY in folder.activeTabs — Set-dedup by
    // IDENTITY (the same u64 handle): no duplicate in merged.
    let mut s = base();
    s.active_groups = vec![30];
    s.folder_tabs = vec![(30, vec![7, 5, 8])]; // 5 = the tab
    s.indices = vec![(5, 20), (7, 10), (8, 30)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert!(log.borrow().contains(&"setatabs:30:7,5,8".to_string()));
}

#[test]
fn unit_swap_both_attrs_order() {
    // P6a: BOTH attributes — remove THEN set (FIXED order,
    // VERBATIM literals); P6b: only split-view-group — the
    // && short-circuit leaves the second read false, no swap;
    // P6c: split-view-group absent — the second read is
    // SKIPPED entirely.
    let mut s = base();
    s.attrs = vec![
        (6, "split-view-group".to_string()),
        (6, "zen-pinned-changed".to_string()),
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "grp:5".to_string(),
            "tag:6:zen-folder".to_string(),
            "pinRead:5".to_string(),
            "pinSet:6:false".to_string(),
            "agroups:6".to_string(),
            "has:6:split-view-group".to_string(),
            "has:6:zen-pinned-changed".to_string(),
            "rm:6:zen-pinned-changed".to_string(),
            "set:6:had-zen-pinned-changed:true".to_string(),
            "collapsed:6".to_string(),
        ]
    );
    let mut s2 = base();
    s2.attrs = vec![(6, "split-view-group".to_string())];
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, &log2);
    let rec2 = log2.borrow().clone();
    assert!(rec2.contains(&"has:6:zen-pinned-changed".to_string()));
    assert!(!rec2.contains(&"rm:6:zen-pinned-changed".to_string()));
    let mut s3 = base();
    s3.attrs = vec![(6, "zen-pinned-changed".to_string())];
    let log3 = Rc::new(RefCell::new(Vec::new()));
    run(&s3, &log3);
    let rec3 = log3.borrow().clone();
    assert_eq!(
        rec3.iter().filter(|e| e.starts_with("has:6:")).count(),
        1,
        "short-circuit: rec3={rec3:?}"
    );
}

#[test]
fn unit_session_branch_owner_paths() {
    // P7a: isZenFolder → owner = the group itself (the nested
    // read is SKIPPED); P7b: else the nested group.group;
    // P7c: owner None → no rootMost probe, no queue; P7d:
    // rootMost None → no queue. The else-if branch is
    // EXCLUSIVE (no collapsed reads in ANY session run).
    let mut s = base();
    s.session = true;
    s.is_zen_folder = true;
    s.root_most = Some(77);
    s.collapsed = true; // must NOT matter — session branch wins
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "grp:5".to_string(),
            "tag:6:zen-folder".to_string(),
            "pinRead:5".to_string(),
            "pinSet:6:false".to_string(),
            "agroups:6".to_string(),
            "has:6:split-view-group".to_string(),
            "zen:6".to_string(),
            "rootMost:6".to_string(),
            "queue:77".to_string(),
        ]
    );
    let mut s2 = base();
    s2.session = true;
    s2.is_zen_folder = false;
    s2.group_group = Some(9);
    s2.root_most = Some(77);
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, &log2);
    let rec2 = log2.borrow().clone();
    assert!(rec2.contains(&"ggrp:6".to_string()));
    assert!(rec2.contains(&"rootMost:9".to_string()));
    assert!(rec2.contains(&"queue:77".to_string()));
    let mut s3 = base();
    s3.session = true;
    s3.is_zen_folder = false;
    s3.group_group = None; // owner None
    s3.root_most = Some(77);
    let log3 = Rc::new(RefCell::new(Vec::new()));
    run(&s3, &log3);
    let rec3 = log3.borrow().clone();
    assert!(!rec3.contains(&"rootMost:6".to_string()));
    assert!(!rec3.iter().any(|e| e.starts_with("queue:")));
    let mut s4 = base();
    s4.session = true;
    s4.is_zen_folder = true;
    s4.root_most = None;
    let log4 = Rc::new(RefCell::new(Vec::new()));
    run(&s4, &log4);
    let rec4 = log4.borrow().clone();
    assert!(rec4.contains(&"rootMost:6".to_string()));
    assert!(!rec4.iter().any(|e| e.starts_with("queue:")));
}

#[test]
fn unit_else_if_branch_and_short_circuits() {
    // P8a: collapsed && !live && !creating → collapsed =
    // hasAttribute("has-active") — the attribute VALUE is the
    // written literal (true AND false); P8b: collapsed=false
    // short-circuits (no live/creating reads); P8c:
    // live=true short-circuits (no creating read); P8d:
    // creating=true → no write.
    let mut s = base();
    s.collapsed = true;
    s.has_active = true;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"collapsed:6".to_string()));
    assert!(rec.contains(&"live:6".to_string()));
    assert!(rec.contains(&"creating:6".to_string()));
    assert!(rec.contains(&"has:6:has-active".to_string()));
    assert!(rec.contains(&"setCollapsed:6:true".to_string()));
    let mut s_false = base();
    s_false.collapsed = true;
    s_false.has_active = false;
    let log_f = Rc::new(RefCell::new(Vec::new()));
    run(&s_false, &log_f);
    assert!(log_f.borrow().contains(&"setCollapsed:6:false".to_string()));
    let mut s2 = base();
    s2.collapsed = false;
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, &log2);
    let rec2 = log2.borrow().clone();
    assert_eq!(
        rec2.iter()
            .filter(|e| e.starts_with("collapsed")
                || e.starts_with("live")
                || e.starts_with("creating"))
            .count(),
        1,
        "short-circuit after collapsed=false: rec2={rec2:?}"
    );
    let mut s3 = base();
    s3.collapsed = true;
    s3.is_live = true;
    let log3 = Rc::new(RefCell::new(Vec::new()));
    run(&s3, &log3);
    let rec3 = log3.borrow().clone();
    assert!(!rec3.contains(&"creating:6".to_string()));
    let mut s4 = base();
    s4.collapsed = true;
    s4.creating = true;
    let log4 = Rc::new(RefCell::new(Vec::new()));
    run(&s4, &log4);
    let rec4 = log4.borrow().clone();
    assert!(!rec4.iter().any(|e| e.starts_with("setCollapsed")));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The preset matrix against the independent reference.
    let mut scenarios: Vec<Scen> = vec![];
    // P0: the plain path (pinned copy only).
    scenarios.push(base());
    // P1: the collapsible guard + the case variant.
    let mut g = base();
    g.tag = "zen-workspace-collapsible-pins".to_string();
    scenarios.push(g);
    // P2: the absent group.
    let mut n = base();
    n.group = None;
    scenarios.push(n);
    // P3: the active loop (2 folders, dedup, sort).
    let mut a = base();
    a.active_groups = vec![30, 31];
    a.folder_tabs = vec![(30, vec![33, 5, 32]), (31, vec![])];
    a.indices = vec![(5, 20), (32, 10), (33, 30)];
    scenarios.push(a);
    // P4: the swap — both attrs / partial / absent.
    let mut sw = base();
    sw.attrs = vec![
        (6, "split-view-group".to_string()),
        (6, "zen-pinned-changed".to_string()),
    ];
    scenarios.push(sw);
    let mut sw2 = base();
    sw2.attrs = vec![(6, "split-view-group".to_string())];
    scenarios.push(sw2);
    let mut sw3 = base();
    sw3.attrs = vec![(6, "zen-pinned-changed".to_string())];
    scenarios.push(sw3);
    // P5: the session paths.
    let mut se = base();
    se.session = true;
    se.is_zen_folder = true;
    se.root_most = Some(77);
    scenarios.push(se);
    let mut se2 = base();
    se2.session = true;
    se2.group_group = Some(9);
    se2.root_most = Some(77);
    scenarios.push(se2);
    let mut se3 = base();
    se3.session = true;
    se3.root_most = None;
    scenarios.push(se3);
    let mut se4 = base();
    se4.session = true;
    se4.is_zen_folder = false; // owner None
    scenarios.push(se4);
    // P6: the session EXCLUSIVITY (collapsed=true ignored).
    let mut se5 = base();
    se5.session = true;
    se5.collapsed = true;
    se5.root_most = Some(77);
    scenarios.push(se5);
    // P7: the else-if paths.
    let mut el = base();
    el.collapsed = true;
    el.has_active = true;
    scenarios.push(el);
    let mut el2 = base();
    el2.collapsed = true;
    scenarios.push(el2); // has_active=false
    let mut el3 = base();
    el3.collapsed = false;
    scenarios.push(el3);
    let mut el4 = base();
    el4.collapsed = true;
    el4.is_live = true;
    scenarios.push(el4);
    let mut el5 = base();
    el5.collapsed = true;
    el5.creating = true;
    scenarios.push(el5);
    // P8: the combined path (loop + swap + else-if).
    let mut combo = base();
    combo.active_groups = vec![30];
    combo.folder_tabs = vec![(30, vec![33, 5])];
    combo.indices = vec![(5, 20), (33, 30)];
    combo.attrs = vec![(6, "split-view-group".to_string())];
    combo.collapsed = true;
    combo.has_active = true;
    scenarios.push(combo);
    for (i, s) in scenarios.iter().enumerate() {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(s, &log);
        assert_eq!(
            log.borrow().clone(),
            reference(s),
            "scenario {i}: tab={:?} group={:?} tag={:?} session={} collapsed={} creating={} attrs={:?} active={:?}",
            s.tab, s.group, s.tag, s.session, s.collapsed, s.creating, s.attrs, s.active_groups
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P9: 1000 calls — the identical record each time.
    let mut s = base();
    s.active_groups = vec![30];
    s.folder_tabs = vec![(30, vec![33, 5, 32])];
    s.indices = vec![(5, 20), (32, 10), (33, 30)];
    s.attrs = vec![(6, "split-view-group".to_string())];
    s.collapsed = true;
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        assert_eq!(log.borrow().clone(), reference(&s), "i={i}");
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P10: the handles are OPAQUE (u64::MAX travels verbatim);
    // the attribute names are FIXED literals (the port owns
    // them — VERBATIM).
    let mut s = base();
    s.tab = u64::MAX;
    s.group = Some(u64::MAX);
    s.attrs = vec![
        (u64::MAX, "split-view-group".to_string()),
        (u64::MAX, "zen-pinned-changed".to_string()),
    ];
    s.collapsed = true;
    s.has_active = true;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("grp:{}", u64::MAX),
            format!("tag:{}:zen-folder", u64::MAX),
            format!("pinRead:{}", u64::MAX),
            format!("pinSet:{}:false", u64::MAX),
            format!("agroups:{}", u64::MAX),
            format!("has:{}:split-view-group", u64::MAX),
            format!("has:{}:zen-pinned-changed", u64::MAX),
            format!("rm:{}:zen-pinned-changed", u64::MAX),
            format!("set:{}:had-zen-pinned-changed:true", u64::MAX),
            format!("collapsed:{}", u64::MAX),
            format!("live:{}", u64::MAX),
            format!("creating:{}", u64::MAX),
            format!("has:{}:has-active", u64::MAX),
            format!("setCollapsed:{}:true", u64::MAX),
        ]
    );
}

#[test]
fn family_link_queue_collapsed_relayout_real_port() {
    // The queue seam wired to the REAL Q1133 port (B141 — the
    // family closure): first-add (empty queue) → rAF(flush) +
    // queue_add(collapsedRoot). The session branch of THIS
    // port feeds it.
    let log = Rc::new(RefCell::new(Vec::new()));
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let l3 = Rc::clone(&log);
    on_tab_grouped(
        5,
        |_| Some(6),
        |_| "zen-folder".to_string(),
        |_| false,
        |_, _| {},
        |_| vec![],
        |_| vec![],
        |_, _| {},
        |_| 0,
        |_, _, _| {},
        |_, _| false,
        |_, _| {},
        |_, _, _| {},
        true,     // session_restoring
        |_| true, // isZenFolder → owner = the group
        |_| None,
        |_| Some(77), // rootMostCollapsedFolder
        |root| {
            queue_collapsed_relayout(
                root,
                true, // queue empty — FIRST-ADD
                Box::new(move || {
                    l1.borrow_mut().push("flush".to_string());
                }),
                Box::new(move |f: Box<dyn FnOnce() + 'static>| {
                    l2.borrow_mut().push("raf".to_string());
                    f();
                }),
                move |g| {
                    l3.borrow_mut().push(format!("queueAdd:{}", g));
                },
            );
        },
        |_| false,
        |_| false,
        |_| false,
        |_, _| {},
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "raf".to_string(),
            "flush".to_string(),
            "queueAdd:77".to_string()
        ]
    );
}
