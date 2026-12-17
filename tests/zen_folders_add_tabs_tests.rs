// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `addTabs(tabs)` —
// `src/zen/folders/ZenFolder.mjs:289` (Q1107 — size 23): the
// tab intake (the per-tab loop + the super call + the 4-
// condition guard with && short-circuit). Pins from probe
// b157_probe.js A1–A11, P20–P21 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolder.mjs:289 — the queue row Q1107 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::add_tabs;

/// The scenario — the tab groups + the guard flags.
#[derive(Debug)]
struct Scen {
    essential: Vec<u64>,
    tab_groups: Vec<(u64, Option<u64>)>,
    collapsed: bool,
    session_restoring: bool,
    live_folder: bool,
}

impl Scen {
    fn group(&self, tab: u64) -> Option<u64> {
        self.tab_groups
            .iter()
            .find(|(t, _)| *t == tab)
            .and_then(|(_, g)| *g)
    }
}

#[allow(clippy::too_many_arguments)]
fn run(s: &Scen, folder: u64, tabs: &[u64], log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    add_tabs(
        folder,
        tabs,
        move |tab, attr| {
            l1.borrow_mut().push(format!("attr-probe:{tab}:{attr}"));
            s.essential.contains(&tab)
        },
        move |tab, remove_all| {
            l2.borrow_mut()
                .push(format!("remove-essentials:{tab}:{remove_all}"));
        },
        move |tab| {
            l3.borrow_mut().push(format!("group-probe:{tab}"));
            s.group(tab)
        },
        move |all| {
            l4.borrow_mut().push(format!(
                "super-add-tabs:{}",
                all.iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
        move |f| {
            l5.borrow_mut().push(format!("guard-collapsed:{f}"));
            s.collapsed
        },
        move || {
            l6.borrow_mut().push("guard-session-restoring".to_string());
            s.session_restoring
        },
        move |f| {
            l7.borrow_mut().push(format!("guard-is-live:{f}"));
            s.live_folder
        },
        move |tab, name, value| {
            l8.borrow_mut()
                .push(format!("set-attr:{tab}:{name}:{value}"));
        },
        move |f| {
            l9.borrow_mut().push(format!("animate-collapse:{f}"));
        },
    );
}

/// The effect-order reference — a different shape (the outside
/// list folded up front, then the guard).
fn reference(s: &Scen, folder: u64, tabs: &[u64]) -> Vec<String> {
    let mut log = Vec::new();
    let mut outside: Vec<u64> = Vec::new();
    for &tab in tabs {
        log.push(format!("attr-probe:{tab}:zen-essential"));
        if s.essential.contains(&tab) {
            log.push(format!("remove-essentials:{tab}:false"));
        }
        log.push(format!("group-probe:{tab}"));
        if s.group(tab) != Some(folder) {
            outside.push(tab);
        }
    }
    log.push(format!(
        "super-add-tabs:{}",
        tabs.iter()
            .map(|t| t.to_string())
            .collect::<Vec<_>>()
            .join(",")
    ));
    // (&& short-circuit — the reads happen only when the prefix
    // passed.)
    log.push(format!("guard-collapsed:{folder}"));
    if s.collapsed {
        log.push("guard-session-restoring".to_string());
        if !s.session_restoring {
            log.push(format!("guard-is-live:{folder}"));
            if s.live_folder && !outside.is_empty() {
                for &tab in &outside {
                    log.push(format!("set-attr:{tab}:folder-active:true"));
                }
                log.push(format!("animate-collapse:{folder}"));
            }
        }
    }
    log
}

#[test]
fn unit_essential_check_first_remove_verbatim() {
    // A1+A2: the essential check FIRST; removeEssentials(tab,
    // false) — the false literal VERBATIM.
    let s = Scen {
        essential: vec![1],
        tab_groups: vec![],
        collapsed: false,
        session_restoring: false,
        live_folder: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &[1], &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "attr-probe:1:zen-essential");
    assert!(
        rec.contains(&"remove-essentials:1:false".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_outside_in_order() {
    // A3+A4: the group check — outside IN ORDER; a GROUP-LESS
    // tab (null) !== this → outside.
    let s = Scen {
        essential: vec![],
        tab_groups: vec![(1, Some(5)), (2, Some(7))], // 3 → no entry → null
        collapsed: false,
        session_restoring: false,
        live_folder: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &[1, 2, 3], &log);
    let rec = log.borrow().clone();
    let idx1 = rec.iter().position(|e| e == "group-probe:1").expect("1");
    let idx2 = rec.iter().position(|e| e == "group-probe:2").expect("2");
    let idx3 = rec.iter().position(|e| e == "group-probe:3").expect("3");
    assert!(idx1 < idx2 && idx2 < idx3, "rec={rec:?}");
    // (the guard never fires — not collapsed — so the outside
    // list is invisible in the log; the order is verified via
    // the group-probe sequence.)
}

#[test]
fn unit_super_after_full_loop() {
    // A5: super.addTabs AFTER the full loop — the FULL tabs.
    let s = Scen {
        essential: vec![1],
        tab_groups: vec![(1, Some(7)), (2, Some(8))],
        collapsed: false,
        session_restoring: false,
        live_folder: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &[1, 2], &log);
    let rec = log.borrow().clone();
    let idx_super = rec
        .iter()
        .position(|e| e == "super-add-tabs:1,2")
        .expect("super");
    let idx_last_loop = rec.iter().position(|e| e == "group-probe:2").expect("2");
    assert!(idx_super > idx_last_loop, "rec={rec:?}");
}

#[test]
fn unit_guard_short_circuit_reads() {
    // A6+A7: not collapsed → the LATER guards NEVER read;
    // collapsed + sessionRestoring → isLiveFolder NEVER read.
    let s1 = Scen {
        essential: vec![],
        tab_groups: vec![],
        collapsed: false,
        session_restoring: true,
        live_folder: true,
    };
    let log1 = Rc::new(RefCell::new(Vec::new()));
    run(&s1, 5, &[1], &log1);
    let rec1 = log1.borrow().clone();
    assert!(
        !rec1
            .iter()
            .any(|e| e.starts_with("guard-session-restoring")),
        "rec={rec1:?}"
    );
    assert!(
        !rec1.iter().any(|e| e.starts_with("guard-is-live:")),
        "rec={rec1:?}"
    );

    let s2 = Scen {
        essential: vec![],
        tab_groups: vec![],
        collapsed: true,
        session_restoring: true,
        live_folder: true,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    run(&s2, 5, &[1], &log2);
    let rec2 = log2.borrow().clone();
    assert!(
        rec2.iter()
            .any(|e| e.starts_with("guard-session-restoring")),
        "rec={rec2:?}"
    );
    assert!(
        !rec2.iter().any(|e| e.starts_with("guard-is-live:")),
        "rec={rec2:?}"
    );
}

#[test]
fn unit_empty_outside_no_effects() {
    // A8: an EMPTY outside list → no setAttribute/animate (the
    // guard fails on length — even when collapsed && live).
    let s = Scen {
        essential: vec![],
        tab_groups: vec![(1, Some(5))], // tab 1 INSIDE → outside empty
        collapsed: true,
        session_restoring: false,
        live_folder: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &[1], &log);
    let rec = log.borrow().clone();
    assert!(
        !rec.iter().any(|e| e.contains("folder-active")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("animate-collapse:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_full_guard_set_attribute_then_animate() {
    // A9+A10: the full guard pass — setAttribute per outside tab
    // IN ORDER, then animateCollapse LAST.
    let s = Scen {
        essential: vec![],
        tab_groups: vec![(1, Some(7)), (2, Some(8))], // both outside
        collapsed: true,
        session_restoring: false,
        live_folder: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &[1, 2], &log);
    let rec = log.borrow().clone();
    let idx_a = rec
        .iter()
        .position(|e| e == "set-attr:1:folder-active:true")
        .expect("a");
    let idx_b = rec
        .iter()
        .position(|e| e == "set-attr:2:folder-active:true")
        .expect("b");
    let idx_anim = rec
        .iter()
        .position(|e| e == "animate-collapse:5")
        .expect("anim");
    assert!(idx_a < idx_b && idx_b < idx_anim, "rec={rec:?}");
}

#[test]
fn unit_guard_failure_no_effects() {
    // A11: a guard failure (isLiveFolder false) → no
    // setAttribute/animate.
    let s = Scen {
        essential: vec![],
        tab_groups: vec![(1, Some(7))], // outside
        collapsed: true,
        session_restoring: false,
        live_folder: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &[1], &log);
    let rec = log.borrow().clone();
    assert!(
        !rec.iter().any(|e| e.contains("folder-active")),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("animate-collapse:")),
        "rec={rec:?}"
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (group shapes × guard flags) against the
    // independent reference.
    let tab_sets = vec![vec![], vec![1u64], vec![1u64, 2u64], vec![1u64, 2u64, 3u64]];
    let group_shapes = vec![
        vec![],
        vec![(1u64, Some(5u64))],
        vec![(1u64, Some(5u64)), (2u64, Some(7u64))],
    ];
    for tabs in tab_sets {
        for groups in group_shapes.clone() {
            for (collapsed, restoring, live) in [
                (false, false, false),
                (true, false, true),
                (true, true, true),
                (true, false, false),
            ] {
                let s = Scen {
                    essential: vec![1],
                    tab_groups: groups.clone(),
                    collapsed,
                    session_restoring: restoring,
                    live_folder: live,
                };
                let log = Rc::new(RefCell::new(Vec::new()));
                run(&s, 5, &tabs, &log);
                assert_eq!(
                    *log.borrow(),
                    reference(&s, 5, &tabs),
                    "tabs={tabs:?} groups={groups:?} collapsed={collapsed} \
                     restoring={restoring} live={live}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        essential: vec![1],
        tab_groups: vec![(1, Some(7)), (2, Some(8))],
        collapsed: true,
        session_restoring: false,
        live_folder: true,
    };
    let tabs = [1u64, 2u64];
    let want = reference(&s, 5, &tabs);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, &tabs, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX folder/tabs
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        essential: vec![],
        tab_groups: vec![(u64::MAX - 1, Some(u64::MAX - 2))], // outside
        collapsed: true,
        session_restoring: false,
        live_folder: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, &[u64::MAX - 1], &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("set-attr:{}:folder-active:true", u64::MAX - 1)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("animate-collapse:{}", u64::MAX)),
        "rec={rec:?}"
    );
}
