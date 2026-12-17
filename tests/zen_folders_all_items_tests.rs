// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get allItems()` —
// `src/zen/folders/ZenFolder.mjs:197` (Q1097 — size 9): the
// children getter (the two VERBATIM class exclusions with the
// || short-circuit). Pins from probe b154_probe.js P13–P15,
// P25–P26 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolder.mjs:197 — the queue
// row Q1097 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::all_items;

/// The scenario — the per-child class lists.
#[derive(Debug)]
struct Scen {
    classes: Vec<(u64, Vec<String>)>,
}

impl Scen {
    fn contains(&self, child: u64, class: &str) -> bool {
        self.classes
            .iter()
            .find(|(c, _)| *c == child)
            .map(|(_, classes)| classes.iter().any(|x| x == class))
            .unwrap_or(false)
    }
}

fn run(s: &Scen, children: &[u64], log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    let l1 = Rc::clone(log);
    all_items(children, move |child, class| {
        l1.borrow_mut().push(format!("class:{child}:{class}"));
        s.contains(child, class)
    })
}

/// Independent reference — a different shape (explicit loops).
fn reference(s: &Scen, children: &[u64]) -> Vec<u64> {
    let mut out = Vec::new();
    for &child in children {
        let mut keep = true;
        for class in ["zen-tab-group-start", "pinned-tabs-container-separator"] {
            if s.contains(child, class) {
                keep = false;
                break;
            }
        }
        if keep {
            out.push(child);
        }
    }
    out
}

#[test]
fn unit_two_class_exclusions() {
    // P13: the TWO VERBATIM class names are dropped; the rest
    // survive.
    let s = Scen {
        classes: vec![
            (0, vec!["zen-tab-group-start".to_string()]),
            (1, vec![]),
            (2, vec!["pinned-tabs-container-separator".to_string()]),
            (3, vec![]),
        ],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[0, 1, 2, 3], &log);
    assert_eq!(got, vec![1, 3]);
}

#[test]
fn unit_order_kept() {
    // P14: the surviving children keep their input order.
    let s = Scen {
        classes: vec![(7, vec![]), (8, vec![]), (9, vec![])],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[7, 8, 9], &log);
    assert_eq!(got, vec![7, 8, 9]);
}

#[test]
fn unit_short_circuit_separator_not_probed() {
    // P15: the || SHORT-CIRCUIT — the child matching the start
    // class NEVER gets the separator probe (the seam log pins
    // the probe ORDER).
    let s = Scen {
        classes: vec![(
            0,
            vec![
                "zen-tab-group-start".to_string(),
                "pinned-tabs-container-separator".to_string(),
            ],
        )],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[0], &log);
    assert!(got.is_empty());
    let rec = log.borrow().clone();
    assert!(
        !rec.contains(&"class:0:pinned-tabs-container-separator".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_separator_probed_when_start_absent() {
    // The separator IS probed when the start class is absent
    // (the || second operand evaluates).
    let s = Scen {
        classes: vec![(2, vec!["pinned-tabs-container-separator".to_string()])],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[2], &log);
    assert!(got.is_empty());
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"class:2:pinned-tabs-container-separator".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_empty_children() {
    // The empty input → the empty output, ZERO probes.
    let s = Scen { classes: vec![] };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[], &log);
    assert!(got.is_empty());
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (class shapes) against the independent
    // reference.
    let class_sets: Vec<Vec<(u64, Vec<String>)>> = vec![
        vec![],
        vec![(1, vec![]), (2, vec!["zen-tab-group-start".to_string()])],
        vec![
            (1, vec!["x".to_string()]),
            (2, vec!["pinned-tabs-container-separator".to_string()]),
        ],
        vec![(
            5,
            vec![
                "zen-tab-group-start".to_string(),
                "pinned-tabs-container-separator".to_string(),
            ],
        )],
    ];
    for classes in class_sets {
        let s = Scen {
            classes: classes.clone(),
        };
        let children: Vec<u64> = classes.iter().map(|(c, _)| *c).collect();
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, &children, &log);
        assert_eq!(got, reference(&s, &children), "classes={classes:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        classes: vec![(0, vec!["zen-tab-group-start".to_string()]), (1, vec![])],
    };
    let want = reference(&s, &[0, 1]);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, &[0, 1], &log);
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P26: the handles are OPAQUE — u64::MAX children travel
    // verbatim (identities, never arithmetic).
    let s = Scen {
        classes: vec![
            (u64::MAX, vec![]),
            (u64::MAX - 1, vec!["zen-tab-group-start".to_string()]),
        ],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[u64::MAX, u64::MAX - 1], &log);
    assert_eq!(got, vec![u64::MAX]);
}
