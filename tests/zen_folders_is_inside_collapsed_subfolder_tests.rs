// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isInsideCollapsedSubfolder(tab)`
// — `src/zen/folders/ZenFolders.mjs:2139` (Q1192 — size 12):
// the INNER closure of animateSelect (the split-view mapping +
// the ancestor walk with the group-self exclusion). Pins from
// probe b155_probe.js P12–P17, P23–P24 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:2139 — the queue row Q1192 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::is_inside_collapsed_subfolder;

/// The scenario — the tab group + the split-view set + the
/// group chain + the collapsed set.
#[derive(Debug)]
struct Scen {
    tab_group: Option<u64>,
    split_view_groups: Vec<u64>,
    group_of: Vec<(u64, Option<u64>)>,
    collapsed: Vec<u64>,
}

impl Scen {
    fn group(&self, folder: u64) -> Option<u64> {
        self.group_of
            .iter()
            .find(|(f, _)| *f == folder)
            .and_then(|(_, g)| *g)
    }
}

fn run(s: &Scen, tab: u64, group: u64, log: &Rc<RefCell<Vec<String>>>) -> bool {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    is_inside_collapsed_subfolder(
        tab,
        group,
        move |t| {
            l1.borrow_mut().push(format!("tab-group:{t}"));
            s.tab_group
        },
        move |g, attr| {
            l2.borrow_mut().push(format!("attr:{g}:{attr}"));
            s.split_view_groups.contains(&g)
        },
        move |f| {
            l3.borrow_mut().push(format!("group-read:{f}"));
            s.group(f)
        },
        move |f| {
            l4.borrow_mut().push(format!("collapsed-probe:{f}"));
            s.collapsed.contains(&f)
        },
    )
}

/// The effect-order reference — a different shape (an explicit
/// index walk over a flattened chain).
fn reference(s: &Scen, tab: u64, group: u64) -> bool {
    // (the mapping: the split-view group maps to ITS group; the
    // absent group → None (the else branch reads null).)
    let start = match s.tab_group {
        None => None,
        Some(g) => {
            if s.split_view_groups.contains(&g) {
                s.group(g)
            } else {
                Some(g)
            }
        }
    };
    // (the walk: the guard EXCLUDES the target group; a
    // collapsed ancestor wins EARLY.)
    let mut current = start;
    loop {
        match current {
            None => return false,
            Some(f) if f == group => return false,
            Some(f) => {
                if s.collapsed.contains(&f) {
                    return true;
                }
                current = s.group(f);
            }
        }
    }
}

#[test]
fn unit_absent_group_zero_probes() {
    // P12: the tab group ABSENT → the optional chaining → the
    // walk starts at null → false; the collapsed probe ZERO.
    let s = Scen {
        tab_group: None,
        split_view_groups: vec![],
        group_of: vec![],
        collapsed: vec![9, 10],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 1, 9, &log);
    assert!(!got);
    assert!(
        !log.borrow()
            .iter()
            .any(|e| e.starts_with("collapsed-probe:")),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_split_view_mapping() {
    // P13: the split-view group → the mapping folder = the
    // group's group; the split attribute probe happens.
    let s = Scen {
        tab_group: Some(11),
        split_view_groups: vec![11],
        group_of: vec![(11, Some(12))],
        collapsed: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    // (group=12: the mapping lands ON 12 → the walk guard
    // excludes it immediately → false; the probe log pins the
    // attribute read.)
    let got = run(&s, 1, 12, &log);
    assert!(!got);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"attr:11:split-view-group".to_string()),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("collapsed-probe:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_group_self_excluded() {
    // P14: folder === group IMMEDIATELY → the loop body ZERO —
    // the group's OWN collapsed is NEVER read (the guard
    // excludes it) → false EVEN when the group is collapsed.
    let s = Scen {
        tab_group: Some(11),
        split_view_groups: vec![],
        group_of: vec![],
        collapsed: vec![11],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 1, 11, &log);
    assert!(!got);
    assert!(
        !log.borrow()
            .iter()
            .any(|e| e.starts_with("collapsed-probe:")),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_middle_collapsed_early_true() {
    // P15: a MIDDLE ancestor collapsed → true EARLY (the walk
    // stops before the top — the later probes never happen).
    let s = Scen {
        tab_group: Some(11),
        split_view_groups: vec![],
        group_of: vec![(11, Some(12)), (12, None)],
        collapsed: vec![11],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 1, 99, &log); // (group=99 — never equal)
    assert!(got);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"collapsed-probe:11".to_string()),
        "rec={rec:?}"
    );
    assert!(
        !rec.contains(&"collapsed-probe:12".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_walk_to_top_false() {
    // P16: the walk to the TOP (the chain ends) with nothing
    // collapsed → false (every ancestor probed).
    let s = Scen {
        tab_group: Some(11),
        split_view_groups: vec![],
        group_of: vec![(11, Some(12)), (12, None)],
        collapsed: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 1, 99, &log);
    assert!(!got);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"collapsed-probe:11".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&"collapsed-probe:12".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_literal_split_view_group_verbatim() {
    // P17: the «split-view-group» attribute travels VERBATIM
    // through the seam.
    let s = Scen {
        tab_group: Some(11),
        split_view_groups: vec![11],
        group_of: vec![(11, Some(12))],
        collapsed: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 1, 99, &log);
    assert!(
        log.borrow()
            .contains(&"attr:11:split-view-group".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (group shapes × collapsed sets) against the
    // independent reference.
    let tab_groups = [None, Some(11), Some(13)];
    let split_sets = vec![vec![], vec![11], vec![13]];
    let chains = vec![
        vec![(11u64, Some(12u64)), (12, None)],
        vec![(13u64, None)],
        vec![],
    ];
    let collapsed_sets = vec![vec![], vec![11], vec![12], vec![11, 12]];
    for tab_group in tab_groups {
        for split_view_groups in split_sets.clone() {
            for group_of in chains.clone() {
                for collapsed in collapsed_sets.clone() {
                    let s = Scen {
                        tab_group,
                        split_view_groups: split_view_groups.clone(),
                        group_of: group_of.clone(),
                        collapsed: collapsed.clone(),
                    };
                    for group in [9u64, 11, 12, 13] {
                        let log = Rc::new(RefCell::new(Vec::new()));
                        let got = run(&s, 1, group, &log);
                        assert_eq!(
                            got,
                            reference(&s, 1, group),
                            "tab_group={tab_group:?} group={group}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        tab_group: Some(11),
        split_view_groups: vec![],
        group_of: vec![(11, Some(12)), (12, None)],
        collapsed: vec![12],
    };
    let want = reference(&s, 1, 99);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, 1, 99, &log);
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P24-style: the handles are OPAQUE — u64::MAX tab/group
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        tab_group: Some(u64::MAX),
        split_view_groups: vec![],
        group_of: vec![(u64::MAX, Some(u64::MAX - 1)), (u64::MAX - 1, None)],
        collapsed: vec![u64::MAX - 1],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX - 9, u64::MAX - 9, &log);
    assert!(got, "the ancestor MAX-1 is collapsed");
    assert!(
        log.borrow()
            .contains(&format!("collapsed-probe:{}", u64::MAX - 1)),
        "log={:?}",
        log.borrow()
    );
}
