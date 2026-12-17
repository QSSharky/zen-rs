// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async onLoadBoostClick()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1596` (Q0515 — size 8):
// `const data = await gZenBoostsManager.importBoost(this
// .editorWindow); if (data) { this.currentBoostData = data;
// this.updateAllVisuals(); this.windowImportAnimation(); }` —
// the async import resolution host-side; the TRUTHY GUARD
// port-side. Citation: ZenBoostsEditor.mjs:1596 — the queue row
// Q0515 (own line, exact, no range). Pins from probe b210_probe.js
// P5 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::boosts::on_load_boost_click;
use std::cell::RefCell;

/// The IN-TEST reference — an independent truthy-guard model.
fn ref_load_click(seen: &mut Vec<String>, data: Option<u64>) {
    // JS: if (data) { set; visuals; anim; } — silent on falsy.
    if let Some(value) = data {
        seen.push(format!("set:{value}"));
        seen.push("visuals".to_string());
        seen.push("anim".to_string());
    }
}

#[test]
fn unit_null_silent_no_legs() {
    // P5: the None (falsy import result) runs ZERO legs — the
    // handler is SILENT (no set, no visuals, no anim).
    let seen = RefCell::new(Vec::new());
    on_load_boost_click(
        None,
        |v| seen.borrow_mut().push(format!("set:{v}")),
        || seen.borrow_mut().push("visuals".to_string()),
        || seen.borrow_mut().push("anim".to_string()),
    );
    assert!(seen.borrow().is_empty());
}

#[test]
fn unit_data_runs_three_legs() {
    // P5: Some(data) runs ALL THREE inner legs.
    let seen = RefCell::new(Vec::new());
    on_load_boost_click(
        Some(3),
        |v| seen.borrow_mut().push(format!("set:{v}")),
        || seen.borrow_mut().push("visuals".to_string()),
        || seen.borrow_mut().push("anim".to_string()),
    );
    assert_eq!(seen.borrow().len(), 3);
}

#[test]
fn unit_order_set_visuals_anim() {
    // P5 order witness: set FIRST, visuals SECOND, anim THIRD.
    let order = RefCell::new(Vec::new());
    on_load_boost_click(
        Some(1),
        |_| order.borrow_mut().push("set"),
        || order.borrow_mut().push("visuals"),
        || order.borrow_mut().push("anim"),
    );
    assert_eq!(*order.borrow(), vec!["set", "visuals", "anim"]);
}

#[test]
fn unit_data_forwards_verbatim() {
    // The imported data handle flows verbatim into the set seam.
    let seen = std::cell::Cell::new(0);
    on_load_boost_click(Some(555), |v| seen.set(v), || (), || ());
    assert_eq!(seen.get(), 555);
}

#[test]
fn unit_legs_once_each() {
    // One call in — one set + one visuals + one anim (no repeat).
    let calls = std::cell::Cell::new(0);
    on_load_boost_click(
        Some(1),
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_extreme_handle_no_panic() {
    // Security pin: the extreme data handle flows through the legs.
    let seen = std::cell::Cell::new(0);
    on_load_boost_click(Some(u64::MAX), |v| seen.set(v), || (), || ());
    assert_eq!(seen.get(), u64::MAX);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — a None call stays silent, then a
    // Some call runs the legs (two independent invocations).
    let calls = std::cell::Cell::new(0);
    on_load_boost_click(None, |_| calls.set(calls.get() + 1), || (), || ());
    assert_eq!(calls.get(), 0);
    on_load_boost_click(Some(2), |_| calls.set(calls.get() + 1), || (), || ());
    assert_eq!(calls.get(), 1);
}

#[test]
fn family_pair_truthy_guard_shape() {
    // Family pin: the JS truthiness-guard family — the B208
    // preview_url port returns None EARLY when the path is falsy
    // (the URI leg never runs); this handler runs NO legs when the
    // import result is falsy (witness: both ports skip their tails
    // on a falsy input, run them on a truthy one).
    let uri_calls = std::cell::Cell::new(0);
    rewritten_rust::zen::library::preview_url(
        true,
        "",
        |_| true,
        |_| {
            uri_calls.set(uri_calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(uri_calls.get(), 0, "empty path skips the URI leg");
    let calls = std::cell::Cell::new(0);
    on_load_boost_click(None, |_| calls.set(calls.get() + 1), || (), || ());
    assert_eq!(calls.get(), 0, "None import skips all legs");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%2 spread covers
    // the None AND the Some branches).
    for i in 0..1000 {
        let data = if i % 2 == 0 { None } else { Some(i as u64) };
        let mut expect = Vec::new();
        ref_load_click(&mut expect, data);
        let seen = RefCell::new(Vec::new());
        on_load_boost_click(
            data,
            |v| seen.borrow_mut().push(format!("set:{v}")),
            || seen.borrow_mut().push("visuals".to_string()),
            || seen.borrow_mut().push("anim".to_string()),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
