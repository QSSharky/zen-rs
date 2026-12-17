// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updated(changedProperties)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:201`
// (Q1719 — size 14): super + `#fillStrips(false, null,
// #activeCards())` (the rebuild=false + uuids=null VERBATIM
// literals; the activeCards() call INSIDE the port) +
// `#watchCards()` + `#updateLibraryWidth()` + the per-card loop
// (the «.zen-library-space-body» selector → the Q1733 sibling) +
// the conditional renaming branch (has("renaming") FIRST + the
// renaming truthiness + the «.zen-library-space-name-input»
// selector → focus THEN select; the optional input chain).
// Citation: ZenLibrarySpacesSection.mjs:201 — the queue row
// Q1719 (own line, exact, no range). Pins from probe b215_probe.js
// P3 (Node v24 host-language reimplementation; NOT original-code
// runs). The port keeps its unique name in spaces.rs (the glob
// re-export carries it — the B211-B214 pattern).
use rewritten_rust::zen::library::updated;
use std::cell::RefCell;

/// The IN-TEST reference — the leg-sequence model.
fn ref_updated(
    active: &[u64],
    cards: &[u64],
    bodies: &[(u64, Option<u64>)],
    renaming_changed: bool,
    renaming: Option<u64>,
    input: Option<u64>,
) -> Vec<String> {
    let mut legs = vec![
        "super".to_string(),
        format!("fill:false:None:{active:?}"),
        "watch".to_string(),
        "libWidth".to_string(),
    ];
    for (card, body) in bodies {
        legs.push(format!("query:{card}:.zen-library-space-body"));
        legs.push(format!("borders:{body:?}"));
    }
    if renaming_changed && renaming.is_some() {
        legs.push("queryInput:.zen-library-space-name-input".to_string());
        if let Some(inp) = input {
            legs.push(format!("focus:{inp}"));
            legs.push(format!("select:{inp}"));
        }
    }
    let _ = (active, cards, renaming);
    legs
}

#[allow(clippy::too_many_arguments)]
fn run_updated(
    order: &RefCell<Vec<String>>,
    active: Vec<u64>,
    cards: &[u64],
    bodies: Vec<(u64, Option<u64>)>,
    renaming_changed: bool,
    renaming: Option<u64>,
    input: Option<u64>,
) {
    let counter = RefCell::new(0usize);
    let bodies_table = RefCell::new(bodies);
    updated(
        || order.borrow_mut().push("super".to_string()),
        move || active.clone(),
        |rebuild, uuids, active_result| {
            order
                .borrow_mut()
                .push(format!("fill:{rebuild}:{uuids:?}:{active_result:?}"))
        },
        || order.borrow_mut().push("watch".to_string()),
        || order.borrow_mut().push("libWidth".to_string()),
        cards,
        |card, selector| {
            let idx = {
                let mut counter_ref = counter.borrow_mut();
                let current = *counter_ref;
                *counter_ref += 1;
                current
            };
            order.borrow_mut().push(format!("query:{card}:{selector}"));
            bodies_table.borrow()[idx].1
        },
        |body| order.borrow_mut().push(format!("borders:{body:?}")),
        renaming_changed,
        renaming,
        |selector| {
            order.borrow_mut().push(format!("queryInput:{selector}"));
            input
        },
        |inp| order.borrow_mut().push(format!("focus:{inp}")),
        |inp| order.borrow_mut().push(format!("select:{inp}")),
    );
}

#[test]
fn unit_order_full_reference() {
    // P3: the full order — super, fill, watch, libWidth, the
    // per-card query/borders pairs, the renaming branch with the
    // focus/select chain (11 legs).
    let order = RefCell::new(Vec::new());
    run_updated(
        &order,
        vec![7, 8],
        &[1, 2],
        vec![(1, Some(101)), (2, Some(102))],
        true,
        Some(7),
        Some(9),
    );
    assert_eq!(
        *order.borrow(),
        ref_updated(
            &[7, 8],
            &[1, 2],
            &[(1, Some(101)), (2, Some(102))],
            true,
            Some(7),
            Some(9),
        )
    );
}

#[test]
fn unit_fill_args_verbatim() {
    // P3: the fill leg — rebuild=false + uuids=None VERBATIM
    // literals; the activeCards() result flows INTO the fill leg
    // (the call happens inside the port).
    let order = RefCell::new(Vec::new());
    run_updated(&order, vec![7, 8], &[], vec![], false, None, None);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[1], "fill:false:None:[7, 8]");
}

#[test]
fn unit_per_card_loop_order() {
    // P3: the per-card loop — the query BEFORE the borders for
    // EACH card; the card order preserved; the selector literal
    // VERBATIM in every query leg.
    let order = RefCell::new(Vec::new());
    run_updated(
        &order,
        vec![],
        &[1, 2, 3],
        vec![(1, Some(101)), (2, None), (3, Some(103))],
        false,
        None,
        None,
    );
    let legs = order.borrow();
    assert_eq!(
        legs[4..],
        [
            "query:1:.zen-library-space-body",
            "borders:Some(101)",
            "query:2:.zen-library-space-body",
            "borders:None",
            "query:3:.zen-library-space-body",
            "borders:Some(103)",
        ]
    );
}

#[test]
fn unit_null_body_forwards_none() {
    // P3: the query returning None → the borders leg STILL runs
    // with None (the JS calls updateScrollBorders(null) — the
    // falsy-body guard lives inside the Q1733 port, NOT here).
    let order = RefCell::new(Vec::new());
    run_updated(&order, vec![], &[5], vec![(5, None)], false, None, None);
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[5], "borders:None");
}

#[test]
fn unit_renaming_branch_gates() {
    // P3: the TWO-part guard — has("renaming") FALSE → NO input
    // leg (even with renaming Some); renaming None → NO input
    // leg (even with has TRUE); both → the input leg runs.
    let silent_has_false = RefCell::new(Vec::new());
    run_updated(
        &silent_has_false,
        vec![],
        &[],
        vec![],
        false,
        Some(7),
        Some(9),
    );
    assert!(!silent_has_false
        .borrow()
        .iter()
        .any(|l| l.starts_with("queryInput")));
    let silent_renaming_none = RefCell::new(Vec::new());
    run_updated(
        &silent_renaming_none,
        vec![],
        &[],
        vec![],
        true,
        None,
        Some(9),
    );
    assert!(!silent_renaming_none
        .borrow()
        .iter()
        .any(|l| l.starts_with("queryInput")));
    let fires = RefCell::new(Vec::new());
    run_updated(&fires, vec![], &[], vec![], true, Some(7), None);
    assert!(fires.borrow().iter().any(|l| l.starts_with("queryInput")));
}

#[test]
fn unit_input_optional_chain() {
    // P3: the input Some → focus THEN select (order); the input
    // None → the queryInput leg runs but NEITHER focus NOR
    // select (the optional chain).
    let some_order = RefCell::new(Vec::new());
    run_updated(&some_order, vec![], &[], vec![], true, Some(7), Some(9));
    let legs = some_order.borrow();
    assert_eq!(
        legs[4..],
        [
            "queryInput:.zen-library-space-name-input",
            "focus:9",
            "select:9",
        ]
    );
    let none_order = RefCell::new(Vec::new());
    run_updated(&none_order, vec![], &[], vec![], true, Some(7), None);
    let legs = none_order.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(legs[4], "queryInput:.zen-library-space-name-input");
}

#[test]
fn purity_x1000() {
    // The leg count follows the pure formula — 4 + 2*cards +
    // (branch ? 1 + (input ? 2 : 0) : 0); 1000 cases with
    // drifting shapes.
    for i in 0..1000u64 {
        let card_count = (i % 4) as usize;
        let cards: Vec<u64> = (0..card_count as u64).map(|c| i + c).collect();
        let bodies: Vec<(u64, Option<u64>)> = cards
            .iter()
            .map(|&c| (c, if i % 5 == 0 { None } else { Some(c * 10) }))
            .collect();
        let branch = i % 3 != 0;
        let renaming = if branch { Some(i) } else { None };
        let input = if i % 2 == 0 { Some(9) } else { None };
        let order = RefCell::new(Vec::new());
        run_updated(&order, vec![i], &cards, bodies, branch, renaming, input);
        let mut expect = 4 + 2 * card_count;
        if branch {
            expect += 1;
            if input.is_some() {
                expect += 2;
            }
        }
        assert_eq!(order.borrow().len(), expect, "case {i}");
    }
}

#[test]
fn security_extreme_handles() {
    // u64::MAX handles pass through VERBATIM; the empty cards
    // + the branch off → exactly the 4 base legs.
    let order = RefCell::new(Vec::new());
    run_updated(
        &order,
        vec![u64::MAX],
        &[u64::MAX],
        vec![(u64::MAX, Some(u64::MAX))],
        true,
        Some(u64::MAX),
        Some(u64::MAX),
    );
    let legs = order.borrow();
    assert_eq!(legs[1], format!("fill:false:None:[{}]", u64::MAX));
    assert_eq!(
        legs[4],
        format!("query:{}:.zen-library-space-body", u64::MAX)
    );
    assert_eq!(legs[5], format!("borders:Some({})", u64::MAX));
    assert_eq!(legs[6], "queryInput:.zen-library-space-name-input");
    assert_eq!(legs[7], format!("focus:{}", u64::MAX));
    assert_eq!(legs[8], format!("select:{}", u64::MAX));
    let empty = RefCell::new(Vec::new());
    run_updated(&empty, vec![], &[], vec![], false, None, None);
    assert_eq!(empty.borrow().len(), 4);
}

#[test]
fn family_fill_literal_differential() {
    // The fill leg carries the rebuild=FALSE literal here — the
    // DIFFERENTIAL pin against the B211 refresh_strips port (the
    // rebuild=TRUE literal + the uuids forward): the two legs
    // must NOT be confused (false/None vs true/uuids).
    let order = RefCell::new(Vec::new());
    run_updated(&order, vec![], &[], vec![], false, None, None);
    let legs = order.borrow();
    assert!(legs[1].starts_with("fill:false:None:"));
    assert!(!legs[1].contains("true"));
    assert!(!legs[1].contains("Some("));
}
