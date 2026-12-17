// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `rename()` —
// `src/zen/folders/ZenFolder.mjs:138` (Q1093 — size 9): the
// folder rename (the sidebar-expanded guard + the renamer start
// with the explicit:true option). Pins from probe b154_probe.js
// P1–P2, P25–P26 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolder.mjs:138 — the queue
// row Q1093 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::rename;

/// The scenario — the sidebar attribute + the label handle.
#[derive(Debug)]
struct Scen {
    sidebar_expanded: bool,
    label: u64,
}

fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    rename(
        move |attr| {
            l1.borrow_mut().push(format!("guard:{attr}"));
            s.sidebar_expanded
        },
        move || {
            l2.borrow_mut().push(format!("label-read:{folder}"));
            s.label
        },
        move |target, explicit| {
            l3.borrow_mut().push(format!("start:{target}:{explicit}"));
        },
    );
}

/// Independent reference — a different shape (early-return via
/// a flag).
fn reference(s: &Scen, folder: u64) -> Vec<String> {
    let mut log = vec!["guard:zen-sidebar-expanded".to_string()];
    let proceed = s.sidebar_expanded;
    if !proceed {
        return log;
    }
    log.push(format!("label-read:{folder}"));
    log.push(format!("start:{}:true", s.label));
    log
}

#[test]
fn unit_guard_fail_zero_effects() {
    // P1: the sidebar NOT expanded → return; the label is NEVER
    // read; the renamer NEVER starts.
    let s = Scen {
        sidebar_expanded: false,
        label: 40,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec!["guard:zen-sidebar-expanded".to_string()]
    );
}

#[test]
fn unit_guard_pass_full_sequence() {
    // P2: the sidebar expanded → the label read → start(target,
    // explicit=true) — the ORDER pin.
    let s = Scen {
        sidebar_expanded: true,
        label: 40,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "guard:zen-sidebar-expanded".to_string(),
            "label-read:5".to_string(),
            "start:40:true".to_string(),
        ]
    );
}

#[test]
fn unit_literal_verbatim() {
    // The «zen-sidebar-expanded» attribute name travels
    // VERBATIM through the guard seam; the explicit option is
    // the VERBATIM boolean true.
    let s = Scen {
        sidebar_expanded: true,
        label: 1,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 9, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"guard:zen-sidebar-expanded".to_string()));
    assert!(rec.iter().any(|e| e.ends_with(":true")));
}

#[test]
fn unit_label_read_never_without_guard() {
    // The order pin: the guard FAIL leaves the label-read seam
    // UNFIRED (the label read is INSIDE the pass path).
    for expanded in [false, true] {
        let s = Scen {
            sidebar_expanded: expanded,
            label: 7,
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, &log);
        let rec = log.borrow().clone();
        let has_label = rec.iter().any(|e| e.starts_with("label-read:"));
        assert_eq!(has_label, expanded, "expanded={expanded}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (attribute × label) against the independent
    // reference.
    for expanded in [false, true] {
        for label in [1, 40, u64::MAX - 1] {
            let s = Scen {
                sidebar_expanded: expanded,
                label,
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            run(&s, 5, &log);
            assert_eq!(*log.borrow(), reference(&s, 5), "expanded={expanded}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls (both guard outcomes) — the identical record.
    let s_yes = Scen {
        sidebar_expanded: true,
        label: 40,
    };
    let s_no = Scen {
        sidebar_expanded: false,
        label: 40,
    };
    let want_yes = reference(&s_yes, 5);
    let want_no = reference(&s_no, 5);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s_yes, 5, &log);
        assert_eq!(*log.borrow(), want_yes, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        run(&s_no, 5, &log2);
        assert_eq!(*log2.borrow(), want_no, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P26: the handles are OPAQUE — u64::MAX folder + label
    // travel verbatim (identities, never arithmetic).
    let s = Scen {
        sidebar_expanded: true,
        label: u64::MAX,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX, &log);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("label-read:{}", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("start:{}:true", u64::MAX)),
        "rec={rec:?}"
    );
}
