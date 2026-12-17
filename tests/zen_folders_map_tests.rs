// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `createFolder` tab-mapping
// callback — `src/zen/folders/ZenFolders.mjs:744` (Q1146 —
// size 7): `tabs.map(tab => { gBrowser.pinTab(tab); if
// (tab?.group?.hasAttribute("split-view-group")) { tab =
// tab.group; } return tab; })` — the pin fires FIRST, per
// tab, UNCONDITIONALLY; the split-view-group swap only with
// the attribute. The cluster siblings (for_each, sort,
// filter) are NAME-ONLY per the B138 lesson. Pins from probe
// b145_probe.js P1 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolders.mjs:744 —
// the queue row Q1146 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::callbacks_ops::map;

/// The scenario — tabs, tab→group map, groups carrying the
/// split-view-group attribute.
#[derive(Debug)]
struct Scen {
    tabs: Vec<u64>,
    groups: Vec<(u64, u64)>,
    sg_groups: Vec<u64>,
}

fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    map(
        &s.tabs,
        {
            let l = Rc::clone(log);
            move |t| {
                l.borrow_mut().push(format!("pin:{}", t));
            }
        },
        {
            let l = Rc::clone(log);
            move |t| {
                l.borrow_mut().push(format!("gread:{}", t));
                s.groups.iter().find(|(x, _)| *x == t).map(|(_, g)| *g)
            }
        },
        {
            let l = Rc::clone(log);
            move |g, a| {
                l.borrow_mut().push(format!("has:{}:{}", g, a));
                s.sg_groups.contains(&g)
            }
        },
    )
}

/// Independent reference (the JS statement order): per tab —
/// pin, group read, conditional attribute probe + swap.
fn reference(s: &Scen) -> (Vec<u64>, Vec<String>) {
    let mut out = Vec::new();
    let mut log = Vec::new();
    for &tab in &s.tabs {
        log.push(format!("pin:{}", tab));
        log.push(format!("gread:{}", tab));
        match s.groups.iter().find(|(x, _)| *x == tab).map(|(_, g)| *g) {
            Some(group) => {
                log.push(format!("has:{}:split-view-group", group));
                if s.sg_groups.contains(&group) {
                    out.push(group);
                    continue;
                }
            }
            None => {}
        }
        out.push(tab);
    }
    (out, log)
}

#[test]
fn unit_pin_fires_first_per_tab() {
    // P1: the pinTab seam fires BEFORE the group read — per
    // tab, in tab order (FIXED order).
    let s = Scen {
        tabs: vec![1, 2],
        groups: vec![(1, 10), (2, 20)],
        sg_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![1, 2]);
    assert_eq!(
        *log.borrow(),
        vec![
            "pin:1".to_string(),
            "gread:1".to_string(),
            "has:10:split-view-group".to_string(),
            "pin:2".to_string(),
            "gread:2".to_string(),
            "has:20:split-view-group".to_string()
        ]
    );
}

#[test]
fn unit_swap_only_with_attribute() {
    // P1: the group with split-view-group REPLACES the tab;
    // the group WITHOUT the attribute — the tab as-is.
    let s = Scen {
        tabs: vec![2, 3],
        groups: vec![(2, 20), (3, 30)],
        sg_groups: vec![30], // only 30 carries it
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![2, 30]);
    // BOTH probes fire (both groups exist) — the attribute
    // VALUE decides the swap (20: false → tab; 30: true → group).
    assert!(log
        .borrow()
        .contains(&"has:20:split-view-group".to_string()));
    assert!(log
        .borrow()
        .contains(&"has:30:split-view-group".to_string()));
}

#[test]
fn unit_absent_group_identity_no_probe() {
    // The absent group (undefined → falsy) — the tab as-is
    // AND the attribute probe NEVER fires for it.
    let s = Scen {
        tabs: vec![1],
        groups: vec![],
        sg_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![1]);
    assert!(!log.borrow().iter().any(|e| e.starts_with("has:")));
}

#[test]
fn unit_order_preserved() {
    // The map preserves the input order (mixed swaps).
    let s = Scen {
        tabs: vec![5, 3, 1, 4],
        groups: vec![(5, 50), (3, 30), (4, 40)],
        sg_groups: vec![30, 40],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    // 5: group 50 WITHOUT the attribute → stays 5; 3/4: swap.
    assert_eq!(got, vec![5, 30, 1, 40]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix against the independent reference.
    let mut scenarios: Vec<Scen> = vec![];
    scenarios.push(Scen {
        tabs: vec![],
        groups: vec![],
        sg_groups: vec![],
    });
    scenarios.push(Scen {
        tabs: vec![1, 2, 3],
        groups: vec![(2, 20), (3, 30)],
        sg_groups: vec![30],
    });
    scenarios.push(Scen {
        tabs: vec![1],
        groups: vec![(1, 10)],
        sg_groups: vec![10],
    });
    scenarios.push(Scen {
        tabs: vec![7, 8],
        groups: vec![(7, 70), (8, 80)],
        sg_groups: vec![70, 80],
    });
    scenarios.push(Scen {
        tabs: vec![9],
        groups: vec![(9, 90)],
        sg_groups: vec![],
    });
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
        tabs: vec![1, 2, 3],
        groups: vec![(2, 20), (3, 30)],
        sg_groups: vec![30],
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
fn security_opaque_handles_and_verbatim_literal() {
    // The handles are OPAQUE (u64::MAX travels verbatim); the
    // attribute name is the port's FIXED VERBATIM literal —
    // the log shows it exactly.
    let s = Scen {
        tabs: vec![u64::MAX],
        groups: vec![(u64::MAX, u64::MAX)],
        sg_groups: vec![u64::MAX],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![u64::MAX]);
    assert!(log
        .borrow()
        .contains(&format!("has:{}:split-view-group", u64::MAX)));
}
