// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onResetPinButtonMouseOver(tab, event)`
// — `src/zen/tabs/ZenPinnedTabManager.mjs:213` (Q3003 — size 4):
// the hovered-field set + the accel-key leg. Citation:
// ZenPinnedTabManager.mjs:213 — the queue row Q3003 (own line,
// exact, no range). Pins from probe b198_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::on_reset_pin_button_mouse_over;
use std::cell::Cell;

/// The IN-TEST reference — an independent set-then-accel model.
/// Returns the field value observed AT the accel leg.
fn ref_mouse_over(
    hovered: &mut Option<u64>,
    tab: u64,
    event: u64,
    accel: impl FnOnce(u64, &Option<u64>),
) -> Option<u64> {
    // JS: this._tabWithResetPinButtonHovered = tab; — FIRST.
    *hovered = Some(tab);
    // JS: this._onAccelKeyChange(event); — the EVENT handle.
    let seen = hovered.clone();
    accel(event, &seen);
    seen
}

#[test]
fn unit_field_set_to_some_tab() {
    // The hovered field receives Some(tab) — the tab handle verbatim.
    let mut hovered = None;
    on_reset_pin_button_mouse_over(&mut hovered, 42, 99, |_| ());
    assert_eq!(hovered, Some(42));
}

#[test]
fn unit_field_overwrites_previous_hover() {
    // The set OVERWRITES (no guard): a previous hovered tab is
    // replaced (the JS assignment semantics).
    let mut hovered = Some(7);
    on_reset_pin_button_mouse_over(&mut hovered, 42, 99, |_| ());
    assert_eq!(hovered, Some(42));
}

#[test]
fn unit_accel_receives_event_not_tab() {
    // P4 witness: the accel leg receives the EVENT handle (99) —
    // NOT the tab (42).
    let mut hovered = None;
    let accel_seen = Cell::new(u64::MAX);
    on_reset_pin_button_mouse_over(&mut hovered, 42, 99, |e| accel_seen.set(e));
    assert_eq!(accel_seen.get(), 99);
}

#[test]
fn unit_field_set_before_accel_leg_structural() {
    // P4 witness: the field ALREADY holds the tab when the accel
    // leg runs (the JS sequence — set FIRST). The order is
    // STRUCTURALLY guaranteed by the port (the assignment precedes
    // the seam call — the borrow checker forbids a closure from
    // reading the field under the &mut borrow; the B195 init/uninit
    // and B197 is_hidden precedents); the reference model pins the
    // observable sequence:
    let mut ref_hovered = None;
    let seen_at_accel = Cell::new(None::<u64>);
    ref_mouse_over(&mut ref_hovered, 5, 6, |_, hovered_at| {
        seen_at_accel.set(*hovered_at)
    });
    assert_eq!(seen_at_accel.get(), Some(5));
    // and the port's observable end state:
    let mut hovered = None;
    on_reset_pin_button_mouse_over(&mut hovered, 5, 6, |_| ());
    assert_eq!(hovered, Some(5));
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) never panic.
    let mut hovered = None;
    on_reset_pin_button_mouse_over(&mut hovered, u64::MAX, 0, |e| {
        assert_eq!(e, 0);
    });
    assert_eq!(hovered, Some(u64::MAX));
}

#[test]
fn family_pair_mouse_out_deletes_the_field() {
    // Family pin (Q3004 — onResetPinButtonMouseOut): the sibling
    // leg DELETES the same field (None reset) after its sublabel
    // leg — the pair shares the `_tabWithResetPinButtonHovered`
    // state; over sets, out clears (witnessed by the round-trip).
    let mut hovered = None;
    on_reset_pin_button_mouse_over(&mut hovered, 42, 99, |_| ());
    assert_eq!(hovered, Some(42));
    rewritten_rust::zen::tabs::on_reset_pin_button_mouse_out(&mut hovered, 42, |_, _| ());
    assert_eq!(hovered, None);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (tab, event) shape matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let tab = i as u64;
        let event = tab + 1;
        let mut expect_hovered = None;
        let seen_at_accel = ref_mouse_over(&mut expect_hovered, tab, event, |e, hovered_at| {
            assert_eq!(e, event);
            assert_eq!(hovered_at, &Some(tab));
        });
        let mut actual_hovered = None;
        on_reset_pin_button_mouse_over(&mut actual_hovered, tab, event, |_| ());
        assert_eq!(actual_hovered, seen_at_accel, "case {i}");
        assert_eq!(actual_hovered, expect_hovered, "case {i}");
    }
}
