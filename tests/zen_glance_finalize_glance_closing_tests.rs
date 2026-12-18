// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#finalizeGlanceClosing(setNewID,
// resolve, onTabClose)` — `src/zen/glance/ZenGlanceManager.mjs
// :1375` (Q1266 — size 28 — ASYNC tail): the «animate» removal +
// the GUARD corner (!currentParentTab → 2 legs) + the quickClose
// {clearID: false} delegation + the display «none» + the «fade-out»
// removal + the DUPLICATE «animate» removal (the quirk) + the
// cleanup/reset/animationState delegations + the closingGlance
// write + the quickOpen conditional + the resolve tail — 2/10/11
// legs. Citation: ZenGlanceManager.mjs:1375 — the queue row Q1266
// (own line, exact, no range). Pins from probe b230_probe.js P1
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::finalize_glance_closing;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_fgc(
    order: &RefCell<Vec<String>>,
    parent_tab_present: bool,
    on_tab_close: bool,
    glance_id_present: bool,
) {
    finalize_glance_closing(
        22, // setNewId handle.
        on_tab_close,
        parent_tab_present,
        glance_id_present,
        11, // browserWrapper handle.
        33, // overlay handle.
        44, // currentTab handle.
        |el, attr| {
            order
                .borrow_mut()
                .push(format!("removeAttribute:{el}:{attr}"))
        },
        || {
            order
                .borrow_mut()
                .push("writeClosingGlanceFalse".to_string())
        },
        |clear_id| {
            order
                .borrow_mut()
                .push(format!("quickCloseGlance:{clear_id}"))
        },
        |el, value| order.borrow_mut().push(format!("setDisplay:{el}:{value}")),
        |tab| {
            order
                .borrow_mut()
                .push(format!("cleanupGlanceElements:{tab}"))
        },
        |set_new_id| {
            order
                .borrow_mut()
                .push(format!("resetGlanceState:{set_new_id}"))
        },
        |animating| {
            order
                .borrow_mut()
                .push(format!("setAnimationState:{animating}"))
        },
        || order.borrow_mut().push("quickOpenGlance".to_string()),
        || order.borrow_mut().push("resolve".to_string()),
    );
}

#[test]
fn unit_reference_guard() {
    // P1: the GUARD corner (!parentTabPresent) — 2 legs + early
    // return (the probe P1 guard witness).
    let order = RefCell::new(Vec::new());
    run_fgc(&order, false, false, true);
    assert_eq!(
        *order.borrow(),
        vec!["removeAttribute:11:animate", "writeClosingGlanceFalse"]
    );
}

#[test]
fn order_exact_sequence_full() {
    // P1: the FULL path (!onTabClose + glanceId) — 11 legs in the
    // EXACT JS order; the resolve LAST.
    let order = RefCell::new(Vec::new());
    run_fgc(&order, true, false, true);
    assert_eq!(
        *order.borrow(),
        vec![
            "removeAttribute:11:animate",
            "quickCloseGlance:false",
            "setDisplay:33:none",
            "removeAttribute:33:fade-out",
            "removeAttribute:11:animate",
            "cleanupGlanceElements:44",
            "resetGlanceState:22",
            "setAnimationState:false",
            "writeClosingGlanceFalse",
            "quickOpenGlance",
            "resolve",
        ]
    );
}

#[test]
fn on_tab_close_skips_quick_close() {
    // P1: onTabClose=true → the quickCloseGlance delegation
    // SKIPPED (10 legs — the probe P1 noQuick witness).
    let order = RefCell::new(Vec::new());
    run_fgc(&order, true, true, true);
    let legs = order.borrow();
    assert_eq!(legs.len(), 10);
    assert!(!legs.iter().any(|l| l.starts_with("quickCloseGlance")));
}

#[test]
fn no_glance_id_skips_quick_open() {
    // P1: glanceId absent → the quickOpenGlance delegation
    // SKIPPED (the STRING TRUTHINESS — 10 legs; the probe P1 noId
    // witness).
    let order = RefCell::new(Vec::new());
    run_fgc(&order, true, false, false);
    let legs = order.borrow();
    assert_eq!(legs.len(), 10);
    assert!(!legs.iter().any(|l| l == "quickOpenGlance"));
}

#[test]
fn duplicate_animate_removal() {
    // P1: the DUPLICATE «animate» removal — leg 0 AND leg 4 (the
    // QUIRK — the JS calls removeAttribute twice; NOT fixed).
    let order = RefCell::new(Vec::new());
    run_fgc(&order, true, false, true);
    let legs = order.borrow();
    assert_eq!(legs[0], "removeAttribute:11:animate");
    assert_eq!(legs[4], "removeAttribute:11:animate");
}

#[test]
fn delegation_args_flow() {
    // P1: the delegations carry the handles — cleanupGlanceElements
    // 44 (currentTab); resetGlanceState 22 (setNewId);
    // setAnimationState false; resolve LAST.
    let order = RefCell::new(Vec::new());
    run_fgc(&order, true, false, true);
    let legs = order.borrow();
    assert_eq!(legs[5], "cleanupGlanceElements:44");
    assert_eq!(legs[6], "resetGlanceState:22");
    assert_eq!(legs[7], "setAnimationState:false");
    assert_eq!(legs[10], "resolve");
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 2; the full 11; the onTabClose 10 (the
    // three answer shapes).
    let guard = RefCell::new(Vec::new());
    run_fgc(&guard, false, true, false);
    assert_eq!(guard.borrow().len(), 2);
    let full = RefCell::new(Vec::new());
    run_fgc(&full, true, false, true);
    assert_eq!(full.borrow().len(), 11);
    let no_quick = RefCell::new(Vec::new());
    run_fgc(&no_quick, true, true, true);
    assert_eq!(no_quick.borrow().len(), 10);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard ALWAYS 2; the full ALWAYS 11;
    // the onTabClose ALWAYS 10 (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        run_fgc(&guard, false, i % 2 == 0, i % 3 == 0);
        assert_eq!(guard.borrow().len(), 2, "iteration {i}");
        let full = RefCell::new(Vec::new());
        run_fgc(&full, true, false, true);
        assert_eq!(full.borrow().len(), 11, "iteration {i}");
        let quick = RefCell::new(Vec::new());
        run_fgc(&quick, true, true, true);
        assert_eq!(quick.borrow().len(), 10, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    finalize_glance_closing(
        u64::MAX,
        false,
        true,
        true,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        |el, attr| order.borrow_mut().push(format!("rm:{el}:{attr}")),
        || order.borrow_mut().push("fc".to_string()),
        |c| order.borrow_mut().push(format!("qcg:{c}")),
        |el, v| order.borrow_mut().push(format!("sd:{el}:{v}")),
        |t| order.borrow_mut().push(format!("clean:{t}")),
        |s| order.borrow_mut().push(format!("rgs:{s}")),
        |a| order.borrow_mut().push(format!("sas:{a}")),
        || order.borrow_mut().push("qog".to_string()),
        || order.borrow_mut().push("res".to_string()),
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 11);
    assert_eq!(legs[0], format!("rm:{}:animate", u64::MAX));
    assert_eq!(legs[6], format!("rgs:{}", u64::MAX));
    assert_eq!(legs[10], "res");
}
