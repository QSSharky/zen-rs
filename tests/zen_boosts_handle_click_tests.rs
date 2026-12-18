// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#handleClick(event, isZenContent)`
// (the leading-`#` private convention DROPPED, B171) —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:534` (Q0597 — size
// 25, SYNC): the TWO guard blocks + the immediate branch + the
// setState fallback. Pins from probe b267_probe.js H1–H7 (Node v24
// host-language reimplementation; NOT original-code runs). The LAST
// test wires the FULL trio chain (handleClick → handle_select →
// rAF body → set_state) — the handle_select set_state/on_select
// seams need `'static` (Box'd rAF capture) → the chain harness uses
// an Rc log.
use rewritten_rust::zen::boosts::{handle_click, handle_select, set_state, STATE_SELECTING};
use std::cell::RefCell;
use std::rc::Rc;

fn run(
    target: u64,
    doc_el: u64,
    body: u64,
    state: &str,
    is_zen: bool,
    immediate: bool,
    contained: bool,
    log: &RefCell<Vec<String>>,
) {
    handle_click(
        target,
        doc_el,
        body,
        state,
        is_zen,
        immediate,
        |_, _| {
            log.borrow_mut().push("contains".to_string());
            contained
        },
        |el| log.borrow_mut().push(format!("setSelectedElement:{el:?}")),
        |i| log.borrow_mut().push(format!("setRelatedValueIndex:{i}")),
        || log.borrow_mut().push("handleSelect".to_string()),
        |state, data| log.borrow_mut().push(format!("setState:{state}:{data:?}")),
    );
}

#[test]
fn unit_guard1_identity_document_element() {
    // H1: target === documentElement → the guard-1 return BEFORE
    // the contains leg (the || short-circuit — the witness: the
    // contains seam NEVER fires; the log stays empty).
    let log = RefCell::new(Vec::<String>::new());
    run(1, 1, 2, STATE_SELECTING, false, false, true, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_guard1_identity_body() {
    // H2: target === body → the guard-1 return (no contains, no
    // legs).
    let log = RefCell::new(Vec::<String>::new());
    run(2, 1, 2, STATE_SELECTING, false, false, true, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_guard1_not_contained() {
    // H3: neither identity + NOT contained → the guard-1 return;
    // the contains seam FIRES (the log has exactly one entry).
    let log = RefCell::new(Vec::<String>::new());
    run(5, 1, 2, STATE_SELECTING, false, false, false, &log);
    assert_eq!(*log.borrow(), vec!["contains".to_string()]);
}

#[test]
fn unit_guard2_state() {
    // H4: the state !== SELECTING guard — the return AFTER the
    // contains leg (immediate is irrelevant).
    let log = RefCell::new(Vec::<String>::new());
    run(5, 1, 2, "selected", false, true, true, &log);
    assert_eq!(*log.borrow(), vec!["contains".to_string()]);
}

#[test]
fn unit_guard2_zen() {
    // H5: isZenContent (state SELECTING) — the guard-2 return.
    let log = RefCell::new(Vec::<String>::new());
    run(5, 1, 2, STATE_SELECTING, true, false, true, &log);
    assert_eq!(*log.borrow(), vec!["contains".to_string()]);
}

#[test]
fn unit_immediate_branch() {
    // H6: the immediate branch — setSelectedElement(target) +
    // setRelatedValueIndex(0) + handleSelect; the setState leg does
    // NOT fire (the early return).
    let log = RefCell::new(Vec::<String>::new());
    run(5, 1, 2, STATE_SELECTING, false, true, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "contains".to_string(),
            "setSelectedElement:Some(5)".to_string(),
            "setRelatedValueIndex:0".to_string(),
            "handleSelect".to_string(),
        ]
    );
}

#[test]
fn unit_non_immediate_fallback() {
    // H7: the non-immediate fallback — setState(STATE_SELECTED,
    // target) ONLY (no field writes, no handleSelect).
    let log = RefCell::new(Vec::<String>::new());
    run(5, 1, 2, STATE_SELECTING, false, false, true, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "contains".to_string(),
            "setState:selected:Some(5)".to_string()
        ]
    );
}

#[test]
fn purity_1000_matrix() {
    // H7b: the target × state × zen × immediate × contained matrix
    // ×1000 against the INDEPENDENT reference.
    let targets = [1u64, 2, 5, 7];
    let states = [STATE_SELECTING, "selected", "weird"];
    for i in 0..1000usize {
        let t = targets[i % targets.len()];
        let st = states[(i >> 2) % states.len()];
        let zen = (i >> 4) % 2 == 0;
        let imm = (i >> 6) % 2 == 0;
        let contained = (i >> 8) % 3 != 0;
        let log = RefCell::new(Vec::<String>::new());
        run(t, 1, 2, st, zen, imm, contained, &log);
        let l = log.borrow();
        // Independent reference:
        if t == 1 || t == 2 {
            assert!(l.is_empty(), "case {i}");
        } else if !contained {
            assert_eq!(*l, vec!["contains".to_string()], "case {i}");
        } else if st != STATE_SELECTING {
            assert_eq!(*l, vec!["contains".to_string()], "case {i}");
        } else if zen {
            assert_eq!(*l, vec!["contains".to_string()], "case {i}");
        } else if imm {
            assert_eq!(
                *l,
                vec![
                    "contains".to_string(),
                    format!("setSelectedElement:Some({t})"),
                    "setRelatedValueIndex:0".to_string(),
                    "handleSelect".to_string(),
                ],
                "case {i}"
            );
        } else {
            assert_eq!(
                *l,
                vec![
                    "contains".to_string(),
                    format!("setState:selected:Some({t})")
                ],
                "case {i}"
            );
        }
    }
}

// The Q0576 port host-wired (the shared chain harness uses an Rc
// log — the handle_select set_state/on_select seams own Rc clones
// for the `'static` Box'd-rAF capture).
fn set_state_port(log: &Rc<RefCell<Vec<String>>>, state: &str, data: Option<u64>) {
    set_state(
        state,
        data,
        |s| log.borrow_mut().push(format!("port:setCurrentState:{s}")),
        |el| {
            log.borrow_mut()
                .push(format!("port:setSelectedElement:{el:?}"))
        },
        |i| {
            log.borrow_mut()
                .push(format!("port:setRelatedValueIndex:{i}"))
        },
        || log.borrow_mut().push("port:hideHoverDiv".to_string()),
        || {
            log.borrow_mut()
                .push("port:showSelectorComponent".to_string())
        },
        || log.borrow_mut().push("port:updateHighlight".to_string()),
        || {
            log.borrow_mut()
                .push("port:updatePathTextField".to_string())
        },
        || log.borrow_mut().push("port:showHoverDiv".to_string()),
        || {
            log.borrow_mut()
                .push("port:hideSelectorComponent".to_string())
        },
        || log.borrow_mut().push("port:removeHighlight".to_string()),
    );
}

#[test]
fn unit_trio_chain_witness() {
    // The FULL trio chain in one harness: handleClick (immediate) →
    // handle_select (host-wired into the seam) → the rAF body →
    // set_state (host-wired into the rAF-body seam) → the SELECTING
    // branch legs + the onSelect tail. The shared log pins the
    // TOTAL order across the three ports (the B266 U6
    // shared-closure witness precedent, extended to the full call
    // graph).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    // Pre-clones (the handle_select seam closure MOVES its clone —
    // no borrow of `log` after the move):
    let c_sel = Rc::clone(&log);
    let c_idx = Rc::clone(&log);
    let c_hs = Rc::clone(&log);
    let c_tail = Rc::clone(&log);
    // handleClick (immediate branch) — the handle_select seam hosts
    // the Q0581 port (whose set_state seam hosts the Q0576 port):
    handle_click(
        5,
        1,
        2,
        STATE_SELECTING,
        false,
        true,
        |_, _| true,
        move |el: Option<u64>| {
            c_sel
                .borrow_mut()
                .push(format!("hc:setSelectedElement:{el:?}"))
        },
        move |i: u64| {
            c_idx
                .borrow_mut()
                .push(format!("hc:setRelatedValueIndex:{i}"))
        },
        move || {
            c_hs.borrow_mut().push("hc:handleSelect".to_string());
            let lg2 = Rc::clone(&c_hs);
            handle_select(
                || {
                    lg2.borrow_mut().push("hs:getSelectionPath".to_string());
                    Some("div".to_string())
                },
                || lg2.borrow_mut().push("hs:removeHighlight".to_string()),
                || lg2.borrow_mut().push("hs:resetHoverDiv".to_string()),
                |body| {
                    lg2.borrow_mut().push("hs:raf:schedule".to_string());
                    body();
                },
                {
                    let lg3 = Rc::clone(&lg2);
                    move |state: &str, data: Option<u64>| set_state_port(&lg3, state, data)
                },
                {
                    let lg4 = Rc::clone(&lg2);
                    move |path: &str| lg4.borrow_mut().push(format!("hs:onSelect:{path}"))
                },
            );
        },
        move |state: &str, data: Option<u64>| {
            c_tail
                .borrow_mut()
                .push(format!("hc_setState:{state}:{data:?}"))
        },
    );
    let l = log.borrow();
    assert_eq!(l[0], "hc:setSelectedElement:Some(5)");
    assert_eq!(l[1], "hc:setRelatedValueIndex:0");
    assert_eq!(l[2], "hc:handleSelect");
    assert_eq!(l[3], "hs:getSelectionPath");
    assert_eq!(l[4], "hs:removeHighlight");
    assert_eq!(l[5], "hs:resetHoverDiv");
    assert_eq!(l[6], "hs:raf:schedule");
    assert_eq!(l[7], "port:setCurrentState:selecting");
    assert_eq!(l[8], "port:setSelectedElement:None");
    assert_eq!(l[9], "port:showHoverDiv");
    assert_eq!(l[10], "port:hideSelectorComponent");
    assert_eq!(l[11], "port:removeHighlight");
    assert_eq!(l[12], "hs:onSelect:div");
    assert_eq!(l.len(), 13);
}
