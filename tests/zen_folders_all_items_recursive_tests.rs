// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get allItemsRecursive()` —
// `src/zen/folders/ZenFolder.mjs:185` (Q1096 — size 11): the
// recursive items getter (the sibling all_items composition +
// the item-then-descendants push order). Pins from probe
// b154_probe.js P16–P19, P25–P26 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolder.mjs:185 — the queue row Q1096 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::all_items_recursive;

/// The scenario — the classes + the zen-folder set + the
/// children map.
#[derive(Debug)]
struct Scen {
    classes: Vec<(u64, Vec<String>)>,
    zen: Vec<u64>,
    children_of: Vec<(u64, Vec<u64>)>,
}

impl Scen {
    fn contains(&self, child: u64, class: &str) -> bool {
        self.classes
            .iter()
            .find(|(c, _)| *c == child)
            .map(|(_, classes)| classes.iter().any(|x| x == class))
            .unwrap_or(false)
    }
    fn is_zen(&self, item: u64) -> bool {
        self.zen.contains(&item)
    }
    fn children(&self, folder: u64) -> Vec<u64> {
        self.children_of
            .iter()
            .find(|(f, _)| *f == folder)
            .map(|(_, c)| c.clone())
            .unwrap_or_default()
    }
}

fn run(s: &Scen, children: &[u64], log: &Rc<RefCell<Vec<String>>>) -> Vec<u64> {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    all_items_recursive(
        children,
        &move |child, class| {
            l1.borrow_mut().push(format!("class:{child}:{class}"));
            s.contains(child, class)
        },
        &move |item| {
            l2.borrow_mut().push(format!("is-zen:{item}"));
            s.is_zen(item)
        },
        &move |folder| {
            l3.borrow_mut().push(format!("children-of:{folder}"));
            s.children(folder)
        },
    )
}

/// The authoritative reference — a different shape (direct
/// recursion; the sibling filter inline as the negated-AND
/// form instead of the port's `!(A || B)` composition).
fn reference_recursive(s: &Scen, children: &[u64]) -> Vec<u64> {
    let mut out = Vec::new();
    let kept: Vec<u64> = children
        .iter()
        .copied()
        .filter(|c| {
            !s.contains(*c, "zen-tab-group-start")
                && !s.contains(*c, "pinned-tabs-container-separator")
        })
        .collect();
    for item in kept {
        if s.is_zen(item) {
            out.push(item);
            out.extend(reference_recursive(s, &s.children(item)));
        } else {
            out.push(item);
        }
    }
    out
}

#[test]
fn unit_flat_items_as_is() {
    // P16: no zen-folders → the flat list as-is.
    let s = Scen {
        classes: vec![(1, vec![]), (2, vec![])],
        zen: vec![],
        children_of: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[1, 2], &log);
    assert_eq!(got, vec![1, 2]);
}

#[test]
fn unit_subfolder_item_first_then_descendants() {
    // P17: the zen-folder item contributes ITSELF FIRST, then
    // its descendants (the push(item, ...recursive) order).
    let s = Scen {
        classes: vec![(1, vec![]), (2, vec![]), (3, vec![])],
        zen: vec![1],
        children_of: vec![(1, vec![2, 3])],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[1], &log);
    assert_eq!(got, vec![1, 2, 3]);
    assert!(log.borrow().contains(&"is-zen:1".to_string()));
}

#[test]
fn unit_deep_two_level_nesting() {
    // P18: the 2-level nesting flattens depth-first (1 → 2 → 3,
    // 4).
    let s = Scen {
        classes: vec![(1, vec![]), (2, vec![]), (3, vec![]), (4, vec![])],
        zen: vec![1, 2],
        children_of: vec![(1, vec![2]), (2, vec![3, 4])],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[1], &log);
    assert_eq!(got, vec![1, 2, 3, 4]);
}

#[test]
fn unit_empty_children_empty_result() {
    // P19: the empty input → the empty output, ZERO probes.
    let s = Scen {
        classes: vec![],
        zen: vec![],
        children_of: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[], &log);
    assert!(got.is_empty());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_family_pin_shared_filter_at_all_levels() {
    // THE family pin: the sibling all_items filter applies at
    // EVERY level — a start/separator child inside a subfolder
    // is dropped too.
    let s = Scen {
        classes: vec![
            (1, vec![]),
            (0, vec!["zen-tab-group-start".to_string()]),
            (2, vec!["pinned-tabs-container-separator".to_string()]),
        ],
        zen: vec![1],
        children_of: vec![(1, vec![0, 2])],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[1], &log);
    // (1 alone — its children 0 and 2 are BOTH dropped.)
    assert_eq!(got, vec![1]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (nesting shapes) against the authoritative
    // recursive reference.
    let scen_cases: Vec<Scen> = vec![
        Scen {
            classes: vec![(1, vec![]), (2, vec![])],
            zen: vec![],
            children_of: vec![],
        },
        Scen {
            classes: vec![(1, vec![]), (2, vec![])],
            zen: vec![1],
            children_of: vec![(1, vec![2])],
        },
        Scen {
            classes: vec![(1, vec![]), (2, vec![]), (3, vec![]), (4, vec![])],
            zen: vec![1, 2],
            children_of: vec![(1, vec![2]), (2, vec![3, 4])],
        },
        Scen {
            classes: vec![(0, vec!["zen-tab-group-start".to_string()]), (1, vec![])],
            zen: vec![1],
            children_of: vec![(1, vec![0])],
        },
    ];
    for s in scen_cases {
        let children: Vec<u64> = s.classes.iter().map(|(c, _)| *c).collect();
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, &children, &log);
        assert_eq!(got, reference_recursive(&s, &children), "zen={:?}", s.zen);
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        classes: vec![(1, vec![]), (2, vec![])],
        zen: vec![1],
        children_of: vec![(1, vec![2])],
    };
    let want = reference_recursive(&s, &[1, 2]);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, &[1, 2], &log);
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P26: the handles are OPAQUE — u64::MAX items travel
    // verbatim (identities, never arithmetic).
    let s = Scen {
        classes: vec![(u64::MAX, vec![]), (u64::MAX - 1, vec![])],
        zen: vec![u64::MAX],
        children_of: vec![(u64::MAX, vec![u64::MAX - 1])],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, &[u64::MAX], &log);
    assert_eq!(got, vec![u64::MAX, u64::MAX - 1]);
}
