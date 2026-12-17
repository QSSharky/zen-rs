// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `deleteBoost()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1486` (Q0510 — size 10):
// `const boost = gZenBoostsManager.loadBoostFromStore(this
// .boostInfo.domain, this.boostInfo.id); gZenBoostsManager
// .deleteBoost(boost); this.currentBoostData = null;
// this.editorWindow.close();` — the FOUR-leg order (load → delete →
// clear → close) port-side. Citation: ZenBoostsEditor.mjs:1486 —
// the queue row Q0510 (own line, exact, no range). Pins from probe
// b210_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::delete_boost;
use std::cell::RefCell;

/// The IN-TEST reference — an independent four-leg model.
fn ref_delete(seen: &mut Vec<&'static str>) {
    // JS: load → deleteBoost → currentBoostData = null → close.
    seen.push("load");
    seen.push("delete");
    seen.push("clear");
    seen.push("close");
}

#[test]
fn unit_load_args_forward() {
    // The domain/id pair reaches the store-load seam verbatim.
    let args = RefCell::new((String::new(), String::new()));
    delete_boost(
        "zen.example",
        "boost-3",
        |d, i| {
            *args.borrow_mut() = (d.to_string(), i.to_string());
            7
        },
        |_| (),
        || (),
        || (),
    );
    assert_eq!(
        *args.borrow(),
        ("zen.example".to_string(), "boost-3".to_string())
    );
}

#[test]
fn unit_order_load_delete_clear_close() {
    // P4 order witness: load FIRST, delete SECOND, clear THIRD,
    // close FOURTH (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    delete_boost(
        "d",
        "i",
        |_, _| {
            order.borrow_mut().push("load");
            7
        },
        |_| order.borrow_mut().push("delete"),
        || order.borrow_mut().push("clear"),
        || order.borrow_mut().push("close"),
    );
    assert_eq!(*order.borrow(), vec!["load", "delete", "clear", "close"]);
}

#[test]
fn unit_delete_receives_loaded_handle() {
    // The deletion seam receives the handle loaded in leg one.
    let seen = std::cell::Cell::new(0);
    delete_boost("d", "i", |_, _| 88, |b| seen.set(b), || (), || ());
    assert_eq!(seen.get(), 88);
}

#[test]
fn unit_clear_runs_after_delete_before_close() {
    // The clear + close legs run IN ORDER after the deletion (the
    // witness: at close time both delete and clear already landed).
    let delete_done = std::cell::Cell::new(false);
    let clear_done = std::cell::Cell::new(false);
    let close_state = std::cell::Cell::new(0);
    delete_boost(
        "d",
        "i",
        |_, _| 7,
        |_| delete_done.set(true),
        || clear_done.set(true),
        || {
            if delete_done.get() && clear_done.get() {
                close_state.set(0);
            } else {
                close_state.set(1);
            }
        },
    );
    assert_eq!(close_state.get(), 0);
}

#[test]
fn unit_each_seam_once() {
    // One call in — one load + one delete + one clear + one close.
    let calls = std::cell::Cell::new(0);
    delete_boost(
        "d",
        "i",
        |_, _| {
            calls.set(calls.get() + 1);
            7
        },
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 4);
}

#[test]
fn unit_security_empty_strings_no_panic() {
    // Security pin: empty domain/id strings flow through all four
    // legs without panic.
    let order = RefCell::new(Vec::new());
    delete_boost(
        "",
        "",
        |_, _| {
            order.borrow_mut().push("load");
            1
        },
        |_| order.borrow_mut().push("delete"),
        || order.borrow_mut().push("clear"),
        || order.borrow_mut().push("close"),
    );
    assert_eq!(*order.borrow(), vec!["load", "delete", "clear", "close"]);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme boost handle flows load → delete.
    let seen = std::cell::Cell::new(0);
    delete_boost("d", "i", |_, _| u64::MAX, |b| seen.set(b), || (), || ());
    assert_eq!(seen.get(), u64::MAX);
}

#[test]
fn family_pair_destructive_vs_constructive() {
    // Family pin: the sibling lifecycle tails — update_current_boost
    // (CONSTRUCTIVE: load → write → commit) vs this port
    // (DESTRUCTIVE: load → delete → clear); the load head is shared
    // (witness: both ports call their load seam with the same
    // arguments — the family_pair in the update_current_boost binary
    // pins the mirror direction).
    let mut expect = Vec::new();
    ref_delete(&mut expect);
    let order = RefCell::new(Vec::new());
    delete_boost(
        "d",
        "i",
        |_, _| {
            order.borrow_mut().push("load");
            7
        },
        |_| order.borrow_mut().push("delete"),
        || order.borrow_mut().push("clear"),
        || order.borrow_mut().push("close"),
    );
    assert_eq!(*order.borrow(), expect);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_delete(&mut expect);
        let order = RefCell::new(Vec::new());
        delete_boost(
            &format!("dom-{i}"),
            &format!("id-{i}"),
            |_, _| {
                order.borrow_mut().push("load");
                7
            },
            |_| order.borrow_mut().push("delete"),
            || order.borrow_mut().push("clear"),
            || order.borrow_mut().push("close"),
        );
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}
