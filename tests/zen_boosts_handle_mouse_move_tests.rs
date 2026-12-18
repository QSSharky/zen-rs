// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleMouseMove(event, isZenContent)`
// (the leading-`#` private convention DROPPED, B171) —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:497` (Q0596 — size
// 30, SYNC): the hover-tracking handler — guard 1 (identity), the
// zen/non-zen branch, guard 2 (state + falsy target), the geometry
// write. Pins from probe b269_probe.js M1–M9 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{handle_mouse_move, STATE_SELECTED, STATE_SELECTING};
use std::cell::RefCell;

const BOUNDS: (f64, f64, f64, f64) = (100.0, 200.0, 30.0, 40.0);

fn run_move(
    event_target: u64,
    is_zen: bool,
    last_over: u64,
    state: &str,
    bounds: (f64, f64, f64, f64),
    log: &RefCell<Vec<String>>,
) {
    handle_mouse_move(
        event_target,
        is_zen,
        last_over,
        state,
        |el| log.borrow_mut().push(format!("set_last_over:{el}")),
        || log.borrow_mut().push("show_hover_div".to_string()),
        || log.borrow_mut().push("hide_hover_div".to_string()),
        |id| {
            log.borrow_mut().push(format!("get_by_id:{id}"));
            900 + id.len() as u64
        },
        |el| {
            log.borrow_mut().push(format!("get_style:{el}"));
            700
        },
        |style, props| {
            let pairs: Vec<String> = props.iter().map(|(k, v)| format!("{k}:{v}")).collect();
            log.borrow_mut()
                .push(format!("assign_style:{style}:{}", pairs.join(",")));
            let keys: Vec<&str> = props.iter().map(|(k, _)| *k).collect();
            log.borrow_mut()
                .push(format!("assign_keys:{}", keys.join(",")));
        },
        |el| {
            log.borrow_mut().push(format!("get_rect:{el}"));
            bounds
        },
    );
}

#[test]
fn unit_identity_match_silent() {
    // M1: lastOverElement === target → the guard-1 return BEFORE
    // everything (no write, no show/hide, no geometry — the log
    // stays EMPTY; the null-model 0 === 0 matches JS null===null).
    let log = RefCell::new(Vec::<String>::new());
    run_move(5, false, 5, STATE_SELECTING, BOUNDS, &log);
    assert!(log.borrow().is_empty(), "identity match must be silent");
    // M8 companion: the identity check PRECEDES the zen branch
    // (zen + identity → still silent).
    run_move(5, true, 5, STATE_SELECTING, BOUNDS, &log);
    assert!(log.borrow().is_empty(), "zen identity match must be silent");
}

#[test]
fn unit_selecting_nonzen_order() {
    // M2: !zen + SELECTING + real target → the FIXED order:
    // write, show, then the geometry chain.
    let log = RefCell::new(Vec::<String>::new());
    run_move(5, false, 0, STATE_SELECTING, BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "set_last_over:5",
            "show_hover_div",
            "get_rect:5",
            "get_by_id:hover-div",
            "get_style:909",
            "assign_style:700:top:195px,left:95px,width:40px,height:50px",
            "assign_keys:top,left,width,height",
        ],
        "the write→show→geometry order"
    );
}

#[test]
fn unit_not_selecting_write_only() {
    // M3: !zen + NOT SELECTING → the write runs, the show does NOT
    // (the SELECTING gate), guard 2 returns (no geometry).
    let log = RefCell::new(Vec::<String>::new());
    run_move(5, false, 0, STATE_SELECTED, BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec!["set_last_over:5"],
        "non-SELECTING: write only, no show, no geometry"
    );
}

#[test]
fn unit_zen_branch_stale_field() {
    // M4 (QUIRK): zen + SELECTING → hide, NO last-over write (the
    // field goes stale), yet the geometry STILL runs (guard 2
    // passes: SELECTING + truthy target).
    let log = RefCell::new(Vec::<String>::new());
    run_move(5, true, 0, STATE_SELECTING, BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "hide_hover_div",
            "get_rect:5",
            "get_by_id:hover-div",
            "get_style:909",
            "assign_style:700:top:195px,left:95px,width:40px,height:50px",
            "assign_keys:top,left,width,height",
        ],
        "the zen leg hides WITHOUT the field write; geometry still runs"
    );
}

#[test]
fn unit_zen_not_selecting_hide_only() {
    // M5: zen + NOT SELECTING → hide ONLY (guard 2 returns on the
    // state leg).
    let log = RefCell::new(Vec::<String>::new());
    run_move(5, true, 0, STATE_SELECTED, BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec!["hide_hover_div"],
        "zen non-SELECTING: hide only"
    );
}

#[test]
fn edge_null_target_show_before_return() {
    // M6 (QUIRK): the null target (handle 0) + !zen + SELECTING →
    // the write(null) + show ALREADY ran in the branch BEFORE the
    // guard-2 falsy return (no geometry).
    let log = RefCell::new(Vec::<String>::new());
    run_move(0, false, 7, STATE_SELECTING, BOUNDS, &log);
    assert_eq!(
        *log.borrow(),
        vec!["set_last_over:0", "show_hover_div"],
        "the null target shows BEFORE the guard-2 return"
    );
}

#[test]
fn unit_geometry_arithmetic_top_first() {
    // M7 + M9: the −5/−5/+10/+10 arithmetic and the TOP-FIRST key
    // order (the show_highlight sibling is LEFT-first — probe S4).
    let log = RefCell::new(Vec::<String>::new());
    run_move(5, false, 0, STATE_SELECTING, BOUNDS, &log);
    let entries = log.borrow();
    assert_eq!(
        entries[5], "assign_style:700:top:195px,left:95px,width:40px,height:50px",
        "the geometry values"
    );
    assert_eq!(
        entries[6], "assign_keys:top,left,width,height",
        "TOP-first keys"
    );
    drop(entries);
    // M9: the fractional format (the JS template keeps the fraction).
    let log2 = RefCell::new(Vec::<String>::new());
    run_move(
        5,
        false,
        0,
        STATE_SELECTING,
        (100.5, 200.25, 30.5, 40.125),
        &log2,
    );
    assert_eq!(
        log2.borrow()[5],
        "assign_style:700:top:195.25px,left:95.5px,width:40.5px,height:50.125px",
        "the fractional geometry"
    );
}

#[test]
fn purity_1000_calls() {
    // 1000 non-identity calls: SEVEN seam legs each (write, show,
    // rect, id, style, assign, keys) — the total effect count.
    let log = RefCell::new(Vec::<String>::new());
    for i in 0..1000_u64 {
        run_move(i + 100, false, 0, STATE_SELECTING, BOUNDS, &log);
    }
    assert_eq!(log.borrow().len(), 7000, "7 legs × 1000 calls");
}
