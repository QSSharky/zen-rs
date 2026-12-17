// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async unpackTabs()` —
// `src/zen/folders/ZenFolder.mjs:162` (Q1095 — size 11): the
// tab-unpacking (collapsed-first + the REVERSED allItems
// iteration + the split-view mapping + the empty-tab branch +
// the throw-model prefix). Pins from probe b154_probe.js
// P7–P12, P25–P26 (Node v24 host-language reimplementation;
// NOT original-code runs). Citation: ZenFolder.mjs:162 — the
// queue row Q1095 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::unpack_tabs;

/// The scenario — the children + the classes + the group map +
/// the split-view set + the empty-tab set.
#[derive(Debug)]
struct Scen {
    children: Vec<u64>,
    start_children: Vec<u64>,
    separator_children: Vec<u64>,
    group_of: Vec<(u64, Option<u64>)>,
    split_view: Vec<u64>,
    empty_tabs: Vec<u64>,
}

impl Scen {
    fn contains(&self, child: u64, class: &str) -> bool {
        match class {
            "zen-tab-group-start" => self.start_children.contains(&child),
            "pinned-tabs-container-separator" => self.separator_children.contains(&child),
            _ => false,
        }
    }
    fn group(&self, tab: u64) -> Option<u64> {
        self.group_of
            .iter()
            .find(|(t, _)| *t == tab)
            .and_then(|(_, g)| *g)
    }
}

fn run(s: &Scen, folder: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    unpack_tabs(
        folder,
        move |f, v| {
            l1.borrow_mut().push(format!("collapse:{f}:{v}"));
        },
        &s.children,
        move |child, class| {
            l2.borrow_mut().push(format!("class:{child}:{class}"));
            s.contains(child, class)
        },
        move |tab| {
            l3.borrow_mut().push(format!("tab-group:{tab}"));
            s.group(tab)
        },
        move |el, attr| {
            l4.borrow_mut().push(format!("attr:{el}:{attr}"));
            match attr {
                "split-view-group" => s.split_view.contains(&el),
                "zen-empty-tab" => s.empty_tabs.contains(&el),
                _ => false,
            }
        },
        {
            let l5 = Rc::clone(&l5);
            move |tab| {
                l5.borrow_mut().push(format!("remove:{tab}"));
            }
        },
        {
            let l6 = Rc::clone(&l6);
            move |tab| {
                l6.borrow_mut().push(format!("ungroup:{tab}"));
            }
        },
    );
}

/// The effect-order reference (the reversed, filtered walk).
fn reference(s: &Scen) -> Vec<String> {
    let mut items: Vec<u64> = s
        .children
        .iter()
        .copied()
        .filter(|c| !s.start_children.contains(c) && !s.separator_children.contains(c))
        .collect();
    items.reverse();
    let mut log = Vec::new();
    for tab in items {
        match s.group(tab) {
            Some(group) => {
                let mapped = if s.split_view.contains(&group) {
                    group
                } else {
                    tab
                };
                if s.empty_tabs.contains(&mapped) {
                    log.push(format!("remove:{mapped}"));
                } else {
                    log.push(format!("ungroup:{mapped}"));
                }
            }
            None => break, // the throw model: the mid-loop prefix.
        }
    }
    log
}

#[test]
fn unit_collapsed_first() {
    // P7: the collapsed=false write is the FIRST effect.
    let s = Scen {
        children: vec![1],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![(1, Some(11))],
        split_view: vec![],
        empty_tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "collapse:5:false");
}

#[test]
fn unit_reversed_iteration() {
    // P8: the REVERSED iteration — [1,2,3] processes 3,2,1.
    let s = Scen {
        children: vec![1, 2, 3],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![(1, Some(11)), (2, Some(12)), (3, Some(13))],
        split_view: vec![],
        empty_tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let effects: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("ungroup:"))
        .cloned()
        .collect();
    assert_eq!(
        effects,
        vec![
            "ungroup:3".to_string(),
            "ungroup:2".to_string(),
            "ungroup:1".to_string()
        ]
    );
}

#[test]
fn unit_split_view_mapping() {
    // P9: the item whose group HAS split-view → mapped = the
    // GROUP; the rest map to themselves.
    let s = Scen {
        children: vec![1, 2],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![(1, Some(11)), (2, Some(12))],
        split_view: vec![11],
        empty_tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let effects: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("ungroup:") || e.starts_with("remove:"))
        .cloned()
        .collect();
    // (reversed: 2 first (mapped 2), then 1 (mapped 11).)
    assert_eq!(
        effects,
        vec!["ungroup:2".to_string(), "ungroup:11".to_string()]
    );
}

#[test]
fn unit_empty_tab_branch() {
    // P10: «zen-empty-tab» → removeTab; else ungroupTab (the
    // VERBATIM attribute through the seam).
    let s = Scen {
        children: vec![1, 2],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![(1, Some(11)), (2, Some(12))],
        split_view: vec![],
        empty_tabs: vec![1],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"remove:1".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"ungroup:2".to_string()), "rec={rec:?}");
    assert!(
        rec.contains(&"attr:11:split-view-group".to_string()),
        "rec={rec:?}"
    );
}

#[test]
fn unit_missing_group_throw_prefix() {
    // P11: the MISSING group → the JS TypeError — the MODELLED
    // MID-LOOP PREFIX: the reversed-first item (3) processed,
    // the offending item (2) throws, item 1 NEVER reached.
    let s = Scen {
        children: vec![1, 2, 3],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![(1, Some(11)), (3, Some(13))], // 2 has NO group
        split_view: vec![],
        empty_tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let effects: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("ungroup:") || e.starts_with("remove:"))
        .cloned()
        .collect();
    assert_eq!(effects, vec!["ungroup:3".to_string()]);
}

#[test]
fn unit_family_pin_shared_filter() {
    // P12: THE family pin — the shared all_items filter drops
    // the start/separator children BEFORE the reverse (they
    // never become tabs).
    let s = Scen {
        children: vec![0, 1, 2, 3],
        start_children: vec![0],
        separator_children: vec![2],
        group_of: vec![(1, Some(11)), (3, Some(13))],
        split_view: vec![],
        empty_tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 5, &log);
    let effects: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("ungroup:") || e.starts_with("remove:"))
        .cloned()
        .collect();
    // (filtered [1,3] → reversed [3,1].)
    assert_eq!(
        effects,
        vec!["ungroup:3".to_string(), "ungroup:1".to_string()]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (shapes × branches) against the reference.
    let cases: Vec<Scen> = vec![
        Scen {
            children: vec![],
            start_children: vec![],
            separator_children: vec![],
            group_of: vec![],
            split_view: vec![],
            empty_tabs: vec![],
        },
        Scen {
            children: vec![1, 2],
            start_children: vec![],
            separator_children: vec![],
            group_of: vec![(1, Some(11)), (2, Some(12))],
            split_view: vec![11],
            empty_tabs: vec![2],
        },
        Scen {
            children: vec![1, 2, 3],
            start_children: vec![0],
            separator_children: vec![],
            group_of: vec![(1, Some(11))],
            split_view: vec![],
            empty_tabs: vec![],
        },
    ];
    for s in cases {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, &log);
        let effects: Vec<String> = log
            .borrow()
            .iter()
            .filter(|e| e.starts_with("ungroup:") || e.starts_with("remove:"))
            .cloned()
            .collect();
        assert_eq!(effects, reference(&s), "children={:?}", s.children);
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = Scen {
        children: vec![1, 2],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![(1, Some(11)), (2, Some(12))],
        split_view: vec![11],
        empty_tabs: vec![2],
    };
    let want = reference(&s);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, 5, &log);
        let effects: Vec<String> = log
            .borrow()
            .iter()
            .filter(|e| e.starts_with("ungroup:") || e.starts_with("remove:"))
            .cloned()
            .collect();
        assert_eq!(effects, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX tabs/groups travel
    // verbatim (identities, never arithmetic).
    let s = Scen {
        children: vec![u64::MAX, u64::MAX - 1],
        start_children: vec![],
        separator_children: vec![],
        group_of: vec![
            (u64::MAX, Some(u64::MAX - 2)),
            (u64::MAX - 1, Some(u64::MAX - 3)),
        ],
        split_view: vec![u64::MAX - 2],
        empty_tabs: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, u64::MAX - 9, &log);
    let effects: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("ungroup:") || e.starts_with("remove:"))
        .cloned()
        .collect();
    // (reversed: MAX-1 first (group MAX-3, no split → mapped
    // MAX-1), then MAX (group MAX-2 split → mapped MAX-2).)
    assert_eq!(
        effects,
        vec![
            format!("ungroup:{}", u64::MAX - 1),
            format!("ungroup:{}", u64::MAX - 2)
        ]
    );
}
