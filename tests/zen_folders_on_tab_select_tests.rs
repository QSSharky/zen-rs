// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async on_TabSelect(event)` —
// `src/zen/folders/ZenFolders.mjs:403` (Q1125 — size 24): the
// tab-select handler (the glance lookup + the split-view mapping
// + the guards + the collapsedRoot WHILE loop with the RE-READ).
// Pins from probe b158_probe.js S1–S9, P20–P21 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:403 — the queue row Q1125 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::on_tab_select;

/// The scenario — the lookup chains + the loop state.
#[derive(Debug)]
struct Scen {
    glance_parent: Option<u64>,
    /// The group lookup — the SAME seam serves the tab→group
    /// read AND the split-view mapping read.
    group_lookup: Vec<(u64, Option<u64>)>,
    split_view: bool,
    zen_folder: Option<u64>,
    /// The rootMostCollapsedFolder reads (the FIRST read, then
    /// the re-reads in order; absent → null).
    root_most_reads: Vec<Option<u64>>,
    animate_results: Vec<bool>,
}

impl Scen {
    fn lookup(&self, key: u64) -> Option<u64> {
        self.group_lookup
            .iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| *v)
    }
}

#[allow(clippy::too_many_arguments)]
fn run(s: &Scen, event_target: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let reads = Rc::new(RefCell::new(0usize));
    let anims = Rc::new(RefCell::new(0usize));
    on_tab_select(
        event_target,
        move |t| {
            l1.borrow_mut().push(format!("glance-parent:{t}"));
            s.glance_parent
        },
        move |t| {
            l2.borrow_mut().push(format!("group-read:{t}"));
            s.lookup(t)
        },
        move |g, attr| {
            l3.borrow_mut().push(format!("split-view-probe:{g}:{attr}"));
            s.split_view
        },
        move |g| s.zen_folder == Some(g),
        move |g| {
            let mut reads_mut = reads.borrow_mut();
            let idx = *reads_mut;
            *reads_mut += 1;
            let v = s.root_most_reads.get(idx).copied().flatten();
            drop(reads_mut);
            log.borrow_mut()
                .push(format!("root-most-read:{g}#{idx}:{v:?}"));
            v
        },
        move |root, name, value| {
            log.borrow_mut()
                .push(format!("set-attr:{root}:{name}:{value}"));
        },
        move |root| {
            let mut anims_mut = anims.borrow_mut();
            let idx = *anims_mut;
            *anims_mut += 1;
            let v = s.animate_results.get(idx).copied().unwrap_or(false);
            drop(anims_mut);
            log.borrow_mut().push(format!("animate-select:{root}:{v}"));
            v
        },
        move || {
            log.borrow_mut().push("invalidate-cached-tabs".to_string());
        },
    );
}

#[test]
fn unit_absent_tab_guard_return() {
    // S1+S2: an absent tab → group null → the guard RETURN
    // (invalidate NOT called).
    let s = Scen {
        glance_parent: None,
        group_lookup: vec![],
        split_view: false,
        zen_folder: None,
        root_most_reads: vec![],
        animate_results: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "glance-parent:7");
    // (the group read NEVER runs — the optional chaining.)
    assert!(
        !rec.iter().any(|e| e.starts_with("group-read:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e == "invalidate-cached-tabs"),
        "rec={rec:?}"
    );
}

#[test]
fn unit_split_view_mapping() {
    // S3: the split-view mapping (the attribute present → the
    // SAME seam reads the mapped group; the mapped group is the
    // zen folder).
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8)), (8, Some(9))],
        split_view: true,
        zen_folder: Some(9),
        root_most_reads: vec![None],
        animate_results: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"group-read:6".to_string()), "rec={rec:?}");
    assert!(
        rec.contains(&"split-view-probe:8:split-view-group".to_string()),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"group-read:8".to_string()), "rec={rec:?}");
    // (the mapped group 9 passes the guard → the root-most read
    // happens for 9.)
    assert!(
        rec.iter().any(|e| e.starts_with("root-most-read:9#0:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_no_split_view_no_mapped_read() {
    // S4: no split-view → the mapped group read NEVER runs.
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8)), (8, Some(9))],
        split_view: false,
        zen_folder: Some(8),
        root_most_reads: vec![None],
        animate_results: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    // (the group read happens ONCE — no second read.)
    assert_eq!(
        rec.iter().filter(|e| e.starts_with("group-read:")).count(),
        1,
        "rec={rec:?}"
    );
}

#[test]
fn unit_not_zen_folder_guard() {
    // S5: !isZenFolder → RETURN (the root-most read NEVER).
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8))],
        split_view: false,
        zen_folder: None, // 8 is NOT a zen folder
        root_most_reads: vec![],
        animate_results: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert!(
        !rec.iter().any(|e| e.starts_with("root-most-read:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e == "invalidate-cached-tabs"),
        "rec={rec:?}"
    );
}

#[test]
fn unit_no_collapsed_root_guard() {
    // S6: collapsedRoot null → RETURN (the loop NEVER runs).
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8))],
        split_view: false,
        zen_folder: Some(8),
        root_most_reads: vec![None],
        animate_results: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.iter().any(|e| e.starts_with("root-most-read:8#0:None")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("set-attr:")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e == "invalidate-cached-tabs"),
        "rec={rec:?}"
    );
}

#[test]
fn unit_loop_reread_only_when_expanded() {
    // S7+S8: the loop — expanded → RE-READ (the second read
    // returns null → the loop ends → invalidate LAST).
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8))],
        split_view: false,
        zen_folder: Some(8),
        root_most_reads: vec![Some(10), None],
        animate_results: vec![true],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"set-attr:10:has-active:true".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&"animate-select:10:true".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.iter().any(|e| e == "root-most-read:8#1:None"),
        "rec={rec:?}"
    );
    // (the invalidate is the LAST entry.)
    assert_eq!(rec[rec.len() - 1], "invalidate-cached-tabs");
}

#[test]
fn unit_loop_falsy_branch_null_exit() {
    // S8 (falsy): !expanded → null → exit → invalidate; the
    // RE-READ NEVER runs.
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8))],
        split_view: false,
        zen_folder: Some(8),
        root_most_reads: vec![Some(10), Some(11)], // (the second read would exist — but must NOT run.)
        animate_results: vec![false],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"animate-select:10:false".to_string()),
        "rec={rec:?}"
    );
    // (exactly ONE root-most read — the falsy branch never re-reads.)
    assert_eq!(
        rec.iter()
            .filter(|e| e.starts_with("root-most-read:"))
            .count(),
        1,
        "rec={rec:?}"
    );
    assert_eq!(rec[rec.len() - 1], "invalidate-cached-tabs");
}

#[test]
fn unit_two_iteration_loop() {
    // The loop runs TWICE: 10 → re-read 11 → re-read null.
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8))],
        split_view: false,
        zen_folder: Some(8),
        root_most_reads: vec![Some(10), Some(11), None],
        animate_results: vec![true, true],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"set-attr:10:has-active:true".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&"set-attr:11:has-active:true".to_string()),
        "rec={rec:?}"
    );
    assert_eq!(
        rec.iter()
            .filter(|e| e.starts_with("root-most-read:"))
            .count(),
        3,
        "rec={rec:?}"
    );
    assert_eq!(rec[rec.len() - 1], "invalidate-cached-tabs");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (shapes × guard flags) against the independent
    // reference — the guard-only shapes (the loop never reached,
    // the reference ends after the first read).
    let glance = [None, Some(6u64)];
    let tab_groups = [None, Some(8u64)];
    let splits = [false, true];
    let zen = [None, Some(8u64), Some(9u64)];
    for g in glance {
        for tg in tab_groups {
            for split in splits {
                for zf in zen {
                    let s = Scen {
                        glance_parent: g,
                        group_lookup: vec![(6, tg), (8, Some(9))],
                        split_view: split,
                        zen_folder: zf,
                        root_most_reads: vec![None],
                        animate_results: vec![],
                    };
                    let log = Rc::new(RefCell::new(Vec::new()));
                    run(&s, 7, &log);
                    // (the reference is the guard-shape version —
                    // the loop shapes have their own unit pins.)
                    let want = reference_guard_shapes(&s);
                    assert_eq!(
                        *log.borrow(),
                        want,
                        "g={g:?} tg={tg:?} split={split} zf={zf:?}"
                    );
                }
            }
        }
    }
}

/// The guard-shape reference (the first read always null → the
/// loop never runs).
fn reference_guard_shapes(s: &Scen) -> Vec<String> {
    let mut log = Vec::new();
    log.push("glance-parent:7".to_string());
    let group = match s.glance_parent {
        None => None,
        Some(t) => {
            log.push(format!("group-read:{t}"));
            s.lookup(t)
        }
    };
    let group = match group {
        Some(g) => {
            log.push(format!("split-view-probe:{g}:split-view-group"));
            if s.split_view {
                log.push(format!("group-read:{g}"));
                s.lookup(g)
            } else {
                Some(g)
            }
        }
        None => None,
    };
    let group = match group {
        Some(g) if s.zen_folder == Some(g) => g,
        _ => return log,
    };
    log.push(format!("root-most-read:{group}#0:None"));
    log
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        glance_parent: Some(6),
        group_lookup: vec![(6, Some(8))],
        split_view: false,
        zen_folder: Some(8),
        root_most_reads: vec![Some(10), None],
        animate_results: vec![true],
    };
    let log0 = Rc::new(RefCell::new(Vec::new()));
    run(&s, 7, &log0);
    let want = log0.borrow().clone();
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 7, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX chain travels
    // verbatim (identities, never arithmetic).
    let s = Scen {
        glance_parent: Some(u64::MAX - 1),
        group_lookup: vec![(u64::MAX - 1, Some(u64::MAX - 2))],
        split_view: false,
        zen_folder: Some(u64::MAX - 2),
        root_most_reads: vec![Some(u64::MAX - 3), None],
        animate_results: vec![true],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], format!("glance-parent:{}", u64::MAX));
    assert!(
        rec.contains(&format!("set-attr:{}:has-active:true", u64::MAX - 3)),
        "rec={rec:?}"
    );
    assert_eq!(rec[rec.len() - 1], "invalidate-cached-tabs");
}
