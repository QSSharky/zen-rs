// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#toggleCustomizing()` —
// `src/zen/library/ZenLibrary.mjs:144` (Q1334 — size 7): the flip +
// toggleAttribute("customizing") + optional button leg
// toggleAttribute("checked"). Citation: ZenLibrary.mjs:144 — the
// queue row Q1334 (own line, exact, no range). Pins from probe
// b197_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::toggle_customizing;
use std::cell::Cell;

/// The IN-TEST reference — an independent flip-then-toggle model.
/// Returns the new value; logs the toggle sequence.
fn ref_toggle(customizing: bool, has_button: bool, log: &mut Vec<String>) -> bool {
    // JS: this.customizing = !this.customizing;
    let next = !customizing;
    // JS: this.toggleAttribute("customizing", this.customizing);
    log.push(format!("self:customizing:{next}"));
    // JS: if (this.#customizeButton) { ...toggleAttribute("checked", ...) }
    if has_button {
        log.push(format!("btn:checked:{next}"));
    }
    next
}

#[test]
fn unit_flip_then_self_toggle_literal() {
    // P3: the flip happens FIRST; the element toggle sees the
    // VERBATIM "customizing" literal and the NEW value.
    let mut flag = false;
    let log = std::cell::RefCell::new(Vec::new());
    toggle_customizing(
        &mut flag,
        |name, value| log.borrow_mut().push(format!("self:{name}:{value}")),
        None,
        |_, _, _| (),
    );
    assert!(flag);
    assert_eq!(*log.borrow(), vec!["self:customizing:true"]);
}

#[test]
fn unit_button_leg_literal_and_new_value() {
    // P3: the optional button leg — the VERBATIM "checked" literal,
    // the NEW value, AFTER the self toggle (order witness).
    let mut flag = true;
    let log = std::cell::RefCell::new(Vec::new());
    toggle_customizing(
        &mut flag,
        |name, value| log.borrow_mut().push(format!("self:{name}:{value}")),
        Some(77),
        |button, name, value| log.borrow_mut().push(format!("btn{button}:{name}:{value}")),
    );
    assert!(!flag);
    assert_eq!(
        *log.borrow(),
        vec!["self:customizing:false", "btn77:checked:false"]
    );
}

#[test]
fn unit_button_absent_leg_never_runs() {
    // P3: None (null #customizeButton) — the button seam NEVER
    // runs (counter 0); the flag still flips + self-toggles.
    let mut flag = false;
    let btn_calls = Cell::new(0);
    toggle_customizing(
        &mut flag,
        |_, _| (),
        None,
        |_, _, _| btn_calls.set(btn_calls.get() + 1),
    );
    assert!(flag);
    assert_eq!(btn_calls.get(), 0);
}

#[test]
fn unit_repeated_toggles_flap() {
    // The toggle is an involution on the flag: two calls restore
    // the original value; each call toggles both attributes.
    let mut flag = false;
    let toggles = Cell::new(0);
    for _ in 0..2 {
        toggle_customizing(
            &mut flag,
            |_, _| toggles.set(toggles.get() + 1),
            Some(1),
            |_, _, _| toggles.set(toggles.get() + 1),
        );
    }
    assert!(!flag);
    assert_eq!(toggles.get(), 4); // 2 calls x (self + button)
}

#[test]
fn unit_security_handle_zero_button_present() {
    // Security pin: the button handle 0 (a real handle value — NOT
    // None) still runs the leg (presence, not truthiness).
    let mut flag = false;
    let btn_seen = Cell::new(None::<u64>);
    toggle_customizing(
        &mut flag,
        |_, _| (),
        Some(0),
        |b, _, _| btn_seen.set(Some(b)),
    );
    assert_eq!(btn_seen.get(), Some(0));
}

#[test]
fn family_pair_is_hidden_setter_shape() {
    // Family pin (Q1342 — set isHidden): the sibling setter ALSO
    // flips a flag through a seam sequence — but its order is
    // requestUpdate-FIRST then field-assign (NO flip — the value is
    // assigned, not negated; the asymmetry is the JS's). Witnessed
    // here by the two ports coexisting with distinct shapes.
    let mut hidden = false;
    let updates = Cell::new(0);
    rewritten_rust::zen::library::is_hidden(&mut hidden, || updates.set(updates.get() + 1), true);
    assert!(hidden);
    assert_eq!(updates.get(), 1);
    // the toggle port negates (no assignment of an external value):
    let mut flag = true;
    toggle_customizing(&mut flag, |_, _| (), None, |_, _, _| ());
    assert!(!flag);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (start, button) shape matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let start = i % 2 == 0;
        let has_button = i % 3 == 0;
        let mut expect_log: Vec<String> = Vec::new();
        let expect_out = ref_toggle(start, has_button, &mut expect_log);
        let mut flag = start;
        let port_log = std::cell::RefCell::new(Vec::new());
        toggle_customizing(
            &mut flag,
            |name, value| port_log.borrow_mut().push(format!("self:{name}:{value}")),
            if has_button { Some(1) } else { None },
            |_, name, value| port_log.borrow_mut().push(format!("btn:{name}:{value}")),
        );
        assert_eq!(flag, expect_out, "case {i}");
        assert_eq!(*port_log.borrow(), expect_log, "case {i}");
    }
}
