// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `moveTabToFolderMenu`
// popupshowing group-filter callback —
// `src/zen/folders/ZenFolders.mjs:261` (Q1120 — size 13):
// `gBrowser.tabGroups.filter(group => { ... })` — keep iff
// isZenFolder AND NOT isLiveFolder AND the group's
// zen-workspace-id (None ≡ null) EQUALS
// gZenWorkspaces.activeWorkspace AND no tab's group
// identity-equals the group. The `||` SHORT-CIRCUITS — the
// activeWorkspace accessor fires LAZILY (probe P5b — the
// accessor is a seam, eager evaluation would mask the pin).
// The nested `some` short-circuits on the first match. The
// cluster siblings (map, for_each, sort) are NAME-ONLY per
// the B138 lesson. Pins from probe b145_probe.js P5/P5b/P6
// (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolders.mjs:261 — the
// queue row Q1120 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::callbacks_ops::filter;

/// The scenario — groups, tabs, the fact tables, the workspace
/// ids, the active workspace (None ≡ null/undefined).
#[derive(Debug)]
struct Scen {
    groups: Vec<u64>,
    tabs: Vec<u64>,
    zen_groups: Vec<u64>,
    live_groups: Vec<u64>,
    space_ids: Vec<(u64, Option<u64>)>, // group -> zen-workspace-id
    active_workspace: Option<u64>,
    tab_groups: Vec<(u64, u64)>, // tab -> tab.group
}

fn run(s: &Scen, log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    filter(
        &s.groups,
        &s.tabs,
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("zen:{}", g));
                s.zen_groups.contains(&g)
            }
        },
        {
            let l = Rc::clone(log);
            move |g| {
                l.borrow_mut().push(format!("live:{}", g));
                s.live_groups.contains(&g)
            }
        },
        {
            let l = Rc::clone(log);
            move |g, a| {
                l.borrow_mut().push(format!("space:{}:{}", g, a));
                s.space_ids
                    .iter()
                    .find(|(x, _)| *x == g)
                    .and_then(|(_, v)| *v)
            }
        },
        {
            let l = Rc::clone(log);
            move || {
                l.borrow_mut().push("active".to_string());
                s.active_workspace
            }
        },
        {
            let l = Rc::clone(log);
            move |t| {
                l.borrow_mut().push(format!("tg:{}", t));
                s.tab_groups.iter().find(|(x, _)| *x == t).map(|(_, g)| *g)
            }
        },
    )
}

/// Independent reference (a loop+continue shape — the port is
/// an iterator chain): the JS statement order with the lazy
/// activeWorkspace read and the short-circuiting some.
fn reference(s: &Scen) -> (Vec<u64>, Vec<String>) {
    let mut out = Vec::new();
    let mut log = Vec::new();
    for &group in &s.groups {
        log.push(format!("zen:{}", group));
        let zen = s.zen_groups.contains(&group);
        log.push(format!("live:{}", group));
        let live = s.live_groups.contains(&group);
        log.push(format!("space:{}:zen-workspace-id", group));
        let space_id = s
            .space_ids
            .iter()
            .find(|(x, _)| *x == group)
            .and_then(|(_, v)| *v);
        // The || short-circuits: the active accessor fires
        // ONLY when the first two reads pass.
        let active = if !zen || live {
            None // NOT read — the placeholder never compares
        } else {
            log.push("active".to_string());
            s.active_workspace
        };
        if !zen || live || space_id != active {
            continue;
        }
        let mut matched = false;
        for &tab in &s.tabs {
            log.push(format!("tg:{}", tab));
            if s.tab_groups
                .iter()
                .find(|(x, _)| *x == tab)
                .map(|(_, g)| *g)
                == Some(group)
            {
                matched = true;
                break; // some short-circuits
            }
        }
        if !matched {
            out.push(group);
        }
    }
    (out, log)
}

#[test]
fn unit_keep_all_conditions() {
    // The happy path: zen, not live, space match, no tab
    // group match → KEEP.
    let s = Scen {
        groups: vec![9],
        tabs: vec![1],
        zen_groups: vec![9],
        live_groups: vec![],
        space_ids: vec![(9, Some(100))],
        active_workspace: Some(100),
        tab_groups: vec![(1, 8)], // 8 ≠ 9
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![9]);
}

#[test]
fn unit_drop_not_zen_lazy_reads() {
    // P5a: !isZenFolder → DROP. The THREE consts (zen/live/
    // space) are read EAGERLY (the JS const declarations —
    // no short-circuit before the if); the LAZY part is the
    // activeWorkspace accessor (inside the ||) — it NEVER
    // fires here, nor does the some-loop.
    let s = Scen {
        groups: vec![9],
        tabs: vec![1],
        zen_groups: vec![],
        live_groups: vec![9],
        space_ids: vec![(9, Some(100))],
        active_workspace: Some(100),
        tab_groups: vec![(1, 9)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert!(got.is_empty());
    let rec = log.borrow().clone();
    assert_eq!(
        rec,
        vec![
            "zen:9".to_string(),
            "live:9".to_string(),
            "space:9:zen-workspace-id".to_string()
        ]
    );
    assert!(!rec.contains(&"active".to_string()), "lazy active");
    assert!(!rec.iter().any(|e| e.starts_with("tg:")), "no some-loop");
}

#[test]
fn unit_drop_live_lazy_active() {
    // P5b: zen && live → DROP — the activeWorkspace accessor
    // NEVER fires (the short-circuit before the third operand).
    let s = Scen {
        groups: vec![9],
        tabs: vec![],
        zen_groups: vec![9],
        live_groups: vec![9],
        space_ids: vec![(9, Some(100))],
        active_workspace: Some(100),
        tab_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert!(got.is_empty());
    let rec = log.borrow().clone();
    // The consts fire eagerly (zen/live/space); the LAZY
    // active accessor NEVER fires (the || short-circuit at
    // the second operand).
    assert_eq!(
        rec,
        vec![
            "zen:9".to_string(),
            "live:9".to_string(),
            "space:9:zen-workspace-id".to_string()
        ]
    );
    assert!(!rec.contains(&"active".to_string()), "lazy active");
}

#[test]
fn unit_drop_space_mismatch_active_read() {
    // P5c: spaceId ≠ activeWorkspace → DROP — the active
    // accessor DOES fire here (the third operand evaluates).
    let s = Scen {
        groups: vec![9],
        tabs: vec![],
        zen_groups: vec![9],
        live_groups: vec![],
        space_ids: vec![(9, Some(200))],
        active_workspace: Some(100),
        tab_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert!(got.is_empty());
    assert_eq!(
        *log.borrow(),
        vec![
            "zen:9".to_string(),
            "live:9".to_string(),
            "space:9:zen-workspace-id".to_string(),
            "active".to_string()
        ]
    );
}

#[test]
fn unit_null_space_vs_string_dropped() {
    // P5d: the absent attribute (None ≡ null) vs a string id
    // — null !== "ws1" → DROP.
    let s = Scen {
        groups: vec![9],
        tabs: vec![],
        zen_groups: vec![9],
        live_groups: vec![],
        space_ids: vec![(9, None)],
        active_workspace: Some(100),
        tab_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, &log).is_empty());
}

#[test]
fn unit_null_equals_null_proceeds() {
    // P5e: null vs null — EQUAL (the !== is false) → the
    // group proceeds to the some-check → KEEP (no tabs).
    let s = Scen {
        groups: vec![9],
        tabs: vec![],
        zen_groups: vec![9],
        live_groups: vec![],
        space_ids: vec![(9, None)],
        active_workspace: None,
        tab_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![9]);
}

#[test]
fn unit_some_identity_shortcircuit() {
    // P5f: a tab whose group identity-equals the group → DROP;
    // the some short-circuits AT the match (the later tab is
    // NOT read).
    let s = Scen {
        groups: vec![9],
        tabs: vec![1, 2, 3], // tab 2 has group 9
        zen_groups: vec![9],
        live_groups: vec![],
        space_ids: vec![(9, Some(100))],
        active_workspace: Some(100),
        tab_groups: vec![(1, 7), (2, 9), (3, 8)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert!(got.is_empty());
    let rec = log.borrow().clone();
    // tg:1 (no match), tg:2 (match → stop) — tg:3 ABSENT.
    assert_eq!(
        rec.iter().filter(|e| e.starts_with("tg:")).count(),
        2,
        "rec={rec:?}"
    );
    assert!(rec.contains(&"tg:1".to_string()));
    assert!(rec.contains(&"tg:2".to_string()));
    assert!(!rec.contains(&"tg:3".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // P6: the scenario matrix against the independent
    // reference (results AND seam order).
    let scenarios: Vec<Scen> = vec![
        Scen {
            groups: vec![],
            tabs: vec![],
            zen_groups: vec![],
            live_groups: vec![],
            space_ids: vec![],
            active_workspace: None,
            tab_groups: vec![],
        },
        Scen {
            groups: vec![9, 10],
            tabs: vec![1, 2],
            zen_groups: vec![9],
            live_groups: vec![10],
            space_ids: vec![(9, Some(100)), (10, Some(100))],
            active_workspace: Some(100),
            tab_groups: vec![(1, 9), (2, 11)],
        },
        Scen {
            groups: vec![9],
            tabs: vec![1],
            zen_groups: vec![],
            live_groups: vec![],
            space_ids: vec![],
            active_workspace: Some(100),
            tab_groups: vec![],
        },
        Scen {
            groups: vec![5],
            tabs: vec![],
            zen_groups: vec![5],
            live_groups: vec![],
            space_ids: vec![(5, None)],
            active_workspace: None,
            tab_groups: vec![],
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
        groups: vec![9, 10],
        tabs: vec![1, 2],
        zen_groups: vec![9],
        live_groups: vec![10],
        space_ids: vec![(9, Some(100)), (10, Some(100))],
        active_workspace: Some(100),
        tab_groups: vec![(1, 9), (2, 11)],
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
fn security_verbatim_literal_and_opaque_handles() {
    // The attribute name is the port's FIXED VERBATIM literal
    // ("zen-workspace-id" — the log proves it); the handles
    // are OPAQUE (u64::MAX travels verbatim).
    let s = Scen {
        groups: vec![u64::MAX],
        tabs: vec![],
        zen_groups: vec![u64::MAX],
        live_groups: vec![],
        space_ids: vec![(u64::MAX, Some(u64::MAX))],
        active_workspace: Some(u64::MAX),
        tab_groups: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &log);
    assert_eq!(got, vec![u64::MAX]);
    assert!(log
        .borrow()
        .contains(&format!("space:{}:zen-workspace-id", u64::MAX)));
}
