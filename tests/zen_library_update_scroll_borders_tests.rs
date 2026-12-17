// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateScrollBorders(body)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:356`
// (Q1733 — size 11): `if (!body) { return; } const max = body
// .scrollHeight - body.clientHeight; body.toggleAttribute
// ("scrolled-top", body.scrollTop > 1); body.toggleAttribute
// ("scrolled-bottom", max > 1 && body.scrollTop < max - 1);` —
// the falsy-body guard + the TWO VERBATIM attribute names + the
// threshold corners. Citation: ZenLibrarySpacesSection.mjs:356 —
// the queue row Q1733 (own line, exact, no range). Pins from
// probe b214_probe.js P5 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::library::update_scroll_borders;
use std::cell::RefCell;

/// The IN-TEST reference — an independent threshold model.
fn ref_borders(scroll_height: f64, client_height: f64, scroll_top: f64) -> (bool, bool) {
    // JS: max = scrollHeight - clientHeight; top: scrollTop > 1;
    // bottom: max > 1 && scrollTop < max - 1.
    let max = scroll_height - client_height;
    (scroll_top > 1.0, max > 1.0 && scroll_top < max - 1.0)
}

fn run(
    order: &RefCell<Vec<String>>,
    body: Option<u64>,
    scroll_height: f64,
    client_height: f64,
    scroll_top: f64,
) {
    update_scroll_borders(
        body,
        |_| {
            order.borrow_mut().push("metrics".to_string());
            (scroll_height, client_height, scroll_top)
        },
        |handle, name, flag| {
            order
                .borrow_mut()
                .push(format!("toggle:{handle}:{name}:{flag}"));
        },
    );
}

#[test]
fn unit_null_body_silent() {
    // P5: the falsy body → ZERO legs (the metrics read NEVER
    // runs — guard-before-read witness).
    let order = RefCell::new(Vec::new());
    run(&order, None, 100.0, 80.0, 5.0);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_normal_both_true() {
    // P5: the normal case — top true (5 > 1), bottom true
    // (20 > 1 && 5 < 19).
    let order = RefCell::new(Vec::new());
    run(&order, Some(7), 100.0, 80.0, 5.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "metrics".to_string(),
            "toggle:7:scrolled-top:true".to_string(),
            "toggle:7:scrolled-bottom:true".to_string()
        ]
    );
}

#[test]
fn unit_top_threshold_exclusive() {
    // P5: the scrollTop == 1 corner — top FALSE (strict >),
    // bottom still true (max > 1 && 1 < max - 1).
    let order = RefCell::new(Vec::new());
    run(&order, Some(7), 100.0, 80.0, 1.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "metrics".to_string(),
            "toggle:7:scrolled-top:false".to_string(),
            "toggle:7:scrolled-bottom:true".to_string()
        ]
    );
}

#[test]
fn unit_bottom_max_threshold() {
    // P5: the max == 1 corner — bottom FALSE (max > 1 strict);
    // the top also false (scrollTop 0).
    let order = RefCell::new(Vec::new());
    run(&order, Some(7), 81.0, 80.0, 0.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "metrics".to_string(),
            "toggle:7:scrolled-top:false".to_string(),
            "toggle:7:scrolled-bottom:false".to_string()
        ]
    );
}

#[test]
fn unit_bottom_edge_strict() {
    // P5: the scrollTop == max - 1 corner — bottom FALSE (strict
    // <); scrollTop == max - 1.001 → true.
    let order = RefCell::new(Vec::new());
    run(&order, Some(7), 100.0, 80.0, 19.0);
    assert_eq!(order.borrow()[2], "toggle:7:scrolled-bottom:false");
    let order2 = RefCell::new(Vec::new());
    run(&order2, Some(7), 100.0, 80.0, 18.999);
    assert_eq!(order2.borrow()[2], "toggle:7:scrolled-bottom:true");
}

#[test]
fn unit_attribute_names_verbatim_in_order() {
    // P5: the TWO VERBATIM attribute names («scrolled-top» /
    // «scrolled-bottom») reach the seam in order (top FIRST).
    let names = RefCell::new(Vec::new());
    update_scroll_borders(
        Some(3),
        |_| (50.0, 40.0, 9.0),
        |_, name, _| names.borrow_mut().push(name.to_string()),
    );
    assert_eq!(
        *names.borrow(),
        vec!["scrolled-top".to_string(), "scrolled-bottom".to_string()]
    );
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the extreme body handle + the inverted
    // metrics (scrollHeight < clientHeight → negative max;
    // negative scrollTop) — no panic; both toggles false.
    let order = RefCell::new(Vec::new());
    run(&order, Some(u64::MAX), 10.0, 100.0, -5.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "metrics".to_string(),
            format!("toggle:{}:scrolled-top:false", u64::MAX),
            format!("toggle:{}:scrolled-bottom:false", u64::MAX)
        ]
    );
}

#[test]
fn family_pair_guard_scope_shapes() {
    // Family pin: the GUARD-scope shapes — the B213
    // on_library_closing null-observer guard skips ONLY the
    // disconnect leg (the rest runs); this falsy-body guard
    // skips EVERYTHING (total silence); witness: the same
    // Option-consumption family, PARTIAL vs TOTAL scope.
    let closing_order = RefCell::new(Vec::new());
    rewritten_rust::zen::library::on_library_closing(
        None,
        &[1],
        |_| closing_order.borrow_mut().push("disconnect".to_string()),
        || closing_order.borrow_mut().push("clearInView".to_string()),
        |_, _| 0,
        |_| closing_order.borrow_mut().push("replace".to_string()),
        || closing_order.borrow_mut().push("resetPending".to_string()),
        || closing_order.borrow_mut().push("clearTimer".to_string()),
    );
    assert!(!closing_order.borrow().contains(&"disconnect".to_string()));
    assert!(!closing_order.borrow().is_empty(), "the rest runs");
    let borders_order = RefCell::new(Vec::new());
    run(&borders_order, None, 100.0, 80.0, 5.0);
    assert!(borders_order.borrow().is_empty(), "total silence");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 threshold
    // spread + the i%5 null-body corner).
    for i in 0..1000 {
        let body = if i % 5 == 0 { None } else { Some(i as u64) };
        let scroll_height = [100.0, 81.0, 80.0, 100.0][i % 4];
        let client_height = 80.0;
        let scroll_top = [5.0, 1.0, 0.0, 19.0][i % 4];
        let order = RefCell::new(Vec::new());
        run(&order, body, scroll_height, client_height, scroll_top);
        if body.is_none() {
            assert!(order.borrow().is_empty(), "case {i}");
        } else {
            let (top, bottom) = ref_borders(scroll_height, client_height, scroll_top);
            assert_eq!(
                *order.borrow(),
                vec![
                    "metrics".to_string(),
                    format!("toggle:{}:scrolled-top:{top}", i as u64),
                    format!("toggle:{}:scrolled-bottom:{bottom}", i as u64)
                ],
                "case {i}"
            );
        }
    }
}
