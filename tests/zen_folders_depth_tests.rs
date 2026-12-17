// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `depth` ancestor-chain counter —
// `src/zen/folders/ZenFolders.mjs:516` (Q1135 — size 7): the INNER
// closure of relayoutCollapsedFolders (`let level = 0; for (let
// owner = group.group; owner?.isZenFolder; owner = owner.group) {
// level++; } return level;`). The cluster siblings (relayout,
// normalize, shouldTabBeActive, measure) are NAME-ONLY per the B138
// lesson. Pins from probe b147_probe.js P1/P2 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:516 — the queue row Q1135 (exact line,
// no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::depth;

/// The scenario — the `.group` chain table + the zen-folder facts.
#[derive(Debug)]
struct Scen {
    group_of: Vec<(u64, Option<u64>)>,
    zen: Vec<u64>,
}

fn run(s: &Scen, group: u64, log: &Rc<RefCell<Vec<String>>>) -> u32 {
    depth(
        group,
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("group:{g}"));
                s.group_of
                    .iter()
                    .find(|(x, _)| *x == g)
                    .and_then(|(_, v)| *v)
            }
        },
        {
            let l = Rc::clone(log);
            move |o| {
                l.borrow_mut().push(format!("zen:{o}"));
                s.zen.contains(&o)
            }
        },
    )
}

/// Independent reference — a while-loop over an index (a different
/// shape than the port's while-let).
fn reference(s: &Scen, group: u64) -> (u32, Vec<String>) {
    let mut log = Vec::new();
    let mut owner = s
        .group_of
        .iter()
        .find(|(x, _)| *x == group)
        .and_then(|(_, v)| *v);
    log.push(format!("group:{group}"));
    let mut level = 0_u32;
    loop {
        match owner {
            None => break,
            Some(o) => {
                log.push(format!("zen:{o}"));
                if !s.zen.contains(&o) {
                    break;
                }
                level += 1;
                owner = s
                    .group_of
                    .iter()
                    .find(|(x, _)| *x == o)
                    .and_then(|(_, v)| *v);
                log.push(format!("group:{o}"));
            }
        }
    }
    (level, log)
}

#[test]
fn unit_chain_counts_two_steps() {
    // P1a: 1 → 10 (zen) → 20 (zen) → null: level = 2.
    let s = Scen {
        group_of: vec![(1, Some(10)), (10, Some(20)), (20, None)],
        zen: vec![10, 20],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, 1, &log), 2);
}

#[test]
fn unit_single_step() {
    // P1b: 10 → 20 (zen) → null: level = 1.
    let s = Scen {
        group_of: vec![(10, Some(20)), (20, None)],
        zen: vec![20],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, 10, &log), 1);
}

#[test]
fn unit_no_group_zero_reads() {
    // P1c: the absent group (undefined → null) — level 0; the
    // group seam fires ONCE (the initial read), the zen seam
    // NEVER (the optional chain: undefined → falsy WITHOUT the
    // isZenFolder read).
    let s = Scen {
        group_of: vec![],
        zen: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, 999, &log), 0);
    assert_eq!(*log.borrow(), vec!["group:999".to_string()]);
}

#[test]
fn unit_non_zen_owner_zero() {
    // P2a: the owner EXISTS but is NOT a zen folder — the loop
    // condition fails on the FIRST check → level 0 (the isZen
    // read DID fire for it).
    let s = Scen {
        group_of: vec![(5, Some(6))],
        zen: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, 5, &log), 0);
    assert_eq!(
        *log.borrow(),
        vec!["group:5".to_string(), "zen:6".to_string()]
    );
}

#[test]
fn unit_read_order_condition_first() {
    // The loop condition reads isZenFolder BEFORE the level count
    // and BEFORE the next group read: the exact sequence for the
    // 2-step chain.
    let s = Scen {
        group_of: vec![(1, Some(10)), (10, Some(20)), (20, None)],
        zen: vec![10, 20],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 1, &log);
    assert_eq!(got, 2);
    assert_eq!(
        *log.borrow(),
        vec![
            "group:1".to_string(),
            "zen:10".to_string(),
            "group:10".to_string(),
            "zen:20".to_string(),
            "group:20".to_string()
        ]
    );
    // The null owner ends the loop WITHOUT a zen read.
    assert!(!log.borrow().iter().any(|e| e == "zen:0"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix against the independent reference
    // (results AND seam order).
    let scenarios = vec![
        Scen {
            group_of: vec![],
            zen: vec![],
        },
        Scen {
            group_of: vec![(1, Some(10)), (10, Some(20)), (20, None)],
            zen: vec![10, 20],
        },
        Scen {
            group_of: vec![(5, Some(6))],
            zen: vec![],
        },
        Scen {
            group_of: vec![(7, Some(8)), (8, Some(9))],
            zen: vec![9], // 8 NOT zen → stop at 0
        },
        Scen {
            group_of: vec![(3, Some(4)), (4, Some(5)), (5, Some(6)), (6, None)],
            zen: vec![4, 5, 6],
        },
    ];
    for (i, s) in scenarios.iter().enumerate() {
        for &start in &[1_u64, 3, 5, 7, 8, 999] {
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(s, start, &log);
            let (want, want_log) = reference(s, start);
            assert_eq!(got, want, "scenario {i} start={start}");
            assert_eq!(*log.borrow(), want_log, "log scenario {i} start={start}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical level each time.
    let s = Scen {
        group_of: vec![(1, Some(10)), (10, Some(20)), (20, None)],
        zen: vec![10, 20],
    };
    let (want, want_log) = reference(&s, 1);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s, 1, &log), want, "i={i}");
        assert_eq!(*log.borrow(), want_log, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX chain travels verbatim
    // (the handles are identities, never arithmetic).
    let s = Scen {
        group_of: vec![(u64::MAX, Some(u64::MAX - 1)), (u64::MAX - 1, None)],
        zen: vec![u64::MAX - 1],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, u64::MAX, &log), 1);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == &format!("zen:{}", u64::MAX - 1)));
}
