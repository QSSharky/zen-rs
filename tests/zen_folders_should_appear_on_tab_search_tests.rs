// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#shouldAppearOnTabSearch(tab,
// group)` — `src/zen/folders/ZenFolders.mjs:1009` (Q1156 — size
// 11): the search visibility predicate `!tabIsInActiveGroup &&
// !(tab.hidden || tab.hasAttribute("zen-empty-tab"))`. Pins from
// probe b151_probe.js P4–P7 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenFolders.mjs:1009 — the queue row Q1156 (exact line, no
// ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::should_appear_on_tab_search;

/// The scenario — the active-group membership + the tab facts.
#[derive(Debug)]
struct Scen {
    active_tabs: Vec<u64>,
    hidden: bool,
    empty_tab: bool,
}

fn run(s: &Scen, tab: u64, group: u64, log: &Rc<RefCell<Vec<String>>>) -> bool {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    should_appear_on_tab_search(
        tab,
        group,
        move |g| {
            l1.borrow_mut().push(format!("active-tabs:{g}"));
            s.active_tabs.clone()
        },
        move |t| {
            l2.borrow_mut().push(format!("hidden:{t}"));
            s.hidden
        },
        move |t, a| {
            l3.borrow_mut().push(format!("attr:{t}:{a}"));
            s.empty_tab && a == "zen-empty-tab"
        },
    )
}

#[test]
fn unit_plain_tab_appears() {
    // P4: not in the active group, visible, not empty → true.
    let s = Scen {
        active_tabs: vec![1],
        hidden: false,
        empty_tab: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(run(&s, 9, 5, &log));
}

#[test]
fn unit_active_group_member_excluded() {
    // P5: the tab IS in the group's activeTabs → false (the
    // FIRST clause excludes it — the ORIGINAL comment's
    // rationale: hidden tabs already visible must not show).
    let s = Scen {
        active_tabs: vec![1, 9],
        hidden: false,
        empty_tab: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s, 9, 5, &log));
}

#[test]
fn unit_hidden_tab_excluded() {
    // P6: tab.hidden true → false (the literal attribute
    // representation — NOT the computed visibility).
    let s = Scen {
        active_tabs: vec![],
        hidden: true,
        empty_tab: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s, 9, 5, &log));
}

#[test]
fn unit_zen_empty_tab_excluded() {
    // P7: the «zen-empty-tab» attribute (VERBATIM literal —
    // pinned through the seam argument) → false.
    let s = Scen {
        active_tabs: vec![],
        hidden: false,
        empty_tab: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert!(!run(&s, 9, 5, &log));
    assert!(log.borrow().contains(&"attr:9:zen-empty-tab".to_string()));
}

#[test]
fn unit_short_circuit_read_order() {
    // The && / || SHORT-CIRCUIT read order: in the active group
    // → hidden/attr NEVER read; hidden true → attr NEVER read.
    let s = Scen {
        active_tabs: vec![9],
        hidden: true,
        empty_tab: true,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let _ = run(&s, 9, 5, &log);
    let rec = log.borrow().clone();
    // Only the active-tabs read fires (the first clause is true →
    // the second operand never evaluates).
    assert_eq!(rec, vec!["active-tabs:5".to_string()]);

    let s2 = Scen {
        active_tabs: vec![],
        hidden: true,
        empty_tab: true,
    };
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let _ = run(&s2, 9, 5, &log2);
    let rec2 = log2.borrow().clone();
    // active-tabs + hidden; the || short-circuits → no attr read.
    assert_eq!(
        rec2,
        vec!["active-tabs:5".to_string(), "hidden:9".to_string()]
    );
}

#[test]
fn behavioral_equivalence_matrix() {
    // The full boolean matrix (membership × hidden × empty) —
    // the predicate is exactly the JS boolean expression.
    for in_active in [false, true] {
        for hidden in [false, true] {
            for empty in [false, true] {
                let s = Scen {
                    active_tabs: if in_active { vec![9] } else { vec![] },
                    hidden,
                    empty_tab: empty,
                };
                let log = Rc::new(RefCell::new(Vec::new()));
                let got = run(&s, 9, 5, &log);
                // The independent shape: De Morgan on the JS form.
                let want = !(in_active) && !(hidden || empty);
                assert_eq!(
                    got, want,
                    "active={in_active} hidden={hidden} empty={empty}"
                );
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        active_tabs: vec![1],
        hidden: false,
        empty_tab: false,
    };
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert!(run(&s, 9, 5, &log), "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX tab + group travel
    // verbatim into the reads (identities, never arithmetic).
    let s = Scen {
        active_tabs: vec![u64::MAX],
        hidden: false,
        empty_tab: false,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, u64::MAX - 1, &log);
    assert!(!got); // u64::MAX IS in the active list
    assert!(log
        .borrow()
        .contains(&format!("active-tabs:{}", u64::MAX - 1)));
    assert!(!log
        .borrow()
        .iter()
        .any(|e| e.starts_with("hidden:") || e.starts_with("attr:")));
}
