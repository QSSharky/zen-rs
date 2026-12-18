// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `handle_event` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:440` (Q0594 — size
// 38, SYNC, dom-flag). Pins from probe b275_probe.js H1–H12 (Node
// v24 host-language reimplementation; NOT original-code runs). The
// CHAIN-WITNESS test wires the REAL handle_page_change (Q0595 — the
// scroll/resize branch target; the B273 observe D6 form). NAME
// COLLISION: the flat boosts-level `handle_event` is carried by
// zap_overlay_ops (Q0661) — the FULL module path import below (the
// B245/B273 pattern).
use rewritten_rust::zen::boosts::selector_ops::{handle_event, handle_page_change, STATE_SELECTED};
use std::cell::RefCell;

// The scenario: the witness closures ride the SAME log.
struct HeScenario {
    has_closest: bool,
    closest_div_id: Option<String>,
    contains: bool,
}

impl HeScenario {
    fn zen() -> Self {
        HeScenario {
            has_closest: true,
            closest_div_id: Some("zen-div-1".to_string()),
            contains: false,
        }
    }
}

fn run_he(event_type: &str, prevent: bool, sc: &HeScenario, log: &RefCell<Vec<String>>) {
    handle_event(
        event_type,
        prevent,
        // The leg rides ONLY when the guard PASSES (the mirror
        // semantics: «has-closest» = the guard passed, the chain
        // started — probe H9: guard false → NO leg).
        || {
            let has = sc.has_closest;
            if has {
                log.borrow_mut().push("has-closest".to_string());
            }
            has
        },
        |sel| {
            log.borrow_mut().push(format!("closest-div:{sel}"));
            sc.closest_div_id.clone()
        },
        |id| {
            log.borrow_mut().push(format!("zen-contains:{id}"));
            sc.contains
        },
        |is_zen| log.borrow_mut().push(format!("click-branch:{is_zen}")),
        |is_zen| log.borrow_mut().push(format!("mousemove-branch:{is_zen}")),
        || log.borrow_mut().push("page-change-branch".to_string()),
        || log.borrow_mut().push("prevent-default".to_string()),
        || {
            log.borrow_mut()
                .push("stop-immediate-propagation".to_string())
        },
    );
}

// H1 happy click: the isZenContent chain FIRST (has-closest →
// closest-div:«div» → zen-contains), then the click branch carrying
// the COMPUTED is_zen_content (false); prevent=false → NO tail legs.
#[test]
fn handle_event_happy_click_chain() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("click", false, &HeScenario::zen(), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "click-branch:false",
        ]
    );
}

// H2 isZenContent TRUE + click + prevent=true: the branch carries
// TRUE; the TAIL is SKIPPED (the interactable-ids pass-through).
#[test]
fn handle_event_zen_passthrough_skips_tail() {
    let sc = HeScenario {
        contains: true,
        ..HeScenario::zen()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_he("click", true, &sc, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "click-branch:true",
        ]
    );
}

// H3 scroll: the page-change branch + RETURN — the tail NEVER rides
// (even with prevent=true).
#[test]
fn handle_event_scroll_return_no_tail() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("scroll", true, &HeScenario::zen(), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "page-change-branch",
        ]
    );
}

// H4 resize: IDENTICAL to scroll (the or-pattern pair).
#[test]
fn handle_event_resize_or_scroll_pair() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("resize", true, &HeScenario::zen(), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "page-change-branch",
        ]
    );
}

// H5 unknown type: NO branch leg → the TAIL rides (prevent=true).
// The NO-DEFAULT leg: an unknown event.type is NOT silent.
#[test]
fn handle_event_unknown_type_rides_tail() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("focus", true, &HeScenario::zen(), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "prevent-default",
            "stop-immediate-propagation",
        ]
    );
}

// H6 prevent=false: NO tail legs at all — the WHOLE block is under
// if (prevent); stopImmediatePropagation INCLUDED.
#[test]
fn handle_event_no_prevent_no_tail() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("click", false, &HeScenario::zen(), &log);
    assert!(
        !log.borrow().iter().any(
            |l| l.starts_with("stop-immediate-propagation") || l.starts_with("prevent-default")
        ),
        "prevent=false → NO prevent legs"
    );
}

// H7 contextmenu: NO prevent-default, but stopImmediatePropagation
// RIDES (it is OUTSIDE the inner if — quirk).
#[test]
fn handle_event_contextmenu_stop_without_prevent_default() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("contextmenu", true, &HeScenario::zen(), &log);
    assert_eq!(
        &log.borrow()[3..],
        &["stop-immediate-propagation"],
        "contextmenu: prevent-default SKIPPED, stop RIDES"
    );
}

// H8 pointerdown: IDENTICAL to contextmenu (the pair literal).
#[test]
fn handle_event_pointerdown_pair() {
    let log = RefCell::new(Vec::<String>::new());
    run_he("pointerdown", true, &HeScenario::zen(), &log);
    assert_eq!(
        &log.borrow()[3..],
        &["stop-immediate-propagation"],
        "pointerdown: prevent-default SKIPPED, stop RIDES"
    );
}

// H9 hasClosest FALSE: the WHOLE isZenContent block skipped — NO
// chain legs; isZenContent stays false → branch:false + tail ride.
#[test]
fn handle_event_no_closest_method_skips_chain() {
    let sc = HeScenario {
        has_closest: false,
        ..HeScenario::zen()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_he("click", true, &sc, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "click-branch:false",
            "prevent-default",
            "stop-immediate-propagation",
        ]
    );
}

// H10 closest("div") → NULL: the ?? "" semantics — the id is "" and
// zen-contains:"" RIDES (includes("") IS evaluated — quirk).
#[test]
fn handle_event_null_closest_empty_id() {
    let sc = HeScenario {
        closest_div_id: None,
        ..HeScenario::zen()
    };
    let log = RefCell::new(Vec::<String>::new());
    run_he("click", false, &sc, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:",
            "click-branch:false",
        ],
        "the ?? empty-string path: closestID is \"\" and includes(\"\") rides"
    );
}

// CHAIN-WITNESS (the B273 observe D6 form): the scroll branch wired
// to the REAL handle_page_change (Q0595). TWO sub-runs: the
// STATE_SELECTED guard PASSES → update-highlight +
// set-selector-component-position legs ride; the guard FAILS
// (state «other») → the REAL port is SILENT. Both sub-runs prove
// the RETURN semantics: the prevent tail NEVER rides through the
// witness branch.
#[test]
fn handle_event_chain_witness_real_handle_page_change() {
    // Sub-run 1: the guard PASSES (STATE_SELECTED).
    let log = RefCell::new(Vec::<String>::new());
    let sc = HeScenario::zen();
    handle_event(
        "scroll",
        true,
        || {
            let has = sc.has_closest;
            if has {
                log.borrow_mut().push("has-closest".to_string());
            }
            has
        },
        |sel| {
            log.borrow_mut().push(format!("closest-div:{sel}"));
            sc.closest_div_id.clone()
        },
        |id| {
            log.borrow_mut().push(format!("zen-contains:{id}"));
            sc.contains
        },
        |_| log.borrow_mut().push("UNEXPECTED-click-branch".to_string()),
        |_| {
            log.borrow_mut()
                .push("UNEXPECTED-mousemove-branch".to_string())
        },
        || {
            // The branch fires (the marker), THEN the REAL Q0595 port
            // runs inside — STATE_SELECTED passes the guard.
            log.borrow_mut().push("page-change-branch".to_string());
            handle_page_change(
                STATE_SELECTED,
                || log.borrow_mut().push("update-highlight".to_string()),
                || {
                    log.borrow_mut()
                        .push("set-selector-component-position".to_string())
                },
            );
        },
        || {
            log.borrow_mut()
                .push("UNEXPECTED-prevent-default".to_string())
        },
        || {
            log.borrow_mut()
                .push("UNEXPECTED-stop-immediate-propagation".to_string())
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "page-change-branch",
            // The REAL port's legs ride INSIDE the branch.
            "update-highlight",
            "set-selector-component-position",
        ],
        "the REAL handle_page_change legs ride through the scroll branch; \
         the RETURN skips the tail (no UNEXPECTED legs)"
    );

    // Sub-run 2: the guard FAILS («other» != STATE_SELECTED) — the
    // REAL port is SILENT; only the branch marker rides.
    let log = RefCell::new(Vec::<String>::new());
    handle_event(
        "resize",
        true,
        || {
            let has = sc.has_closest;
            if has {
                log.borrow_mut().push("has-closest".to_string());
            }
            has
        },
        |sel| {
            log.borrow_mut().push(format!("closest-div:{sel}"));
            sc.closest_div_id.clone()
        },
        |id| {
            log.borrow_mut().push(format!("zen-contains:{id}"));
            sc.contains
        },
        |_| log.borrow_mut().push("UNEXPECTED-click-branch".to_string()),
        |_| {
            log.borrow_mut()
                .push("UNEXPECTED-mousemove-branch".to_string())
        },
        || {
            log.borrow_mut().push("page-change-branch".to_string());
            handle_page_change(
                "other",
                || {
                    log.borrow_mut()
                        .push("UNEXPECTED-update-highlight".to_string())
                },
                || {
                    log.borrow_mut()
                        .push("UNEXPECTED-set-selector-component-position".to_string())
                },
            );
        },
        || {
            log.borrow_mut()
                .push("UNEXPECTED-prevent-default".to_string())
        },
        || {
            log.borrow_mut()
                .push("UNEXPECTED-stop-immediate-propagation".to_string())
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "has-closest",
            "closest-div:div",
            "zen-contains:zen-div-1",
            "page-change-branch",
        ],
        "the guard FAILS → the REAL port SILENT (no UNEXPECTED legs); \
         the RETURN skips the tail"
    );
}

// H12: purity — identical input twice → identical legs; ×1000 runs
// (the convention).
#[test]
fn handle_event_purity_1000_calls() {
    let first = RefCell::new(Vec::<String>::new());
    run_he("click", true, &HeScenario::zen(), &first);
    let expected = first.into_inner();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        run_he("click", true, &HeScenario::zen(), &log);
        assert_eq!(*log.borrow(), expected, "purity violated");
    }
}
