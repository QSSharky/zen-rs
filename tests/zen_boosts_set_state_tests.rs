// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `setState(newState, data = null)` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:142` (Q0576 — size
// 21, SYNC): the unconditional #currentState write + the NO-default
// switch + the data-IGNORED quirk in the SELECTING branch. Pins
// from probe b267_probe.js S1–S7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{set_state, STATE_SELECTED, STATE_SELECTING};
use std::cell::RefCell;

fn run(state: &str, data: Option<u64>, log: &RefCell<Vec<String>>) {
    set_state(
        state,
        data,
        |s| log.borrow_mut().push(format!("setCurrentState:{s}")),
        |el| log.borrow_mut().push(format!("setSelectedElement:{el:?}")),
        |i| log.borrow_mut().push(format!("setRelatedValueIndex:{i}")),
        || log.borrow_mut().push("hideHoverDiv".to_string()),
        || log.borrow_mut().push("showSelectorComponent".to_string()),
        || log.borrow_mut().push("updateHighlight".to_string()),
        || log.borrow_mut().push("updatePathTextField".to_string()),
        || log.borrow_mut().push("showHoverDiv".to_string()),
        || log.borrow_mut().push("hideSelectorComponent".to_string()),
        || log.borrow_mut().push("removeHighlight".to_string()),
    );
}

#[test]
fn unit_full_chain_selected() {
    // S1: the SELECTED branch — the #currentState write + the data
    // write + the index reset + the FOUR legs in order.
    let log = RefCell::new(Vec::<String>::new());
    run(STATE_SELECTED, Some(9), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "setCurrentState:selected".to_string(),
            "setSelectedElement:Some(9)".to_string(),
            "setRelatedValueIndex:0".to_string(),
            "hideHoverDiv".to_string(),
            "showSelectorComponent".to_string(),
            "updateHighlight".to_string(),
            "updatePathTextField".to_string(),
        ]
    );
}

#[test]
fn unit_selecting_data_ignored() {
    // S2: the SELECTING branch — the data argument is IGNORED
    // (setSelectedElement receives None regardless); the THREE
    // legs in order.
    let log = RefCell::new(Vec::<String>::new());
    run(STATE_SELECTING, Some(9), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "setCurrentState:selecting".to_string(),
            "setSelectedElement:None".to_string(),
            "showHoverDiv".to_string(),
            "hideSelectorComponent".to_string(),
            "removeHighlight".to_string(),
        ]
    );
}

#[test]
fn unit_other_state() {
    // S3: a THIRD state — the switch has NO default → ONLY the
    // #currentState write fires (no legs, no field writes).
    let log = RefCell::new(Vec::<String>::new());
    run("weird", Some(3), &log);
    assert_eq!(*log.borrow(), vec!["setCurrentState:weird".to_string()]);
}

#[test]
fn unit_null_data_default() {
    // S4: the SELECTED branch with data = None (the JS `data = null`
    // default) — setSelectedElement receives None.
    let log = RefCell::new(Vec::<String>::new());
    run(STATE_SELECTED, None, &log);
    assert_eq!(log.borrow()[1], "setSelectedElement:None");
}

#[test]
fn unit_set_current_state_first() {
    // S5: the #currentState write is ALWAYS the FIRST leg — for
    // every state (the unconditional prefix).
    for st in [STATE_SELECTED, STATE_SELECTING, "weird"] {
        let log = RefCell::new(Vec::<String>::new());
        run(st, Some(1), &log);
        assert_eq!(
            log.borrow()[0],
            format!("setCurrentState:{st}"),
            "state {st}"
        );
    }
}

#[test]
fn unit_leg_order() {
    // S6: the leg order inside both branches — SELECTED: hide →
    // show → highlight → pathText; SELECTING: showHover →
    // hideComponent → remove.
    let l1 = RefCell::new(Vec::<String>::new());
    run(STATE_SELECTED, Some(1), &l1);
    assert_eq!(
        &l1.borrow()[3..],
        &[
            "hideHoverDiv".to_string(),
            "showSelectorComponent".to_string(),
            "updateHighlight".to_string(),
            "updatePathTextField".to_string(),
        ]
    );
    let l2 = RefCell::new(Vec::<String>::new());
    run(STATE_SELECTING, Some(1), &l2);
    assert_eq!(
        &l2.borrow()[2..],
        &[
            "showHoverDiv".to_string(),
            "hideSelectorComponent".to_string(),
            "removeHighlight".to_string(),
        ]
    );
}

#[test]
fn purity_1000_matrix() {
    // S7: the state × data matrix ×1000 against the INDEPENDENT
    // reference (the branch shapes spelled out).
    let states: [&str; 4] = [STATE_SELECTED, STATE_SELECTING, "weird", ""];
    let datas: [Option<u64>; 3] = [None, Some(3), Some(77)];
    for i in 0..1000usize {
        let st = states[i % states.len()];
        let d = datas[(i >> 2) % datas.len()];
        let log = RefCell::new(Vec::<String>::new());
        run(st, d, &log);
        if st == STATE_SELECTED {
            let l = log.borrow();
            assert_eq!(l.len(), 7, "case {i}");
            assert_eq!(l[1], format!("setSelectedElement:{d:?}"), "case {i}");
        } else if st == STATE_SELECTING {
            let l = log.borrow();
            assert_eq!(l.len(), 5, "case {i}");
            assert_eq!(l[1], "setSelectedElement:None", "case {i}");
        } else {
            assert_eq!(log.borrow().len(), 1, "case {i}");
        }
    }
}
