// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#startNewRoute()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:229`
// (Q1696 — size 10): the 3-leg draft opener (cancel → contract
// write → filtersOpen). Citation: ZenLibrarySpaceRoutingSection.mjs:229
// — the queue row Q1696 (own line, exact, no range). Pins from
// probe b243_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::space_routing::{start_new_route, Draft};
use std::cell::RefCell;

fn run_snr(order: &RefCell<Vec<String>>, draft_out: &RefCell<Option<Draft>>) {
    start_new_route(
        || {
            order.borrow_mut().push("cancel".to_string());
        },
        |draft| {
            order.borrow_mut().push("draft".to_string());
            *draft_out.borrow_mut() = Some(Draft {
                id: draft.id,
                reference: draft.reference.clone(),
                match_type: draft.match_type.clone(),
                open_in: draft.open_in.clone(),
            });
        },
        |open| {
            order.borrow_mut().push(format!("open:{open}"));
        },
    );
}

fn reference_snr(order: &RefCell<Vec<String>>) {
    // Independent test reference for the original body
    // (ZenLibrarySpaceRoutingSection.mjs:229-237): cancel → the
    // contract { id: null, reference: "", matchType:
    // "contains", openIn: "most-recent-space" } → open=true.
    order.borrow_mut().push("cancel".to_string());
    order.borrow_mut().push("draft".to_string());
    order.borrow_mut().push("open:true".to_string());
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference.
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&port, &draft_out);
    reference_snr(&reference);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn three_leg_order() {
    // The EXACT order: cancel → draft → open:true (probe P2
    // legs witness).
    let order = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&order, &draft_out);
    assert_eq!(
        *order.borrow(),
        vec![
            "cancel".to_string(),
            "draft".to_string(),
            "open:true".to_string(),
        ]
    );
}

#[test]
fn draft_contract_pin() {
    // The DATA-CONTRACT fields (probe P2 contract witness):
    // id None / reference "" / match_type "contains" / open_in
    // the most-recent-space literal.
    let order = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&order, &draft_out);
    let draft = draft_out.borrow();
    match draft.as_ref() {
        Some(draft) => {
            assert!(draft.id.is_none());
            assert_eq!(draft.reference, "");
            assert_eq!(draft.match_type, "contains");
            assert_eq!(draft.open_in, "most-recent-space");
        }
        // Unreachable by construction: the contract leg always
        // fires (probe P2).
        None => assert!(false, "draft contract leg missing"),
    }
}

#[test]
fn constant_literal_pin() {
    // The VERBATIM constant literal «most-recent-space» (the
    // original `:21` MOST_RECENT_SPACE) — pinned as a LITERAL in
    // the test, not via the port constant (independence).
    let order = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&order, &draft_out);
    let draft = draft_out.borrow();
    assert_eq!(
        draft.as_ref().map(|d| d.open_in.as_str()),
        Some("most-recent-space")
    );
}

#[test]
fn filters_open_true() {
    // The w-seam leg carries TRUE (filtersOpen = true).
    let order = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&order, &draft_out);
    assert_eq!(order.borrow()[2], "open:true");
}

#[test]
fn cancel_leg_first() {
    // The cancel leg fires BEFORE the draft write (the JS
    // statement order — left-to-right).
    let order = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&order, &draft_out);
    assert_eq!(order.borrow()[0], "cancel");
}

#[test]
fn literal_leg_counts() {
    // The count: 3 legs (cancel + draft + open).
    let order = RefCell::new(Vec::new());
    let draft_out = RefCell::new(None);
    run_snr(&order, &draft_out);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the legs stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let draft_out = RefCell::new(None);
        run_snr(&order, &draft_out);
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        let draft = draft_out.borrow();
        assert_eq!(
            draft.as_ref().map(|d| d.match_type.as_str()),
            Some("contains")
        );
    }
}
