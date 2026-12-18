// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#finalizeGlanceOpening(imageDataElement,
// browserElement, resolve)` — `src/zen/glance/ZenGlanceManager.mjs:1030`
// (Q1251 — size 18): the imageData TRUTHINESS guard + the
// conditional remove + the style/attribute BATCH (height 100% +
// width 80% + removeAttribute animate + setAttribute
// has-finished-animation true + removeProperty overflow) + the
// _invalidateCachedTabs + setAnimationState(false) + dispatchEvent
// «GlanceOpen» {bubbles: true} + resolve — 9/10 legs. Citation:
// ZenGlanceManager.mjs:1030 — the queue row Q1251 (own line, exact,
// no range). Pins from probe b226_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::finalize_glance_opening;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_fgo(
    order: &RefCell<Vec<String>>,
    image_data: Option<u64>,
    wrapper: u64,
    overlay: u64,
    tab_container: u64,
    current_tab: u64,
) {
    finalize_glance_opening(
        image_data,
        777, // the DEAD browserElement parameter (the JS-body quirk).
        wrapper,
        overlay,
        tab_container,
        current_tab,
        |element| order.borrow_mut().push(format!("remove:{element}")),
        |owner, value| {
            order
                .borrow_mut()
                .push(format!("setStyleHeight:{owner}:{value}"))
        },
        |owner, value| {
            order
                .borrow_mut()
                .push(format!("setStyleWidth:{owner}:{value}"))
        },
        |owner, name| {
            order
                .borrow_mut()
                .push(format!("removeAttribute:{owner}:{name}"))
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"))
        },
        |owner, name| {
            order
                .borrow_mut()
                .push(format!("removeStyleProperty:{owner}:{name}"))
        },
        |container| {
            order
                .borrow_mut()
                .push(format!("invalidateCachedTabs:{container}"))
        },
        |value| {
            order
                .borrow_mut()
                .push(format!("setAnimationState:{value}"))
        },
        |tab, name, bubbles| {
            order
                .borrow_mut()
                .push(format!("dispatchEvent:{tab}:{name}:{bubbles}"));
        },
        |tab| order.borrow_mut().push(format!("resolve:{tab}")),
    );
}

#[test]
fn unit_reference_present_path() {
    // P2: the reference present-path sequence (10 legs — the
    // remove FIRST).
    let order = RefCell::new(Vec::new());
    run_fgo(&order, Some(33), 44, 55, 66, 77);
    assert_eq!(order.borrow().len(), 10);
    assert_eq!(order.borrow()[0], "remove:33");
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — remove → height → width → removeAttr →
    // setAttr → removeProp → invalidate → animation → dispatch →
    // resolve (the batch quirk: the style/attribute writes stay
    // contiguous).
    let order = RefCell::new(Vec::new());
    run_fgo(&order, Some(33), 44, 55, 66, 77);
    assert_eq!(
        *order.borrow(),
        vec![
            "remove:33",
            "setStyleHeight:44:100%",
            "setStyleWidth:44:80%",
            "removeAttribute:44:animate",
            "setAttribute:44:has-finished-animation:true",
            "removeStyleProperty:55:overflow",
            "invalidateCachedTabs:66",
            "setAnimationState:false",
            "dispatchEvent:77:GlanceOpen:true",
            "resolve:77",
        ]
    );
}

#[test]
fn guard_absent_skips_remove() {
    // P2: the ABSENT imageData corner — 9 legs (the remove leg
    // SKIPPED; the height write is FIRST — the probe P2 absent
    // witness).
    let order = RefCell::new(Vec::new());
    run_fgo(&order, None, 44, 55, 66, 77);
    let legs = order.borrow();
    assert_eq!(legs.len(), 9);
    assert_eq!(legs[0], "setStyleHeight:44:100%");
}

#[test]
fn verbatim_batch_literals() {
    // P2: «100%»/«80%»/«animate»/«has-finished-animation»/true/
    // «overflow» are VERBATIM (the batch quirk comment documents
    // the contiguous writes — FINDINGS).
    let order = RefCell::new(Vec::new());
    run_fgo(&order, None, 44, 55, 66, 77);
    let legs = order.borrow();
    assert!(legs.contains(&"setStyleHeight:44:100%".to_string()));
    assert!(legs.contains(&"setStyleWidth:44:80%".to_string()));
    assert!(legs.contains(&"removeAttribute:44:animate".to_string()));
    assert!(legs.contains(&"setAttribute:44:has-finished-animation:true".to_string()));
    assert!(legs.contains(&"removeStyleProperty:55:overflow".to_string()));
}

#[test]
fn delegation_and_event_legs() {
    // P2: the setAnimationState(false) B223 delegation + the
    // dispatchEvent «GlanceOpen»/true (the Event constructor is
    // host-wired into the seam) + the resolve(currentTab) LAST.
    let order = RefCell::new(Vec::new());
    run_fgo(&order, None, 44, 55, 66, 77);
    let legs = order.borrow();
    assert!(legs.contains(&"setAnimationState:false".to_string()));
    assert!(legs.contains(&"dispatchEvent:77:GlanceOpen:true".to_string()));
    assert_eq!(legs[7], "dispatchEvent:77:GlanceOpen:true");
    assert_eq!(legs[8], "resolve:77"); // the LAST of 9 legs.
}

#[test]
fn dead_browser_element_param() {
    // P2: the browserElement parameter is DEAD in the JS body —
    // the port carries it as _browser_element (the quirk pin: NO
    // leg references handle 777).
    let order = RefCell::new(Vec::new());
    run_fgo(&order, None, 44, 55, 66, 77);
    assert!(!order.borrow().iter().any(|l| l.contains("777")));
}

#[test]
fn literal_leg_counts() {
    // The counts: the present path 10 legs; the absent path 9
    // (the remove conditional).
    let present = RefCell::new(Vec::new());
    run_fgo(&present, Some(1), 2, 3, 4, 5);
    assert_eq!(present.borrow().len(), 10);
    let absent = RefCell::new(Vec::new());
    run_fgo(&absent, None, 2, 3, 4, 5);
    assert_eq!(absent.borrow().len(), 9);
    assert_eq!(
        absent
            .borrow()
            .iter()
            .filter(|l| l.starts_with("remove:"))
            .count(),
        0
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the present path ALWAYS 10; the absent 9
    // (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_fgo(&order, Some(i), i + 1, i + 2, i + 3, i + 4);
        assert_eq!(order.borrow().len(), 10, "iteration {i}");
        let absent = RefCell::new(Vec::new());
        run_fgo(&absent, None, i + 1, i + 2, i + 3, i + 4);
        assert_eq!(absent.borrow().len(), 9, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_fgo(
        &order,
        Some(u64::MAX),
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
    );
    let legs = order.borrow();
    assert_eq!(legs[0], format!("remove:{}", u64::MAX));
    assert_eq!(legs[9], format!("resolve:{}", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_fgo(&zero, Some(0), 0, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 10);
}
