// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#shouldTabBeActive(tab, contextGroup)`
// — `src/zen/folders/ZenFolders.mjs:1506` (Q1171 — size 11): the
// activity predicate (multiselected || selected → true; else the
// issue-12509 guard: folder-active attribute && group identity).
// Pins from probe b147_probe.js P9 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:1506 — the queue row Q1171 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::should_tab_be_active;

/// The scenario — the tab facts.
#[derive(Debug)]
struct Scen {
    multiselected: bool,
    selected: bool,
    folder_active: bool,
    tab_group: Option<u64>,
}

fn run(s: &Scen, tab: u64, context_group: u64, log: &Rc<RefCell<Vec<String>>>) -> bool {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let tab_copy = tab;
    should_tab_be_active(
        tab,
        context_group,
        move |t| {
            l1.borrow_mut().push(format!("ms:{t}"));
            s.multiselected
        },
        move |t| {
            l2.borrow_mut().push(format!("sel:{t}"));
            s.selected
        },
        move |t, a| {
            l3.borrow_mut().push(format!("attr:{t}:{a}"));
            s.folder_active
        },
        move |t| {
            l4.borrow_mut().push(format!("tg:{t}"));
            s.tab_group
        },
    )
}

/// Independent reference — nested matches (a different shape
/// than the port's short-circuit operators).
fn reference(s: &Scen, context_group: u64) -> bool {
    if s.multiselected {
        return true;
    }
    if s.selected {
        return true;
    }
    if !s.folder_active {
        return false;
    }
    // The identity: an exact group match (None NEVER equals the
    // defined context handle).
    match s.tab_group {
        Some(g) => g == context_group,
        None => false,
    }
}

#[test]
fn unit_multiselected_true_shortcircuit() {
    // P9a: multiselected → TRUE; the || SHORT-CIRCUITS — selected,
    // the attribute AND the group read NEVER fire.
    let s = Scen {
        multiselected: true,
        selected: false,
        folder_active: false,
        tab_group: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, 7, 100, &log));
    assert_eq!(*log.borrow(), vec!["ms:7".to_string()]);
}

#[test]
fn unit_selected_true() {
    // P9b: multiselected false, selected true → TRUE; the
    // attribute/group reads NEVER fire.
    let s = Scen {
        multiselected: false,
        selected: true,
        folder_active: false,
        tab_group: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, 7, 100, &log));
    assert_eq!(*log.borrow(), vec!["ms:7".to_string(), "sel:7".to_string()]);
}

#[test]
fn unit_folder_active_and_group_match() {
    // P9d: the guard passes — folder-active AND the group
    // identity-equals the context → TRUE.
    let s = Scen {
        multiselected: false,
        selected: false,
        folder_active: true,
        tab_group: Some(100),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, 7, 100, &log));
    assert_eq!(
        *log.borrow(),
        vec![
            "ms:7".to_string(),
            "sel:7".to_string(),
            "attr:7:folder-active".to_string(),
            "tg:7".to_string()
        ]
    );
}

#[test]
fn unit_no_folder_active_group_not_read() {
    // P9c: the && SHORT-CIRCUITS — the absent folder-active →
    // FALSE and the tab.group read NEVER fires.
    let s = Scen {
        multiselected: false,
        selected: false,
        folder_active: false,
        tab_group: Some(100), // would match — but is NEVER read
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s, 7, 100, &log));
    assert!(!log.borrow().iter().any(|e| e.starts_with("tg:")));
}

#[test]
fn unit_group_mismatch_false() {
    // folder-active true, but the group DIFFERS from the context →
    // FALSE (the identity is EXACT).
    let s = Scen {
        multiselected: false,
        selected: false,
        folder_active: true,
        tab_group: Some(200),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s, 7, 100, &log));
}

#[test]
fn unit_null_group_false() {
    // P9e: the absent tab.group (None ≡ null) NEVER equals the
    // defined context handle (null === 100 is false).
    let s = Scen {
        multiselected: false,
        selected: false,
        folder_active: true,
        tab_group: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s, 7, 100, &log));
}

#[test]
fn behavioral_equivalence_truth_table() {
    // The FULL truth table (2 × 2 × 2 facts × group presence ×
    // context match) — the port vs the independent reference.
    for ms in [false, true] {
        for sel in [false, true] {
            for fa in [false, true] {
                for tab_group in [None, Some(100_u64), Some(200)] {
                    let context = 100_u64;
                    let s = Scen {
                        multiselected: ms,
                        selected: sel,
                        folder_active: fa,
                        tab_group,
                    };
                    let log = Rc::new(RefCell::new(Vec::new()));
                    let got = run(&s, 7, context, &log);
                    assert_eq!(
                        got,
                        reference(&s, context),
                        "ms={ms} sel={sel} fa={fa} tg={tab_group:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical verdict each time.
    let s = Scen {
        multiselected: false,
        selected: false,
        folder_active: true,
        tab_group: Some(100),
    };
    let want = reference(&s, 100);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s, 7, 100, &log), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX tab/group/context travel
    // verbatim; the identity is EXACT (u64::MAX === u64::MAX → true;
    // u64::MAX vs u64::MAX-1 → false).
    let s_match = Scen {
        multiselected: false,
        selected: false,
        folder_active: true,
        tab_group: Some(u64::MAX),
    };
    let log1 = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s_match, u64::MAX, u64::MAX, &log1));
    let s_diff = Scen {
        tab_group: Some(u64::MAX - 1),
        ..s_match
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s_diff, u64::MAX, u64::MAX, &log2));
}
