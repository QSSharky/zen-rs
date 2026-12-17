// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSearchInput()` —
// `src/zen/folders/ZenFolders.mjs:911` (Q1152 — size 13): the
// search input handler (lowercased query + CASE-SENSITIVE label
// substring test; per-item hidden toggling; the found counter;
// the no-results visibility). Pins from probe b151_probe.js
// P8–P10 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolders.mjs:911 — the queue
// row Q1152 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::on_search_input;

/// The no-results element handle the host resolves.
const NO_RESULTS: u64 = 77;

fn run(search_value: &str, items: &[(u64, Option<String>)], log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    on_search_input(
        search_value,
        items,
        move || {
            l1.borrow_mut().push("get-no-results".to_string());
            NO_RESULTS
        },
        move |item, hidden| {
            l2.borrow_mut().push(format!("item:{item}:{hidden}"));
        },
        move |no_results, hidden| {
            l3.borrow_mut()
                .push(format!("no-results:{no_results}:{hidden}"));
        },
    );
}

/// Independent reference — a different shape producing the
/// expected record (the None-label throw = the modeled prefix).
fn reference(search_value: &str, items: &[(u64, Option<String>)]) -> Vec<String> {
    let query = search_value.to_lowercase();
    let mut log = Vec::new();
    let mut found_tabs = 0;
    for (item, label) in items {
        match label {
            Some(label) => {
                let found = label.contains(&query);
                log.push(format!("item:{item}:{}", !found));
                if found {
                    found_tabs += 1;
                }
            }
            None => return log, // the modeled mid-loop throw
        }
    }
    log.push("get-no-results".to_string());
    log.push(format!("no-results:{NO_RESULTS}:{}", found_tabs > 0));
    log
}

#[test]
fn unit_query_lowercased_labels_case_sensitive() {
    // P8: query "BAR" → "bar"; «bar» MATCHES (found → visible),
    // «BAR» and «Foo» do NOT (the case-sensitive substring —
    // the query was lowercased, the label was NOT); foundTabs=1
    // → the no-results element is HIDDEN.
    let items = [
        (1u64, Some("Foo".to_string())),
        (2, Some("bar".to_string())),
        (3, Some("BAR".to_string())),
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    run("BAR", &items, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "item:1:true".to_string(),
            "item:2:false".to_string(),
            "item:3:true".to_string(),
            "get-no-results".to_string(),
            "no-results:77:true".to_string(),
        ]
    );
}

#[test]
fn unit_no_matches_shows_no_results() {
    // P10: zero matches → ALL items hidden AND the no-results
    // element SHOWN (hidden = false — the inverted polarity).
    let items = [(1u64, Some("Foo".to_string()))];
    let log = Rc::new(RefCell::new(Vec::new()));
    run("zzz", &items, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "item:1:true".to_string(),
            "get-no-results".to_string(),
            "no-results:77:false".to_string(),
        ]
    );
}

#[test]
fn unit_all_match_hides_no_results() {
    // P9: every item matches → all visible (hidden=false);
    // foundTabs>0 → no-results HIDDEN.
    let items = [
        (1u64, Some("foo".to_string())),
        (2, Some("barfoo".to_string())),
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    run("f", &items, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "item:1:false".to_string(),
            "item:2:false".to_string(),
            "get-no-results".to_string(),
            "no-results:77:true".to_string(),
        ]
    );
}

#[test]
fn unit_empty_children_no_results_shown() {
    // An EMPTY list → zero per-item writes; foundTabs=0 → the
    // no-results element SHOWN.
    let log = Rc::new(RefCell::new(Vec::new()));
    run("f", &[], &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get-no-results".to_string(),
            "no-results:77:false".to_string(),
        ]
    );
}

#[test]
fn unit_null_label_throws_midloop_prefix() {
    // The None data-label → JS null.includes THROWS mid-loop
    // (the tabs_popup initTabsPopup precedent): the offending
    // item is NOT written, later items are NEVER reached, and
    // the no-results write NEVER happens (the modeled prefix).
    let items = [
        (1u64, Some("a".to_string())),
        (2, None),
        (3, Some("a".to_string())),
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    run("a", &items, &log);
    assert_eq!(*log.borrow(), vec!["item:1:false".to_string()]);
}

#[test]
fn unit_no_results_write_follows_all_items() {
    // The no-results element write (get + set) comes AFTER the
    // per-item writes (the statement order).
    let items = [(1u64, Some("x".to_string())), (2, Some("y".to_string()))];
    let log = Rc::new(RefCell::new(Vec::new()));
    run("z", &items, &log);
    let rec = log.borrow().clone();
    let get_pos = rec.iter().position(|e| e == "get-no-results").expect("get");
    let last_item = rec
        .iter()
        .rposition(|e| e.starts_with("item:"))
        .expect("item");
    assert!(last_item < get_pos, "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (query × items shapes) against the independent
    // reference.
    let queries = ["", "f", "BAR", "bar", "zzz"];
    let item_sets: Vec<Vec<(u64, Option<String>)>> = vec![
        vec![],
        vec![(1, Some("foo".to_string()))],
        vec![(1, Some("Foo".to_string())), (2, Some("bar".to_string()))],
        vec![(1, None), (2, Some("x".to_string()))],
        vec![
            (3, Some("z".to_string())),
            (4, None),
            (5, Some("zzz".to_string())),
        ],
    ];
    for query in queries {
        for items in &item_sets {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(query, items, &log);
            assert_eq!(*log.borrow(), reference(query, items), "query={query}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let items = [
        (1u64, Some("Foo".to_string())),
        (2, Some("bar".to_string())),
    ];
    let want = reference("BAR", &items);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run("BAR", &items, &log);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The item handles are OPAQUE — u64::MAX travels verbatim
    // into the hidden writes (identities, never arithmetic).
    let items = [(u64::MAX, Some("f".to_string())), (u64::MAX - 1, None)];
    let log = Rc::new(RefCell::new(Vec::new()));
    run("f", &items, &log);
    assert_eq!(
        *log.borrow(),
        vec![format!("item:{}:false", u64::MAX)], // the None at MAX-1 throws after
    );
}
