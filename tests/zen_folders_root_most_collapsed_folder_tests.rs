// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get rootMostCollapsedFolder()` —
// `src/zen/folders/ZenFolder.mjs:318` (Q1109 — size 11): the
// root-most-collapsed walker (the do-while ONCE MINIMUM + the
// bottom-up climb + the last-write-wins overwrite). Pins from
// probe b156_probe.js P16–P19, P20–P21 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolder.mjs:318 — the queue row Q1109 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::root_most_collapsed_folder;

/// The scenario — the collapsed set + the group chain.
#[derive(Debug)]
struct Scen {
    collapsed: Vec<u64>,
    group_of: Vec<(u64, Option<u64>)>,
}

impl Scen {
    fn group(&self, folder: u64) -> Option<u64> {
        self.group_of
            .iter()
            .find(|(f, _)| *f == folder)
            .and_then(|(_, g)| *g)
    }
}

fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) -> Option<u64> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    root_most_collapsed_folder(
        folder,
        move |f| {
            l1.borrow_mut().push(format!("collapsed-probe:{f}"));
            s.collapsed.contains(&f)
        },
        move |f| {
            l2.borrow_mut().push(format!("group-read:{f}"));
            s.group(f)
        },
    )
}

/// The effect-order reference — a different shape (the chain
/// flattened up front, then the last-write-wins fold).
fn reference(s: &Scen, folder: u64) -> Option<u64> {
    // (the chain: the receiver + every ancestor up to the end.)
    let mut chain = Vec::new();
    let mut current = Some(folder);
    while let Some(f) = current {
        chain.push(f);
        current = s.group(f);
    }
    // (the last collapsed write wins — the OUTERMOST.)
    let mut root_most = None;
    for f in chain {
        if s.collapsed.contains(&f) {
            root_most = Some(f);
        }
    }
    root_most
}

#[test]
fn unit_do_while_once_minimum() {
    // P16: the do-while body runs ONCE MINIMUM — a single
    // folder, collapsed → itself.
    let s = Scen {
        collapsed: vec![5],
        group_of: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, Some(5));
    assert_eq!(log.borrow()[0], "collapsed-probe:5");
}

#[test]
fn unit_outermost_wins() {
    // P17: the OUTERMOST collapsed wins — the walk continues
    // PAST an inner collapsed (5 → 6 → 7; 5 and 7 collapsed;
    // 6 not) → 7 (the last write).
    let s = Scen {
        collapsed: vec![5, 7],
        group_of: vec![(5, Some(6)), (6, Some(7)), (7, None)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, Some(7));
}

#[test]
fn unit_none_collapsed_null() {
    // P18: NONE collapsed → null (the walk visits every level).
    let s = Scen {
        collapsed: vec![],
        group_of: vec![(5, Some(6)), (6, None)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, None);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"collapsed-probe:5".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&"collapsed-probe:6".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_walk_bottom_up_order() {
    // P19: the walk order BOTTOM-UP — the probes run 5, 6, 7 in
    // chain order.
    let s = Scen {
        collapsed: vec![],
        group_of: vec![(5, Some(6)), (6, Some(7)), (7, None)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let probes: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("collapsed-probe:"))
        .cloned()
        .collect();
    assert_eq!(
        probes,
        vec![
            "collapsed-probe:5".to_string(),
            "collapsed-probe:6".to_string(),
            "collapsed-probe:7".to_string(),
        ]
    );
}

#[test]
fn unit_single_folder_not_collapsed() {
    // The single folder NOT collapsed → null (the body ran once,
    // no overwrite).
    let s = Scen {
        collapsed: vec![],
        group_of: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 5, &log);
    assert_eq!(got, None);
    assert_eq!(log.borrow().len(), 2); // probe + group-read
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (chain shapes × collapsed sets) against the
    // independent reference.
    let chains = vec![
        vec![],
        vec![(5u64, Some(6u64)), (6, None)],
        vec![(5u64, Some(6u64)), (6, Some(7u64)), (7, None)],
    ];
    let collapsed_sets = vec![vec![], vec![5u64], vec![6u64], vec![7u64], vec![5u64, 7u64]];
    for chain in chains {
        for collapsed in collapsed_sets.clone() {
            let s = Scen {
                collapsed: collapsed.clone(),
                group_of: chain.clone(),
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(&s, 5, &log);
            assert_eq!(
                got,
                reference(&s, 5),
                "chain={chain:?} collapsed={collapsed:?}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        collapsed: vec![5, 7],
        group_of: vec![(5, Some(6)), (6, Some(7)), (7, None)],
    };
    let want = reference(&s, 5);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, 5, &log);
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX chain travel
    // verbatim (identities, never arithmetic).
    let s = Scen {
        collapsed: vec![u64::MAX, u64::MAX - 2],
        group_of: vec![
            (u64::MAX, Some(u64::MAX - 1)),
            (u64::MAX - 1, Some(u64::MAX - 2)),
            (u64::MAX - 2, None),
        ],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, &log);
    assert_eq!(got, Some(u64::MAX - 2));
}
