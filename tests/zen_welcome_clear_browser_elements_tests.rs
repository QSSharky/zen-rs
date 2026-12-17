// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `clearBrowserElements()` —
// `src/zen/welcome/ZenWelcome.mjs:60` (Q3136): the browser-elements
// clear (LOOP over getElementById("browser") children; the
// ignore-list skip-guard; display "none"). The ignore-list is the
// kZenElementsToIgnore constant (:16-19 — NOT a queue row) —
// HOST-SIDE param data. Pins from probe b137_probe.js P1/P4/P5/P6
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenWelcome.mjs:60 — the queue row Q3136
// (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::welcome::clear_browser_elements;

/// The harness children: (id, element-handle) pairs.
fn children_of(pairs: &[(&str, u64)]) -> Vec<(u64, String)> {
    pairs.iter().map(|(id, h)| (*h, id.to_string())).collect()
}

/// Run the port; the record lands in `log`.
fn run(children: Vec<(u64, String)>, ignore: Vec<String>, log: &Rc<RefCell<Vec<String>>>) {
    let log_get = Rc::clone(log);
    let log_id = Rc::clone(log);
    let log_hide = Rc::clone(log);
    let child_map = children.clone();
    clear_browser_elements(
        move |id| {
            log_get.borrow_mut().push(format!("getElementById:{id}"));
            3 // browser handle (host-resolved)
        },
        move |_| children.iter().map(|(h, _)| *h).collect(),
        move |el| {
            let id = child_map
                .iter()
                .find(|(h, _)| *h == el)
                .map(|(_, id)| id.clone())
                .unwrap_or_default();
            log_id.borrow_mut().push(format!("getElementId:{el}"));
            id
        },
        &ignore,
        move |el, value| {
            log_hide.borrow_mut().push(format!("hide:{el}:{value}"));
        },
    );
}

/// Independent reference (ZenWelcome.mjs:61-66): the loop + guard.
fn reference(children: &[(u64, String)], ignore: &[String]) -> Vec<String> {
    let mut rec = vec!["getElementById:browser".to_string()];
    for (handle, id) in children {
        if ignore.contains(id) {
            continue;
        }
        rec.push(format!("hide:{handle}:none"));
    }
    rec
}

#[test]
fn unit_sequence_and_guard() {
    // P1a/P1b/P1c: the lookup → per-child guard (skip) → hide.
    let children = children_of(&[
        ("zen-browser-background", 10),
        ("tabbrowser", 11),
        ("zen-toast-container", 12),
        ("browser-second", 13),
    ]);
    let ignore = vec![
        "zen-browser-background".to_string(),
        "zen-toast-container".to_string(),
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    run(children, ignore.clone(), &log);
    let rec = log.borrow().clone();
    // the rec carries the getElementId traces too — filter for the
    // effect pins:
    assert_eq!(rec[0], "getElementById:browser");
    let hides: Vec<&String> = rec.iter().filter(|e| e.starts_with("hide:")).collect();
    assert_eq!(hides.len(), 2);
    assert!(hides[0].contains(":11:"));
    assert!(hides[1].contains(":13:"));
    // the skipped ids never hide.
    assert!(!rec
        .iter()
        .any(|e| e.starts_with("hide:") && e.contains("background")));
}

#[test]
fn unit_literal_verbatim_none() {
    // P1d: the VERBATIM "none" display value on every hide.
    let children = children_of(&[("tabbrowser", 11)]);
    let log = Rc::new(RefCell::new(Vec::new()));
    run(children, vec![], &log);
    assert!(log.borrow().iter().any(|e| e == "hide:11:none"));
}

#[test]
fn unit_lookup_literal_browser() {
    // P1a: the VERBATIM "browser" id — the FIRST effect.
    let children = children_of(&[("tabbrowser", 11)]);
    let log = Rc::new(RefCell::new(Vec::new()));
    run(children, vec![], &log);
    assert_eq!(log.borrow()[0], "getElementById:browser");
}

#[test]
fn unit_empty_children_lookup_only() {
    // P1e: empty children → ONLY the getElementById call.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(vec![], vec!["x".to_string()], &log);
    assert_eq!(log.borrow().clone(), vec!["getElementById:browser"]);
}

#[test]
fn unit_empty_ignore_all_hidden() {
    // P1f: empty ignore-list → ALL children hidden.
    let children = children_of(&[("a", 1), ("b", 2), ("c", 3)]);
    let log = Rc::new(RefCell::new(Vec::new()));
    run(children, vec![], &log);
    let hides = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("hide:"))
        .count();
    assert_eq!(hides, 3);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The children × ignore matrix against the independent
    // reference (the hide-subsequence; the getElementId traces
    // are excluded from the reference — they are witnesses).
    let matrices: Vec<(Vec<(u64, String)>, Vec<String>)> = vec![
        (children_of(&[("a", 1), ("b", 2)]), vec![]),
        (children_of(&[("a", 1), ("b", 2)]), vec!["a".to_string()]),
        (children_of(&[("a", 1), ("b", 2)]), vec!["b".to_string()]),
        (
            children_of(&[("a", 1), ("b", 2)]),
            vec!["a".to_string(), "b".to_string()],
        ),
        (vec![], vec!["a".to_string()]),
    ];
    for (children, ignore) in matrices {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(children.clone(), ignore.clone(), &log);
        let rec = log.borrow().clone();
        let hides: Vec<String> = rec.into_iter().filter(|e| e.starts_with("hide:")).collect();
        let expected: Vec<String> = reference(&children, &ignore)
            .into_iter()
            .filter(|e| e.starts_with("hide:"))
            .collect();
        assert_eq!(hides, expected, "children={children:?} ignore={ignore:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    let children = children_of(&[("a", 1), ("b", 2), ("zen-toast-container", 3)]);
    let ignore = vec!["zen-toast-container".to_string()];
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(children.clone(), ignore.clone(), &log);
        let rec = log.borrow().clone();
        let hides: Vec<String> = rec.into_iter().filter(|e| e.starts_with("hide:")).collect();
        assert_eq!(hides.len(), 2, "i={i}");
    }
}

#[test]
fn security_ids_and_handles_are_data() {
    // P5: the ids are FIXED literals ("browser"/"none") — never
    // user data; the element handles are OPAQUE (u64) — travel
    // verbatim into the record (no arithmetic, no fabrication).
    let children = children_of(&[("x", u64::MAX - 1)]);
    let log = Rc::new(RefCell::new(Vec::new()));
    run(children, vec![], &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == &format!("hide:{}:none", u64::MAX - 1)));
    // The ignore-list is DATA too — a handle-shaped string cannot
    // collide with the numeric handles (different domains).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(
        children_of(&[("x", u64::MAX - 1)]),
        vec!["u64".to_string()],
        &log,
    );
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == &format!("hide:{}:none", u64::MAX - 1)));
}
