// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateLibraryWidth()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:286`
// (Q1727 — size 17): the OPTIONAL library chain
// («#zen-library-side» VERBATIM — None → the side seam NEVER
// called), the list query (runs BEFORE the guard), the TRIPLE
// guard, the width template «{sum}px» (left-to-right sum), the
// STRICT getPropertyValue equality guard («--zen-library-content-width»
// VERBATIM) and the markResizing delegation. Citation:
// ZenLibrarySpacesSection.mjs:286 — the queue row Q1727 (own
// line, exact, no range). Pins from probe b217_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code
// runs). The f64-Display corner (INFINITY → «inf», NaN → «NaN»)
// — the B215 quirk (documented, NOT fixed).
use rewritten_rust::zen::library::update_library_width;
use std::cell::RefCell;

/// The IN-TEST reference — the width sum + the «px» suffix.
fn ref_width(side_width: f64, cards_w: f64, plus_w: f64) -> String {
    format!("{}px", side_width + cards_w + plus_w)
}

#[allow(clippy::too_many_arguments)]
fn run_width(
    order: &RefCell<Vec<String>>,
    library: Option<u64>,
    hidden: bool,
    side_result: Option<u64>,
    list_result: Option<u64>,
    side_width: f64,
    cards_w: f64,
    plus_w: f64,
    current_prop: &str,
) {
    let current_prop = current_prop.to_string();
    update_library_width(
        library,
        hidden,
        move |lib, sel| {
            order.borrow_mut().push(format!("querySide:{lib}:{sel}"));
            side_result
        },
        |sel| {
            order.borrow_mut().push(format!("queryList:{sel}"));
            list_result
        },
        move |side| {
            order
                .borrow_mut()
                .push(format!("boundsWidth:{side}:{side_width}"));
            side_width
        },
        move |list| {
            order.borrow_mut().push(format!("cardsWidth:{list}"));
            cards_w
        },
        move || {
            order.borrow_mut().push(format!("plusButtonWidth:{plus_w}"));
            plus_w
        },
        move |lib, prop| {
            order.borrow_mut().push(format!("getProp:{lib}:{prop}"));
            current_prop.clone()
        },
        |lib, prop, width| {
            order
                .borrow_mut()
                .push(format!("setProp:{lib}:{prop}:{width}"));
        },
        || order.borrow_mut().push("markResizing".to_string()),
    );
}

#[test]
fn unit_reference_width_sum() {
    // P1: the sum 100 + 200 + 50 = 350 → «350px»; the reference
    // agrees with the setProp leg.
    let order = RefCell::new(Vec::new());
    run_width(
        &order,
        Some(11),
        false,
        Some(22),
        Some(33),
        100.0,
        200.0,
        50.0,
        "1px",
    );
    assert_eq!(ref_width(100.0, 200.0, 50.0), "350px");
    let legs = order.borrow();
    assert_eq!(legs.len(), 8);
    assert!(legs.contains(&"setProp:11:--zen-library-content-width:350px".to_string()));
}

#[test]
fn order_full_path_eight_legs() {
    // P1: the EXACT 8-leg sequence of the full path.
    let order = RefCell::new(Vec::new());
    run_width(
        &order,
        Some(11),
        false,
        Some(22),
        Some(33),
        100.0,
        200.0,
        50.0,
        "1px",
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "querySide:11:#zen-library-side",
            "queryList:.zen-library-spaces",
            "boundsWidth:22:100",
            "cardsWidth:33",
            "plusButtonWidth:50",
            "getProp:11:--zen-library-content-width",
            "setProp:11:--zen-library-content-width:350px",
            "markResizing",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: the TWO selectors + the property literal are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_width(&order, Some(1), false, Some(2), Some(3), 0.0, 0.0, 0.0, "x");
    let legs = order.borrow();
    assert!(legs.contains(&"querySide:1:#zen-library-side".to_string()));
    assert!(legs.contains(&"queryList:.zen-library-spaces".to_string()));
    assert!(legs.contains(&"getProp:1:--zen-library-content-width".to_string()));
    assert!(legs.contains(&"setProp:1:--zen-library-content-width:0px".to_string()));
}

#[test]
fn guard_triple_corners() {
    // P1: the TRIPLE guard — side null / list null / hidden → the
    // queries RAN (2 legs), then the STOP.
    let side_null = RefCell::new(Vec::new());
    run_width(
        &side_null,
        Some(11),
        false,
        None,
        Some(33),
        1.0,
        2.0,
        3.0,
        "x",
    );
    assert_eq!(side_null.borrow().len(), 2);
    let list_null = RefCell::new(Vec::new());
    run_width(
        &list_null,
        Some(11),
        false,
        Some(22),
        None,
        1.0,
        2.0,
        3.0,
        "x",
    );
    assert_eq!(list_null.borrow().len(), 2);
    let hidden = RefCell::new(Vec::new());
    run_width(
        &hidden,
        Some(11),
        true,
        Some(22),
        Some(33),
        1.0,
        2.0,
        3.0,
        "x",
    );
    assert_eq!(hidden.borrow().len(), 2);
    assert!(!hidden.borrow().iter().any(|l| l.starts_with("boundsWidth")));
}

#[test]
fn library_null_side_seam_never_called() {
    // P1: the library-null corner — the side seam is NEVER called
    // (the short-circuit), but the list query STILL RUNS (it
    // precedes the guard) → 1 leg.
    let order = RefCell::new(Vec::new());
    run_width(&order, None, false, Some(22), Some(33), 1.0, 2.0, 3.0, "x");
    let legs = order.borrow();
    assert_eq!(legs.len(), 1);
    assert_eq!(legs[0], "queryList:.zen-library-spaces");
    assert!(!legs.iter().any(|l| l.starts_with("querySide")));
}

#[test]
fn equality_guard_strict() {
    // P1: currentProp === «350px» → NO setProp/markResizing (6
    // legs); the near-miss «350PX» (case) → the FULL path.
    let equal = RefCell::new(Vec::new());
    run_width(
        &equal,
        Some(11),
        false,
        Some(22),
        Some(33),
        100.0,
        200.0,
        50.0,
        "350px",
    );
    let legs = equal.borrow();
    assert_eq!(legs.len(), 6);
    assert!(!legs.iter().any(|l| l.starts_with("setProp")));
    assert!(!legs.iter().any(|l| l == "markResizing"));
    let near = RefCell::new(Vec::new());
    run_width(
        &near,
        Some(11),
        false,
        Some(22),
        Some(33),
        100.0,
        200.0,
        50.0,
        "350PX",
    );
    assert_eq!(near.borrow().len(), 8);
}

#[test]
fn family_mark_resizing_delegation_and_sum_order() {
    // P1: the markResizing leg is the FINAL delegation (the Q1728
    // sibling); the sum order bounds → cards → plus.
    let order = RefCell::new(Vec::new());
    run_width(
        &order,
        Some(11),
        false,
        Some(22),
        Some(33),
        100.0,
        200.0,
        50.0,
        "x",
    );
    let legs = order.borrow();
    assert_eq!(legs[2], "boundsWidth:22:100");
    assert_eq!(legs[3], "cardsWidth:33");
    assert_eq!(legs[4], "plusButtonWidth:50");
    assert_eq!(legs[7], "markResizing");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path stays 8 legs; the width =
    // (i + 200 + 50)px (no drift).
    for i in 0..1000i64 {
        let order = RefCell::new(Vec::new());
        run_width(
            &order,
            Some(i as u64),
            false,
            Some(2),
            Some(3),
            i as f64,
            200.0,
            50.0,
            "x",
        );
        let legs = order.borrow();
        assert_eq!(legs.len(), 8, "iteration {i}");
        assert_eq!(
            legs[6],
            format!("setProp:{}:--zen-library-content-width:{}px", i, i + 250),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // f64 extremes: INFINITY → «infpx» (the B215 Display quirk:
    // «inf» + «px»; JS would render «Infinitypx»); NaN → «NaNpx»;
    // u64::MAX handles.
    let order = RefCell::new(Vec::new());
    run_width(
        &order,
        Some(u64::MAX),
        false,
        Some(u64::MAX),
        Some(0),
        f64::INFINITY,
        0.0,
        0.0,
        "x",
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 8);
    // inf + 0 + 0 = inf → the Rust Display «inf» + «px» → «infpx»
    // (the B215 quirk: JS would render «Infinitypx»).
    assert_eq!(
        legs[6],
        format!("setProp:{}:--zen-library-content-width:infpx", u64::MAX)
    );
    let nan_order = RefCell::new(Vec::new());
    run_width(
        &nan_order,
        Some(1),
        false,
        Some(2),
        Some(3),
        f64::NAN,
        0.0,
        0.0,
        "x",
    );
    // NaN + 0 + 0 = NaN → «NaNpx».
    assert_eq!(
        nan_order.borrow()[6],
        "setProp:1:--zen-library-content-width:NaNpx"
    );
}
