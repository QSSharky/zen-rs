// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handlePopupHidden(event)` —
// `src/zen/folders/ZenFolders.mjs:969` (Q1154 — size 9): the
// popup-hidden handler (the target guard + the FOUR-effect
// sequence). Pins from probe b151_probe.js P11–P12 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:969 — the queue row Q1154 (exact
// line, no ranges). MODULE-PATH import (the B145/B146/B148
// precedent: one `handle_popup_hidden` pre-exists in
// spaces/space_element.rs — no folders-level re-export).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::tabs_popup::handle_popup_hidden;

fn run(event_target: u64, popup: u64, search: u64, target: u64, log: &Rc<RefCell<Vec<String>>>) {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    handle_popup_hidden(
        event_target,
        popup,
        search,
        target,
        move |s, value| {
            l1.borrow_mut().push(format!("value:{s}:{value}"));
        },
        move |t, attr| {
            l2.borrow_mut().push(format!("rmattr:{t}:{attr}"));
        },
        move |s, type_| {
            l3.borrow_mut().push(format!("rmsrch:{s}:{type_}"));
        },
        move |type_| {
            l4.borrow_mut().push(format!("rmdoc:{type_}"));
        },
    );
}

/// Independent reference — a different shape producing the
/// expected record.
fn reference(event_target: u64, popup: u64, search: u64, target: u64) -> Vec<String> {
    if event_target != popup {
        return Vec::new();
    }
    vec![
        format!("value:{search}:"),
        format!("rmattr:{target}:open"),
        format!("rmsrch:{search}:input"),
        "rmdoc:keydown".to_string(),
    ]
}

#[test]
fn unit_target_mismatch_zero_effects() {
    // P11: event.target !== popup → the guard returns; ZERO
    // effects (no value clear, no attribute removal, no
    // listener removals).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(99, 7, 30, 40, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_match_four_effects_in_order() {
    // P12: a matching target → the FOUR effects in the JS
    // statement order: value "" → removeAttribute "open" →
    // search listener "input" → document listener "keydown".
    let log = Rc::new(RefCell::new(Vec::new()));
    run(7, 7, 30, 40, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "value:30:".to_string(),
            "rmattr:40:open".to_string(),
            "rmsrch:30:input".to_string(),
            "rmdoc:keydown".to_string(),
        ]
    );
}

#[test]
fn unit_literals_verbatim_through_seams() {
    // Every literal travels VERBATIM through the seam arguments:
    // the empty string, «open», «input», «keydown».
    let log = Rc::new(RefCell::new(Vec::new()));
    run(1, 1, 2, 3, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"value:2:".to_string()));
    assert!(rec.contains(&"rmattr:3:open".to_string()));
    assert!(rec.contains(&"rmsrch:2:input".to_string()));
    assert!(rec.contains(&"rmdoc:keydown".to_string()));
}

#[test]
fn unit_same_handle_everywhere() {
    // The guard is a STRICT equality — identical handles
    // (event_target == popup) pass; all effects fire with the
    // shared handle.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, 5, 5, 5, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "value:5:".to_string(),
            "rmattr:5:open".to_string(),
            "rmsrch:5:input".to_string(),
            "rmdoc:keydown".to_string(),
        ]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (target × popup × search × target-element)
    // against the independent reference.
    for event_target in [1, 7, 99] {
        for popup in [1, 7] {
            for search in [30, 31] {
                for target in [40, 41] {
                    let log = Rc::new(RefCell::new(Vec::new()));
                    run(event_target, popup, search, target, &log);
                    assert_eq!(
                        *log.borrow(),
                        reference(event_target, popup, search, target),
                        "et={event_target} popup={popup}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 runs (both guard outcomes) — the identical record
    // each time.
    let want_match = reference(7, 7, 30, 40);
    let want_miss = reference(99, 7, 30, 40);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(7, 7, 30, 40, &log);
        assert_eq!(*log.borrow(), want_match, "i={i}");
        let log2 = Rc::new(RefCell::new(Vec::new()));
        run(99, 7, 30, 40, &log2);
        assert_eq!(*log2.borrow(), want_miss, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX search + target travel
    // verbatim into the effects (identities, never arithmetic).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, u64::MAX, u64::MAX, u64::MAX - 1, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            format!("value:{}:", u64::MAX),
            format!("rmattr:{}:open", u64::MAX - 1),
            format!("rmsrch:{}:input", u64::MAX),
            "rmdoc:keydown".to_string(),
        ]
    );
}
