// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_FolderGrouped(event)` —
// `src/zen/folders/ZenFolders.mjs:364` (Q1123): the
// FOLDER-GROUPING handler — the grouped counterpart of
// on_folder_ungrouped (Q1124 — FAMILY PAIR: both check
// _sessionRestoring FIRST; the session branch of THIS port
// queues the relayout, the sibling returns with ZERO effects).
// The collapsible guard is the Q1111 REAL port (composed
// directly); the queue seam is the Q1133 method. Pins from
// probe b143_probe.js P1/P5/P5b/P6 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:364 — the queue row Q1123 (exact line, no
// ranges; siblings are name-only per the B138 lesson).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::{on_folder_grouped, on_folder_ungrouped};

/// The scenario — every seam input in one place.
struct Scen {
    parent: u64,
    folder: u64,
    session: bool,
    tag: String,
    root_most: Option<u64>,
    active_groups: Vec<u64>,
    is_split: bool,
    parent_tabs: Vec<u64>,
    folder_tabs: Vec<u64>,
    indices: Vec<(u64, u64)>,
    creating: bool,
}

fn base() -> Scen {
    Scen {
        parent: 10,
        folder: 11,
        session: false,
        tag: "zen-folder".to_string(),
        root_most: None,
        active_groups: vec![],
        is_split: false,
        parent_tabs: vec![],
        folder_tabs: vec![],
        indices: vec![],
        creating: false,
    }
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
    on_folder_grouped(
        s.parent,
        s.folder,
        s.session,
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("tag:{}:{}", g, s.tag));
                s.tag.clone()
            }
        },
        {
            let l = Rc::clone(log);
            move |p| {
                l.borrow_mut().push(format!("rootMost:{}", p));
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
            move |p| {
                l.borrow_mut().push(format!("agroups:{}", p));
                s.active_groups.clone()
            }
        },
        {
            let l = Rc::clone(log);
            move |f, a| {
                l.borrow_mut().push(format!("has:{}:{}", f, a));
                s.is_split && a == "split-view-group"
            }
        },
        {
            let l = Rc::clone(log);
            move |p| {
                l.borrow_mut().push(format!("atabs:{}", p));
                s.parent_tabs.clone()
            }
        },
        {
            let l = Rc::clone(log);
            move |f| {
                l.borrow_mut().push(format!("ftabs:{}", f));
                s.folder_tabs.clone()
            }
        },
        { move |t| idx(s, t) },
        {
            let l = Rc::clone(log);
            move |p, v| {
                l.borrow_mut().push(format!("setatabs:{}:{}", p, csv(&v)));
            }
        },
        {
            let l = Rc::clone(log);
            move |p| {
                l.borrow_mut().push(format!("creating:{}", p));
                s.creating
            }
        },
        {
            let l = Rc::clone(log);
            move |p, v| {
                l.borrow_mut().push(format!("setCollapsed:{}:{}", p, v));
            }
        },
    );
}

/// Independent reference (the JS statement order of
/// `on_FolderGrouped`): the session branch (tag probe →
/// guard → rootMost → queue → UNCONDITIONAL return) XOR the
/// normal branch (guard → activeGroups → the UNCONDITIONAL
/// split-view read → merge parent-FIRST → write-back →
/// creating guard → collapsed write).
fn reference(s: &Scen) -> Vec<String> {
    let mut rec = vec![format!("tag:{}:{}", s.parent, s.tag)];
    let collapsible = s.tag.to_lowercase() == "zen-workspace-collapsible-pins";
    if s.session {
        if !collapsible {
            rec.push(format!("rootMost:{}", s.parent));
            if let Some(r) = s.root_most {
                rec.push(format!("queue:{}", r));
            }
        }
        return rec;
    }
    if collapsible {
        return rec;
    }
    rec.push(format!("agroups:{}", s.parent));
    let is_active = !s.active_groups.is_empty();
    rec.push(format!("has:{}:split-view-group", s.folder));
    if is_active && s.is_split {
        let mut merged: Vec<u64> = Vec::new();
        for t in s.parent_tabs.iter().chain(s.folder_tabs.iter()) {
            if !merged.contains(t) {
                merged.push(*t);
            }
        }
        merged.sort_by(|a, b| idx(s, *a).cmp(&idx(s, *b)));
        rec.push(format!("atabs:{}", s.parent));
        rec.push(format!("ftabs:{}", s.folder));
        rec.push(format!("setatabs:{}:{}", s.parent, csv(&merged)));
    }
    rec.push(format!("creating:{}", s.parent));
    if !s.creating {
        rec.push(format!("setCollapsed:{}:{}", s.parent, is_active));
    }
    rec
}

#[test]
fn unit_session_branch_queues_relayout() {
    // P1a: session + NOT collapsible + rootMost present →
    // queue fires; the normal-branch effects are ZERO
    // (agroups/has/setatabs/creating/setCollapsed ABSENT).
    let mut s = base();
    s.session = true;
    s.root_most = Some(77);
    s.active_groups = vec![30]; // would trigger the loop — must NOT
    s.is_split = true; // would trigger the merge — must NOT
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "tag:10:zen-folder".to_string(),
            "rootMost:10".to_string(),
            "queue:77".to_string(),
        ]
    );
}

#[test]
fn unit_session_branch_collapsible_no_queue() {
    // P1b: session + collapsible → the guard !collapsible
    // FAILS → no rootMost probe, no queue; still returns.
    let mut s = base();
    s.session = true;
    s.tag = "zen-workspace-collapsible-pins".to_string();
    s.root_most = Some(77);
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["tag:10:zen-workspace-collapsible-pins".to_string()]
    );
}

#[test]
fn unit_session_branch_no_root_no_queue() {
    // P1c: session + NOT collapsible + rootMost None → the
    // truthiness guard skips the queue.
    let mut s = base();
    s.session = true;
    s.root_most = None;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["tag:10:zen-folder".to_string(), "rootMost:10".to_string()]
    );
}

#[test]
fn unit_guard_collapsible_normal_return() {
    // P2: the normal-branch guard — collapsible parent
    // RETURNS with ZERO further effects.
    let mut s = base();
    s.tag = "zen-workspace-collapsible-pins".to_string();
    s.active_groups = vec![30];
    s.is_split = true;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec!["tag:10:zen-workspace-collapsible-pins".to_string()]
    );
}

#[test]
fn unit_merge_write_back_order() {
    // P3: active && split → atabs read, ftabs read, merged
    // (parent FIRST — first-occurrence), sorted, write-back
    // (FIXED order); then creating + setCollapsed(true).
    let mut s = base();
    s.active_groups = vec![30];
    s.is_split = true;
    s.parent_tabs = vec![20, 21];
    s.folder_tabs = vec![22, 20]; // 20 duplicates the parent side
    s.indices = vec![(20, 5), (21, 30), (22, 10)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "tag:10:zen-folder".to_string(),
            "agroups:10".to_string(),
            "has:11:split-view-group".to_string(),
            "atabs:10".to_string(),
            "ftabs:11".to_string(),
            "setatabs:10:20,22,21".to_string(),
            "creating:10".to_string(),
            "setCollapsed:10:true".to_string(),
        ]
    );
}

#[test]
fn unit_dedup_first_occurrence() {
    // P5 (probe): the SAME handle in both arrays collapses to
    // its FIRST occurrence (the parent side — merge order
    // parent FIRST).
    let mut s = base();
    s.active_groups = vec![30];
    s.is_split = true;
    s.parent_tabs = vec![20];
    s.folder_tabs = vec![20];
    s.indices = vec![(20, 5)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert!(log.borrow().contains(&"setatabs:10:20".to_string()));
}

#[test]
fn unit_unconditional_reads_and_false_collapsed() {
    // P4a: activeGroups EMPTY → the split-view read STILL
    // FIRES (the JS const — no short-circuit before the &&);
    // no merge write; P4b: setCollapsed carries the FALSE
    // literal (isActiveFolder false — the bool PERSISTS);
    // P4c: active but NOT split → no merge write,
    // setCollapsed(true).
    let mut s = base();
    s.active_groups = vec![];
    s.is_split = true;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"has:11:split-view-group".to_string()));
    assert!(!rec.iter().any(|e| e.starts_with("atabs")));
    assert!(rec.contains(&"setCollapsed:10:false".to_string()));
    let mut s2 = base();
    s2.active_groups = vec![30];
    s2.is_split = false;
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, &log2);
    let rec2 = log2.borrow().clone();
    assert!(rec2.contains(&"has:11:split-view-group".to_string()));
    assert!(!rec2.iter().any(|e| e.starts_with("setatabs")));
    assert!(rec2.contains(&"setCollapsed:10:true".to_string()));
}

#[test]
fn unit_creating_guard() {
    // P6: creating=true → the collapsed write is SKIPPED
    // (everything else still runs); creating=false → write.
    let mut s = base();
    s.active_groups = vec![30];
    s.is_split = true;
    s.creating = true;
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"creating:10".to_string()));
    assert!(!rec.iter().any(|e| e.starts_with("setCollapsed")));
    let mut s2 = base();
    s2.active_groups = vec![]; // isActiveFolder FALSE → the write
    s2.creating = false; // carries the FALSE literal
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, &log2);
    assert!(log2.borrow().contains(&"setCollapsed:10:false".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The preset matrix against the independent reference.
    let mut scenarios: Vec<Scen> = vec![];
    // P0: the plain path (no active groups — false collapsed).
    scenarios.push(base());
    // P1: the session paths.
    let mut se = base();
    se.session = true;
    se.root_most = Some(77);
    scenarios.push(se);
    let mut se2 = base();
    se2.session = true;
    se2.tag = "zen-workspace-collapsible-pins".to_string();
    se2.root_most = Some(77);
    scenarios.push(se2);
    let mut se3 = base();
    se3.session = true;
    scenarios.push(se3); // no root
    let mut se4 = base();
    se4.session = true;
    se4.root_most = Some(77);
    se4.active_groups = vec![30]; // normal effects must stay ZERO
    se4.is_split = true;
    scenarios.push(se4);
    // P2: the normal guard.
    let mut g = base();
    g.tag = "zen-workspace-collapsible-pins".to_string();
    scenarios.push(g);
    // P3: the merge paths.
    let mut m = base();
    m.active_groups = vec![30];
    m.is_split = true;
    m.parent_tabs = vec![20, 21];
    m.folder_tabs = vec![22, 20];
    m.indices = vec![(20, 5), (21, 30), (22, 10)];
    scenarios.push(m);
    let mut m2 = base();
    m2.active_groups = vec![30];
    scenarios.push(m2); // not split
    let mut m3 = base();
    m3.is_split = true;
    scenarios.push(m3); // not active
    let mut m4 = base();
    m4.active_groups = vec![30];
    m4.is_split = true;
    m4.creating = true;
    scenarios.push(m4);
    let mut m5 = base();
    m5.active_groups = vec![30];
    m5.is_split = true;
    m5.parent_tabs = vec![21, 20];
    m5.folder_tabs = vec![20, 22];
    m5.indices = vec![(20, 5), (21, 30), (22, 10)];
    scenarios.push(m5); // dedup + sort
    for (i, s) in scenarios.iter().enumerate() {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(s, &log);
        assert_eq!(
            log.borrow().clone(),
            reference(s),
            "scenario {i}: parent={} folder={} session={} tag={:?} split={} creating={}",
            s.parent,
            s.folder,
            s.session,
            s.tag,
            s.is_split,
            s.creating
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical record each time.
    let mut s = base();
    s.session = true;
    s.root_most = Some(77);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, &log);
        assert_eq!(log.borrow().clone(), reference(&s), "i={i}");
    }
}

#[test]
fn security_handles_opaque_literal_fixed() {
    // P8: the handles are OPAQUE (u64::MAX travels verbatim);
    // the attribute name is a FIXED literal (the port owns
    // it — VERBATIM); the collapsed literal is the persisted
    // bool (true — active + split).
    let mut s = base();
    s.parent = u64::MAX;
    s.folder = u64::MAX;
    s.active_groups = vec![30];
    s.is_split = true;
    s.parent_tabs = vec![u64::MAX];
    s.folder_tabs = vec![u64::MAX];
    s.indices = vec![(u64::MAX, 1)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("tag:{}:zen-folder", u64::MAX),
            format!("agroups:{}", u64::MAX),
            format!("has:{}:split-view-group", u64::MAX),
            format!("atabs:{}", u64::MAX),
            format!("ftabs:{}", u64::MAX),
            format!("setatabs:{}:{}", u64::MAX, u64::MAX),
            format!("creating:{}", u64::MAX),
            format!("setCollapsed:{}:true", u64::MAX),
        ]
    );
}

#[test]
fn family_link_ungrouped_session_symmetry() {
    // The FAMILY PAIR with on_folder_ungrouped (Q1124): BOTH
    // check _sessionRestoring FIRST — the session branch of
    // THIS port queues the relayout (tag probe + rootMost +
    // queue); the sibling's session guard returns with ZERO
    // effects (no tabs-read, no animate-unload).
    let log = Rc::new(RefCell::new(Vec::new()));
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let l3 = Rc::clone(&log);
    on_folder_grouped(
        10,
        11,
        true, // session_restoring
        move |g| {
            l1.borrow_mut().push(format!("tag:{}:{}", g, "zen-folder"));
            "zen-folder".to_string()
        },
        move |p| {
            l2.borrow_mut().push(format!("rootMost:{}", p));
            Some(77)
        },
        move |r| {
            l3.borrow_mut().push(format!("queue:{}", r));
        },
        |_| vec![],
        |_, _| false,
        |_| vec![],
        |_| vec![],
        |_| 0,
        |_, _| {},
        |_| false,
        |_, _| {},
    );
    let l4 = Rc::clone(&log);
    on_folder_ungrouped(
        10,
        11,
        true, // session_restoring — the guard RETURNS
        move |_| {
            l4.borrow_mut().push("tabs-read".to_string());
            vec![]
        },
        |_, _, _| {},
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "tag:10:zen-folder".to_string(),
            "rootMost:10".to_string(),
            "queue:77".to_string(),
        ],
        "the sibling added ZERO effects"
    );
}
