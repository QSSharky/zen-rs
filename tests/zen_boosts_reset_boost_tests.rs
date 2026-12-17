// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetBoost()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1711` (Q0518 — size 6):
// `this.currentBoostData = gZenBoostsManager.getEmptyBoostEntry()
// .boostData; this.updateCurrentBoost(); this.updateAllVisuals();` —
// the empty-entry chain host-side; the FOUR-step order port-side.
// Citation: ZenBoostsEditor.mjs:1711 — the queue row Q0518 (own
// line, exact, no range). Pins from probe b210_probe.js P6 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::reset_boost;
use std::cell::RefCell;

/// The IN-TEST reference — an independent four-step model.
fn ref_reset(seen: &mut Vec<String>, empty: u64) {
    // JS: set(empty) → updateCurrentBoost → updateAllVisuals.
    seen.push(format!("set:{empty}"));
    seen.push("updateCurrent".to_string());
    seen.push("updateAll".to_string());
}

#[test]
fn unit_set_receives_empty_data() {
    // P6: the resolved empty boostData handle reaches the set seam.
    let seen = std::cell::Cell::new(0);
    reset_boost(|| 11, |v| seen.set(v), || (), || ());
    assert_eq!(seen.get(), 11);
}

#[test]
fn unit_order_get_set_updatecurrent_updateall() {
    // P6 order witness: empty FIRST, set SECOND, updateCurrentBoost
    // THIRD, updateAllVisuals FOURTH (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    reset_boost(
        || {
            order.borrow_mut().push("empty");
            1
        },
        |_| order.borrow_mut().push("set"),
        || order.borrow_mut().push("updateCurrent"),
        || order.borrow_mut().push("updateAll"),
    );
    assert_eq!(
        *order.borrow(),
        vec!["empty", "set", "updateCurrent", "updateAll"]
    );
}

#[test]
fn unit_get_empty_runs_before_set() {
    // The empty-entry resolution precedes the write (the witness:
    // at set time the empty seam already ran).
    let empty_done = std::cell::Cell::new(false);
    let set_state = std::cell::Cell::new(0);
    reset_boost(
        || {
            empty_done.set(true);
            1
        },
        |_| {
            if empty_done.get() {
                set_state.set(0);
            } else {
                set_state.set(1);
            }
        },
        || (),
        || (),
    );
    assert_eq!(set_state.get(), 0);
}

#[test]
fn unit_each_leg_once() {
    // One call in — one empty + one set + one updateCurrent + one
    // updateAll (no duplication).
    let calls = std::cell::Cell::new(0);
    reset_boost(
        || {
            calls.set(calls.get() + 1);
            1
        },
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 4);
}

#[test]
fn unit_zero_handle_forwards() {
    // The handle 0 (edge) is a legitimate value — it forwards as-is
    // (no falsy quirk on the port side; the write always runs).
    let seen = std::cell::Cell::new(0);
    reset_boost(|| 0, |v| seen.set(v), || (), || ());
    assert_eq!(seen.get(), 0);
}

#[test]
fn unit_security_extreme_handle_no_panic() {
    // Security pin: the extreme empty-data handle forwards cleanly.
    let seen = std::cell::Cell::new(0);
    reset_boost(|| u64::MAX, |v| seen.set(v), || (), || ());
    assert_eq!(seen.get(), u64::MAX);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls resolve the seams
    // each time with independent handles.
    for expected in [7u64, 0, u64::MAX] {
        let seen = std::cell::Cell::new(0);
        reset_boost(move || expected, |v| seen.set(v), || (), || ());
        assert_eq!(seen.get(), expected);
    }
}

#[test]
fn family_pair_data_write_tails() {
    // Family pin: the data-write tail family — the on_load_boost_click
    // handler ends set → visuals → anim after its truthy guard; this
    // resetter ends set → updateCurrent → updateAll (BOTH write the
    // currentBoostData member first, then refresh visuals; witness:
    // both ports' first inner leg is the set seam).
    let this_first = RefCell::new(Vec::new());
    reset_boost(
        || 5,
        |v| this_first.borrow_mut().push(format!("set:{v}")),
        || this_first.borrow_mut().push("uc".to_string()),
        || this_first.borrow_mut().push("ua".to_string()),
    );
    assert_eq!(
        *this_first.borrow(),
        vec!["set:5".to_string(), "uc".to_string(), "ua".to_string()]
    );
    let sibling_first = RefCell::new(Vec::new());
    rewritten_rust::zen::boosts::on_load_boost_click(
        Some(6),
        |v| sibling_first.borrow_mut().push(format!("set:{v}")),
        || sibling_first.borrow_mut().push("vis".to_string()),
        || sibling_first.borrow_mut().push("anim".to_string()),
    );
    assert_eq!(
        *sibling_first.borrow(),
        vec!["set:6".to_string(), "vis".to_string(), "anim".to_string()]
    );
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // four empty-data handles).
    for i in 0..1000 {
        let empty = i as u64 % 4;
        let mut expect = Vec::new();
        ref_reset(&mut expect, empty);
        let seen = RefCell::new(Vec::new());
        reset_boost(
            || empty,
            |v| seen.borrow_mut().push(format!("set:{v}")),
            || seen.borrow_mut().push("updateCurrent".to_string()),
            || seen.borrow_mut().push("updateAll".to_string()),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
