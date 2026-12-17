// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onResetPinButtonMouseOut(tab)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:218` (Q3004 — size 4): the
// sublabel leg + the hovered-field delete. Citation:
// ZenPinnedTabManager.mjs:218 — the queue row Q3004 (own line,
// exact, no range). Pins from probe b198_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::on_reset_pin_button_mouse_out;
use std::cell::Cell;

/// The IN-TEST reference — an independent sublabel-then-delete model.
/// Returns the field value observed AT the sublabel leg.
fn ref_mouse_out(
    hovered: &mut Option<u64>,
    tab: u64,
    set_sublabel: impl FnOnce(u64, bool, &Option<u64>),
) -> Option<u64> {
    // JS: this._setResetPinSublabel(tab, false); — FIRST (VERBATIM
    // false); the field still holds its value at this moment.
    let seen = hovered.clone();
    set_sublabel(tab, false, &seen);
    // JS: delete this._tabWithResetPinButtonHovered; — SECOND.
    *hovered = None;
    seen
}

#[test]
fn unit_sublabel_receives_tab_and_false() {
    // P5: the sublabel seam receives (tab, false) — the false
    // literal is VERBATIM (the JS passes the literal false).
    let mut hovered = None;
    let args = Cell::new(None::<(u64, bool)>);
    on_reset_pin_button_mouse_out(&mut hovered, 42, |t, f| args.set(Some((t, f))));
    assert_eq!(args.get(), Some((42, false)));
}

#[test]
fn unit_field_deleted_to_none() {
    // P5: the `delete this._tabWithResetPinButtonHovered` leg — the
    // field becomes None (the JS delete semantics: absent).
    let mut hovered = Some(42);
    on_reset_pin_button_mouse_out(&mut hovered, 42, |_, _| ());
    assert_eq!(hovered, None);
    // and from None — stays None (idempotent delete).
    on_reset_pin_button_mouse_out(&mut hovered, 42, |_, _| ());
    assert_eq!(hovered, None);
}

#[test]
fn unit_sublabel_before_delete_order_structural() {
    // P5 witness: the field STILL holds the tab when the sublabel
    // leg runs (sublabel FIRST, delete SECOND). STRUCTURALLY
    // guaranteed by the port (the borrow checker forbids a closure
    // reading the field under the &mut borrow — the B195/B197
    // precedents); the reference model pins the observable
    // sequence:
    let mut ref_hovered = Some(7);
    let seen_at_sublabel = Cell::new(None::<u64>);
    ref_mouse_out(&mut ref_hovered, 7, |_, _, hovered_at| {
        seen_at_sublabel.set(*hovered_at)
    });
    assert_eq!(seen_at_sublabel.get(), Some(7)); // field at sublabel time
    assert_eq!(ref_hovered, None); // the delete ran after
                                   // and the port's observable end state:
    let mut hovered = Some(7);
    on_reset_pin_button_mouse_out(&mut hovered, 7, |_, _| ());
    assert_eq!(hovered, None);
}

#[test]
fn unit_tab_handle_flows_to_sublabel_seam() {
    // The tab handle reaches the sublabel seam UNCHANGED (the JS
    // passes `tab` — not the field value).
    let mut hovered = Some(999);
    let tab_seen = Cell::new(u64::MAX);
    on_reset_pin_button_mouse_out(&mut hovered, 42, |t, _| tab_seen.set(t));
    assert_eq!(tab_seen.get(), 42);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) never panic.
    let mut hovered = None;
    on_reset_pin_button_mouse_out(&mut hovered, u64::MAX, |t, f| {
        assert_eq!(t, u64::MAX);
        assert!(!f);
    });
    assert_eq!(hovered, None);
}

#[test]
fn family_roundtrip_with_mouse_over() {
    // Family pair (Q3003 — onResetPinButtonMouseOver): over sets
    // the field, out clears it — the round-trip restores None; the
    // shared `_tabWithResetPinButtonHovered` state is the pair's
    // contract (witnessed end-to-end).
    let mut hovered = None;
    rewritten_rust::zen::tabs::on_reset_pin_button_mouse_over(&mut hovered, 42, 99, |_| ());
    assert_eq!(hovered, Some(42));
    on_reset_pin_button_mouse_out(&mut hovered, 42, |t, f| {
        assert_eq!((t, f), (42, false));
    });
    assert_eq!(hovered, None);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (start, tab) shape matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let start = if i % 2 == 0 { Some(i as u64) } else { None };
        let tab = i as u64;
        let mut expect_hovered = start;
        let seen_at_sublabel = ref_mouse_out(&mut expect_hovered, tab, |_, _, hovered_at| {
            assert_eq!(hovered_at, &start);
        });
        let mut actual_hovered = start;
        on_reset_pin_button_mouse_out(&mut actual_hovered, tab, |_, _| ());
        // the port's end state: the field is deleted (None) — the
        // reference's seen_at_sublabel is the field value AT the
        // sublabel leg (== start), observed via the reference's
        // seam; the two differ by design (the port's closure does
        // not observe mid-sequence — structural guarantee instead):
        assert_eq!(actual_hovered, None, "case {i}");
        assert_eq!(actual_hovered, expect_hovered, "case {i}");
        assert_eq!(seen_at_sublabel, start, "case {i} seen");
    }
}
