// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async onSaveBoostClick()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1580` (Q0514 — size 12):
// `const success = await gZenBoostsManager.exportBoost(this.editorWindow,
// this.currentBoostData); if (success) { this.openerWindow.gZenUIManager
// .showToast("zen-panel-ui-boosts-exported-message"); }` — the MIRROR of
// onLoadBoostClick (Q0515 DONE): the async resolution host-side, the truthy
// guard port-side, the l10n id VERBATIM port-side. Pins from probe
// b250_probe.js S1–S7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::{on_load_boost_click, on_save_boost_click};
use std::cell::RefCell;

/// The VERBATIM l10n id — an independent byte-for-byte witness.
const L10N_ID: &str = "zen-panel-ui-boosts-exported-message";

#[test]
fn unit_success_fires_toast() {
    // S1: the truthy resolution runs the showToast leg.
    let order = RefCell::new(Vec::<String>::new());
    on_save_boost_click(true, |id| order.borrow_mut().push(id.to_string()));
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn unit_falsy_silent() {
    // S2: the falsy resolution (false) → SILENT — zero legs (probe S2).
    let order = RefCell::new(Vec::<String>::new());
    on_save_boost_click(false, |id| order.borrow_mut().push(id.to_string()));
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_l10n_id_verbatim() {
    // S3/S5: the leg carries the VERBATIM l10n id — exact bytes.
    let got = RefCell::new(String::new());
    on_save_boost_click(true, |id| *got.borrow_mut() = id.to_string());
    assert_eq!(
        got.borrow().as_str(),
        "zen-panel-ui-boosts-exported-message"
    );
    assert_eq!(got.borrow().as_str(), L10N_ID);
}

#[test]
fn unit_toast_exactly_once() {
    // S4: one call with the truthy resolution — exactly one leg.
    let calls = std::cell::Cell::new(0);
    on_save_boost_click(true, |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_false_then_true_sequence() {
    // The guard is per-call: a false call is silent, the NEXT true call fires
    // (no sticky state — the port is pure per-call).
    let order = RefCell::new(Vec::<String>::new());
    on_save_boost_click(false, |id| order.borrow_mut().push(id.to_string()));
    on_save_boost_click(true, |id| order.borrow_mut().push(id.to_string()));
    on_save_boost_click(false, |id| order.borrow_mut().push(id.to_string()));
    assert_eq!(order.borrow().len(), 1);
    assert_eq!(order.borrow()[0], L10N_ID);
}

#[test]
fn family_mirror_on_load_boost_click() {
    // S6/S7 family pin: the MIRROR shape — onLoadBoostClick (Q0515 DONE) and
    // onSaveBoostClick share the async-resolution + truthy-guard structure:
    // a falsy resolution leaves BOTH ports silent; a truthy resolution fires
    // BOTH ports' legs (witness: identical guard decisions).
    for &truthy in &[false, true] {
        let load_order = RefCell::new(Vec::new());
        on_load_boost_click(
            if truthy { Some(7) } else { None },
            |_| load_order.borrow_mut().push("set"),
            || load_order.borrow_mut().push("visuals"),
            || load_order.borrow_mut().push("anim"),
        );
        let save_order = RefCell::new(Vec::<String>::new());
        on_save_boost_click(truthy, |id| save_order.borrow_mut().push(id.to_string()));
        assert_eq!(
            load_order.borrow().is_empty(),
            save_order.borrow().is_empty(),
            "guard decisions diverge at truthy={truthy}"
        );
    }
}

#[test]
fn purity_1000_guard_alternation() {
    // Purity x1000: the leg fires IFF the resolution is truthy — stable
    // answers across the alternating spread (the i%2 witness), no drift.
    for i in 0..1000 {
        let success = i % 2 == 0;
        let calls = std::cell::Cell::new(0);
        on_save_boost_click(success, |_| calls.set(calls.get() + 1));
        assert_eq!(calls.get(), usize::from(success), "case {i}");
    }
}
