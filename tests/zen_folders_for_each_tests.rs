// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the ZenFolders `forEach`
// callbacks — ONE dispatch, TWO sites (the B120 precedent):
// `src/zen/folders/ZenFolders.mjs:796` (Q1147 — size 3: the
// createFolder state flush — `gBrowser.TabStateFlusher.flush(
// tab.linkedBrowser)` per tab) and `src/zen/folders/
// ZenFolders.mjs:1777` (Q1183 — size 3: the collapse indent
// loop — `setFolderIndentation([tab], group, true)` — the
// SINGLE-element array + the VERBATIM literal true «for
// collapse»). The cluster siblings (map, sort, filter) are
// NAME-ONLY per the B138 lesson. Pins from probe b145_probe.js
// P2/P3 (Node v24 host-language reimplementation; NOT
// original-code runs). Citations: ZenFolders.mjs:796/:1777 —
// the queue rows Q1147/Q1183 (exact lines, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::callbacks_ops::{for_each, ForEachSite};

#[derive(Debug)]
struct Scen {
    tabs: Vec<u64>,
    group: u64,
    linked_browsers: Vec<(u64, u64)>, // tab -> linkedBrowser
}

fn run(s: &Scen, site: ForEachSite, log: &Rc<RefCell<Vec<String>>>) {
    for_each(
        site,
        &s.tabs,
        s.group,
        {
            let l = Rc::clone(log);
            move |t| {
                l.borrow_mut().push(format!("lb:{}", t));
                s.linked_browsers
                    .iter()
                    .find(|(x, _)| *x == t)
                    .map(|(_, b)| *b)
                    .unwrap_or(0)
            }
        },
        {
            let l = Rc::clone(log);
            move |b| {
                l.borrow_mut().push(format!("flush:{}", b));
            }
        },
        {
            let l = Rc::clone(log);
            move |tabs, g, v| {
                let joined = tabs
                    .iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                l.borrow_mut()
                    .push(format!("indent:[{}]:{}:{}", joined, g, v));
            }
        },
    );
}

/// Independent reference — the flush site: flush(lb(tab)) per
/// tab, tab order; the indent site: indent([tab], group, true).
fn reference(s: &Scen, site: ForEachSite) -> Vec<String> {
    let mut log = Vec::new();
    for &tab in &s.tabs {
        match site {
            ForEachSite::FlushLinkedBrowser => {
                let b = s
                    .linked_browsers
                    .iter()
                    .find(|(x, _)| *x == tab)
                    .map(|(_, b)| *b)
                    .unwrap_or(0);
                log.push(format!("lb:{}", tab));
                log.push(format!("flush:{}", b));
            }
            ForEachSite::IndentForCollapse => {
                log.push(format!("indent:[{}]:{}:{}", tab, s.group, true));
            }
        }
    }
    log
}

#[test]
fn unit_flush_site_chain_per_tab() {
    // P2: the flush site — flush(linkedBrowser(tab)) per tab,
    // tab order (the read THEN the flush per tab).
    let s = Scen {
        tabs: vec![5, 6],
        group: 77,
        linked_browsers: vec![(5, 500), (6, 600)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::FlushLinkedBrowser, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "lb:5".to_string(),
            "flush:500".to_string(),
            "lb:6".to_string(),
            "flush:600".to_string()
        ]
    );
}

#[test]
fn unit_flush_site_ignores_other_seams() {
    // The flush site NEVER fires the indent seam (and the
    // group is unused there — the site documents it).
    let s = Scen {
        tabs: vec![5],
        group: 77,
        linked_browsers: vec![(5, 500)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::FlushLinkedBrowser, &log);
    assert!(!log.borrow().iter().any(|e| e.starts_with("indent")));
}

#[test]
fn unit_indent_site_single_element_array_literal() {
    // P3: the indent site — setFolderIndentation([tab], group,
    // true): the SINGLE-element array, the group, and the
    // VERBATIM literal true (the JS «for collapse» comment).
    let s = Scen {
        tabs: vec![5, 6],
        group: 77,
        linked_browsers: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::IndentForCollapse, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "indent:[5]:77:true".to_string(),
            "indent:[6]:77:true".to_string()
        ]
    );
}

#[test]
fn unit_indent_site_ignores_other_seams() {
    // The indent site NEVER fires the linked-browser/flush
    // seams (no tab-state access in the collapse loop).
    let s = Scen {
        tabs: vec![5],
        group: 77,
        linked_browsers: vec![(5, 500)],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::IndentForCollapse, &log);
    assert!(!log.borrow().iter().any(|e| e.starts_with("lb")));
    assert!(!log.borrow().iter().any(|e| e.starts_with("flush")));
}

#[test]
fn unit_empty_tabs_zero_calls() {
    // Both sites — empty tabs: ZERO seam calls.
    let s = Scen {
        tabs: vec![],
        group: 77,
        linked_browsers: vec![],
    };
    for site in [
        ForEachSite::FlushLinkedBrowser,
        ForEachSite::IndentForCollapse,
    ] {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&s, site, &log);
        assert!(log.borrow().is_empty(), "{site:?}");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Both sites × the scenario matrix against the reference.
    let scenarios = vec![
        Scen {
            tabs: vec![],
            group: 1,
            linked_browsers: vec![],
        },
        Scen {
            tabs: vec![5],
            group: 77,
            linked_browsers: vec![(5, 500)],
        },
        Scen {
            tabs: vec![1, 2, 3],
            group: 9,
            linked_browsers: vec![(1, 10), (3, 30)], // 2: absent → 0
        },
    ];
    for site in [
        ForEachSite::FlushLinkedBrowser,
        ForEachSite::IndentForCollapse,
    ] {
        for (i, s) in scenarios.iter().enumerate() {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(s, site, &log);
            assert_eq!(
                *log.borrow(),
                reference(s, site),
                "{site:?} scenario {i}: {s:?}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls per site — the identical record each time.
    let s = Scen {
        tabs: vec![5, 6],
        group: 77,
        linked_browsers: vec![(5, 500), (6, 600)],
    };
    for site in [
        ForEachSite::FlushLinkedBrowser,
        ForEachSite::IndentForCollapse,
    ] {
        let want = reference(&s, site);
        for i in 0..1000 {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(&s, site, &log);
            assert_eq!(*log.borrow(), want, "{site:?} i={i}");
        }
    }
}

#[test]
fn security_opaque_handles() {
    // The handles are OPAQUE — u64::MAX tab/browser/group
    // travel verbatim (the literal true is unaffected).
    let s = Scen {
        tabs: vec![u64::MAX],
        group: u64::MAX,
        linked_browsers: vec![(u64::MAX, u64::MAX)],
    };
    let log_f = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::FlushLinkedBrowser, &log_f);
    assert_eq!(
        *log_f.borrow(),
        vec![format!("lb:{}", u64::MAX), format!("flush:{}", u64::MAX)]
    );
    let log_i = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::IndentForCollapse, &log_i);
    assert_eq!(
        *log_i.borrow(),
        vec![format!("indent:[{}]:{}:true", u64::MAX, u64::MAX)]
    );
}

#[test]
fn family_link_indent_literal_true_q1159() {
    // The FAMILY pin: the indent seam carries the VERBATIM
    // literal true — the SAME «for collapse» convention as
    // the Q1159 setFolderIndentation family (the B143 handler
    // wiring used the identical literal). One read of the
    // log proves it: every entry ends in ":true".
    let s = Scen {
        tabs: vec![1, 2, 3],
        group: 42,
        linked_browsers: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, ForEachSite::IndentForCollapse, &log);
    for entry in log.borrow().iter() {
        assert!(entry.ends_with(":true"), "entry={entry}");
    }
}
