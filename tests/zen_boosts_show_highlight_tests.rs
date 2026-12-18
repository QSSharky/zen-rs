// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `showHighlight(selection)` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:260` (Q0584 — size
// 32, SYNC): the capped highlight builder. Pins from probe
// b269_probe.js S1–S9 (Node v24 host-language reimplementation; NOT
// original-code runs). The LAST test wires the FULL Q0583
// update_highlight chain (remove_highlight + get_selection + THIS
// port) — the B100 T1/T2 order pins instantiated end-to-end.
use rewritten_rust::zen::boosts::{
    get_selection, remove_highlight, show_highlight, update_highlight,
};
use std::cell::RefCell;

const BOUNDS: (f64, f64, f64, f64) = (100.0, 200.0, 30.0, 40.0);

fn run_show(
    selection: Vec<u64>,
    null_handles: &[u64],
    bounds: (f64, f64, f64, f64),
    log: &RefCell<Vec<String>>,
) {
    let mut next_div = 500_u64;
    show_highlight(
        selection,
        |id| {
            log.borrow_mut().push(format!("get_by_id:{id}"));
            800 + id.len() as u64
        },
        |el, v| log.borrow_mut().push(format!("display:{el}:{v}")),
        |tag| {
            log.borrow_mut().push(format!("create_element:{tag}"));
            let h = next_div;
            next_div += 1;
            h
        },
        |el, cls| log.borrow_mut().push(format!("class_add:{el}:{cls}")),
        |el| {
            log.borrow_mut().push(format!("get_style:{el}"));
            600 + el
        },
        |style, props| {
            let pairs: Vec<String> = props.iter().map(|(k, v)| format!("{k}:{v}")).collect();
            log.borrow_mut()
                .push(format!("assign_style:{style}:{}", pairs.join(",")));
            let keys: Vec<&str> = props.iter().map(|(k, _)| *k).collect();
            log.borrow_mut()
                .push(format!("assign_keys:{}", keys.join(",")));
        },
        |parent, child| {
            log.borrow_mut()
                .push(format!("append_child:{parent}:{child}"))
        },
        |el| {
            log.borrow_mut().push(format!("get_rect:{el}"));
            if null_handles.contains(&el) {
                None
            } else {
                Some(bounds)
            }
        },
    );
}

#[test]
fn unit_container_first_shadow_last() {
    // S1: the container "initial" FIRST, the per-element legs in the
    // middle, the shadow "initial" LAST.
    let log = RefCell::new(Vec::<String>::new());
    run_show(vec![1, 2], &[], BOUNDS, &log);
    let entries = log.borrow();
    assert_eq!(
        entries[0], "get_by_id:highlight-container",
        "container first"
    );
    assert_eq!(entries[1], "display:819:initial", "container show first");
    assert_eq!(
        entries[entries.len() - 2..],
        ["get_by_id:highlight-shadow", "display:816:initial"],
        "shadow last"
    );
}

#[test]
fn unit_empty_selection_two_legs() {
    // S7: the empty selection → the TWO display legs ONLY (the
    // shadow tail is UNCONDITIONAL).
    let log = RefCell::new(Vec::<String>::new());
    run_show(vec![], &[], BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get_by_id:highlight-container",
            "display:819:initial",
            "get_by_id:highlight-shadow",
            "display:816:initial",
        ],
        "empty selection: two display legs only"
    );
}

#[test]
fn unit_cap_100_elements() {
    // S2: 101 elements → EXACTLY 100 divs (the cap check PRECEDES
    // the increment; the 101st breaks before its rect read).
    let log = RefCell::new(Vec::<String>::new());
    run_show((1..=101).collect(), &[], BOUNDS, &log);
    let entries = log.borrow();
    let creates = entries
        .iter()
        .filter(|l| l.starts_with("create_element:div"))
        .count();
    let rects = entries
        .iter()
        .filter(|l| l.starts_with("get_rect:"))
        .count();
    assert_eq!(creates, 100, "the 100-cap");
    assert_eq!(rects, 100, "the 101st element never reads its rect");
}

#[test]
fn edge_null_element_consumes_slot() {
    // S3 (QUIRK): the null element (the None measurement) CONSUMES a
    // counter slot (the counter++ PRECEDES the skip) but creates no
    // div.
    let log = RefCell::new(Vec::<String>::new());
    run_show(vec![0, 1, 2], &[0], BOUNDS, &log);
    let entries = log.borrow();
    let creates = entries
        .iter()
        .filter(|l| l.starts_with("create_element:div"))
        .count();
    let rects = entries
        .iter()
        .filter(|l| l.starts_with("get_rect:"))
        .count();
    assert_eq!(creates, 2, "the null element creates no div");
    assert_eq!(rects, 3, "all three slots read their rect");
}

#[test]
fn unit_assign_key_order_left_first() {
    // S4 (CONTRAST): the LEFT-FIRST key order — the handle_mouse_move
    // sibling assigns TOP first (probe M7).
    let log = RefCell::new(Vec::<String>::new());
    run_show(vec![1], &[], BOUNDS, &log);
    assert_eq!(
        log.borrow()[7],
        "assign_keys:left,top,width,height",
        "LEFT-first keys (the pair contrast)"
    );
}

#[test]
fn unit_geometry_arithmetic() {
    // S5: the −5/−5/+10/+10 arithmetic (the same numbers as the
    // handle_mouse_move pair, the different key order).
    let log = RefCell::new(Vec::<String>::new());
    run_show(vec![1], &[], BOUNDS, &log);
    assert_eq!(
        log.borrow()[6],
        "assign_style:1100:left:95px,top:195px,width:40px,height:50px",
        "the geometry values"
    );
}

#[test]
fn unit_per_element_chain() {
    // S6: the per-element chain order: rect → create → class →
    // style → assign → append (the full 11-leg single-element log).
    let log = RefCell::new(Vec::<String>::new());
    run_show(vec![1], &[], BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "get_by_id:highlight-container",
            "display:819:initial",
            "get_rect:1",
            "create_element:div",
            "class_add:500:highlight",
            "get_style:500",
            "assign_style:1100:left:95px,top:195px,width:40px,height:50px",
            "assign_keys:left,top,width,height",
            "append_child:819:500",
            "get_by_id:highlight-shadow",
            "display:816:initial",
        ],
        "the full single-element chain"
    );
}

#[test]
fn edge_100_nulls_exhaust_cap() {
    // S8: 100 nulls + 1 real element (the 101st) → ZERO divs (the
    // nulls exhaust the counter; the real element sits BEHIND the
    // cap break).
    let log = RefCell::new(Vec::<String>::new());
    let mut selection = vec![0_u64; 100];
    selection.push(1);
    run_show(selection, &[0], BOUNDS, &log);
    let entries = log.borrow();
    let creates = entries
        .iter()
        .filter(|l| l.starts_with("create_element:div"))
        .count();
    let rects = entries
        .iter()
        .filter(|l| l.starts_with("get_rect:"))
        .count();
    assert_eq!(creates, 0, "the nulls exhaust the cap — no divs");
    assert_eq!(rects, 100, "only the 100 null slots read rects");
}

#[test]
fn purity_1000_calls() {
    // 1000 calls × one element: ELEVEN legs each (2 container + 7
    // element + 2 shadow — the assign_style + assign_keys pair
    // counts as two log legs) — the total effect count.
    let log = RefCell::new(Vec::<String>::new());
    for _ in 0..1000 {
        run_show(vec![7], &[], BOUNDS, &log);
    }
    assert_eq!(log.borrow().len(), 11000, "11 legs × 1000 calls");
}

#[test]
fn unit_update_highlight_chain_witness() {
    // The Q0583 update_highlight seam now carries the CONCRETE Q0584
    // port: remove_highlight FIRST (the "none" mirror legs), then
    // get_selection (the Q0599 path + querySelectorAll), then
    // show_highlight (the full build) — the B100 T1/T2 order pins
    // (remove→get→show) instantiated end-to-end.
    let log = RefCell::new(Vec::<String>::new());
    update_highlight(
        || {
            remove_highlight(
                |id| {
                    log.borrow_mut().push(format!("rh:get_by_id:{id}"));
                    800 + id.len() as u64
                },
                |el, v| log.borrow_mut().push(format!("rh:display:{el}:{v}")),
                |el, html| log.borrow_mut().push(format!("rh:inner_html:{el}:{html}")),
            );
        },
        || {
            get_selection(
                || {
                    log.borrow_mut().push("gs:path".to_string());
                    Some("div".to_string())
                },
                |q| {
                    log.borrow_mut().push(format!("gs:query:{q}"));
                    vec![1, 2]
                },
            )
        },
        |selection: Vec<u64>| {
            let mut next_div = 500_u64;
            show_highlight(
                selection,
                |id| {
                    log.borrow_mut().push(format!("sh:get_by_id:{id}"));
                    800 + id.len() as u64
                },
                |el, v| log.borrow_mut().push(format!("sh:display:{el}:{v}")),
                |tag| {
                    log.borrow_mut().push(format!("sh:create:{tag}"));
                    let h = next_div;
                    next_div += 1;
                    h
                },
                |el, cls| log.borrow_mut().push(format!("sh:class:{el}:{cls}")),
                |el| {
                    log.borrow_mut().push(format!("sh:style:{el}"));
                    600 + el
                },
                |style, props| {
                    let keys: Vec<&str> = props.iter().map(|(k, _)| *k).collect();
                    log.borrow_mut()
                        .push(format!("sh:assign:{style}:{}", keys.join(",")));
                },
                |parent, child| log.borrow_mut().push(format!("sh:append:{parent}:{child}")),
                |el| {
                    log.borrow_mut().push(format!("sh:rect:{el}"));
                    Some(BOUNDS)
                },
            );
        },
    );
    let entries = log.borrow();
    assert_eq!(entries.len(), 23, "5 rh legs + 2 gs legs + 16 sh legs");
    assert_eq!(
        entries[0..5],
        [
            "rh:get_by_id:highlight-container",
            "rh:display:819:none",
            "rh:inner_html:819:",
            "rh:get_by_id:highlight-shadow",
            "rh:display:816:none",
        ],
        "remove_highlight legs FIRST (the mirror)"
    );
    assert_eq!(
        entries[5..7],
        ["gs:path", "gs:query:div"],
        "get_selection legs second"
    );
    assert_eq!(
        entries[7], "sh:get_by_id:highlight-container",
        "show_highlight legs LAST"
    );
    assert_eq!(
        entries[22], "sh:display:816:initial",
        "the shadow tail closes the chain"
    );
}
