// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `saveBoost()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1831` (Q0522 — size 13):
// `if (this.currentBoostData == null || !this.currentBoostData
// .changeWasMade) { return; } const boost = gZenBoostsManager
// .loadBoostFromStore(this.boostInfo.domain, this.boostInfo.id);
// boost.boostEntry.boostData = this.currentBoostData;
// gZenBoostsManager.saveBoostToStore(boost);` — the THREE-state guard
// (Option<bool>: None = data null/undefined via the loose == null;
// Some(false) = the falsy flag; Some(true) = proceed); the write-back leg
// (w-seam B240) runs BEFORE the save leg; the domain/id ride RAW. Pins from
// probe b250_probe.js V1–V7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::save_boost;
use std::cell::RefCell;

#[test]
fn unit_none_data_silent() {
    // V1: the null/undefined data (None) → the guard returns — zero legs.
    let calls = std::cell::Cell::new(0);
    save_boost(
        None,
        Some("d.com"),
        Some("uuid-1"),
        |_, _| {
            calls.set(calls.get() + 1);
            7
        },
        |_| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_flag_false_silent() {
    // V2: the falsy flag (Some(false)) → !changeWasMade returns — zero legs.
    let calls = std::cell::Cell::new(0);
    save_boost(
        Some(false),
        Some("d.com"),
        Some("uuid-1"),
        |_, _| {
            calls.set(calls.get() + 1);
            7
        },
        |_| calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_flag_true_three_legs_order() {
    // V3: the truthy flag runs the THREE legs in order: load → write-back →
    // save.
    let order = RefCell::new(Vec::new());
    save_boost(
        Some(true),
        Some("d.com"),
        Some("uuid-1"),
        |dom, id| {
            order.borrow_mut().push(format!("load:{dom:?}:{id:?}"));
            7
        },
        |handle| order.borrow_mut().push(format!("write:{handle}")),
        |handle| order.borrow_mut().push(format!("save:{handle}")),
    );
    assert_eq!(
        *order.borrow(),
        vec!["load:Some(\"d.com\"):Some(\"uuid-1\")", "write:7", "save:7"]
    );
}

#[test]
fn unit_raw_falsy_domain_id_flow() {
    // V4: the boostInfo members ride RAW — null and "" flow into the load
    // seam verbatim (the load-position precedent).
    let pairs: [(Option<&str>, Option<&str>); 4] = [
        (None, None),
        (Some(""), Some("")),
        (None, Some("")),
        (Some(""), None),
    ];
    for &(dom, id) in &pairs {
        let seen = RefCell::new(Vec::<(Option<String>, Option<String>)>::new());
        save_boost(
            Some(true),
            dom,
            id,
            |d, i| {
                seen.borrow_mut()
                    .push((d.map(|s| s.to_string()), i.map(|s| s.to_string())));
                7
            },
            |_| (),
            |_| (),
        );
        assert_eq!(
            *seen.borrow(),
            vec![(dom.map(|s| s.to_string()), id.map(|s| s.to_string()))],
            "pair {dom:?}/{id:?}"
        );
    }
}

#[test]
fn unit_writeback_before_save() {
    // V5: the write-back leg (boost.boostEntry.boostData = ...) runs BEFORE
    // the save leg (order witness).
    let order = RefCell::new(Vec::new());
    save_boost(
        Some(true),
        Some("d.com"),
        Some("u"),
        |_, _| 7,
        |_| order.borrow_mut().push("write"),
        |_| order.borrow_mut().push("save"),
    );
    assert_eq!(*order.borrow(), vec!["write", "save"]);
}

#[test]
fn unit_handle_flows_load_to_both_legs() {
    // The resolved handle from the load leg flows into BOTH the write-back
    // and the save legs (one handle, two consumers — identity witness).
    let handles = RefCell::new(Vec::new());
    save_boost(
        Some(true),
        Some("d.com"),
        Some("u"),
        |_, _| 42,
        |h| handles.borrow_mut().push(h),
        |h| handles.borrow_mut().push(h),
    );
    assert_eq!(*handles.borrow(), vec![42, 42]);
}

#[test]
fn unit_guard_three_state_matrix() {
    // V7: the legs fire IFF Some(true) — the three-state guard matrix
    // (None/Some(false) silent; Some(true) fires; the typed seam absorbs the
    // non-bool falsy flag cases as Some(false) semantics — documented).
    for &state in &[None, Some(false), Some(true)] {
        let calls = std::cell::Cell::new(0);
        save_boost(
            state,
            Some("d"),
            Some("u"),
            |_, _| {
                calls.set(calls.get() + 1);
                7
            },
            |_| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
        );
        let expect = if state == Some(true) { 3usize } else { 0usize };
        assert_eq!(calls.get(), expect, "state {state:?}");
    }
}

#[test]
fn purity_1000_guard_matrix() {
    // Purity x1000: the guard decision matches the independent reference
    // over the state spread — stable answers, no drift (the i%4 spread
    // covers None/Some(false)/Some(true) + a falsy-domain corner).
    for i in 0..1000 {
        let state = match i % 4 {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => None,
        };
        let dom = if i % 8 == 0 { None } else { Some("d.com") };
        let calls = std::cell::Cell::new(0);
        save_boost(
            state,
            dom,
            Some("u"),
            |_, _| {
                calls.set(calls.get() + 1);
                7
            },
            |_| calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
        );
        let expect = if state == Some(true) { 3usize } else { 0usize };
        assert_eq!(calls.get(), expect, "case {i}");
    }
}
