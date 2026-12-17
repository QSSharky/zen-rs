// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `openAdvancedColorOptions(event)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:867` (Q0490 — size 6):
// `const panel = this.doc.getElementById("zen-boost-advanced-color-
// options-panel"); panel.openPopup(event.target, "bottomcenter
// topcenter", 0, 2);` — THREE VERBATIM literals. Citation:
// ZenBoostsEditor.mjs:867 — the queue row Q0490 (own line, exact,
// no range). Pins from probe b209_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::open_advanced_color_options;
use std::cell::RefCell;

/// The IN-TEST reference — an independent literal model.
fn ref_advanced(seen: &mut Vec<String>) {
    // JS: getElementById("zen-boost-advanced-color-options-panel");
    seen.push("zen-boost-advanced-color-options-panel".to_string());
    // JS: openPopup(target, "bottomcenter topcenter", 0, 2);
    seen.push("bottomcenter topcenter".to_string());
    seen.push("0".to_string());
    seen.push("2".to_string());
}

#[test]
fn unit_panel_id_verbatim() {
    // P3: the VERBATIM panel id "zen-boost-advanced-color-options-
    // panel" reaches the getElementById seam (hyphenated, five
    // segments).
    let id = RefCell::new(String::new());
    open_advanced_color_options(
        55,
        |name| {
            *id.borrow_mut() = name.to_string();
            9
        },
        |_, _, _, _, _| (),
    );
    assert_eq!(*id.borrow(), "zen-boost-advanced-color-options-panel");
}

#[test]
fn unit_anchor_string_verbatim() {
    // P3: the VERBATIM anchor string "bottomcenter topcenter"
    // reaches the openPopup seam (space-separated positions).
    let anchor = RefCell::new(String::new());
    open_advanced_color_options(
        55,
        |_| 9,
        |_, _, a, _, _| *anchor.borrow_mut() = a.to_string(),
    );
    assert_eq!(*anchor.borrow(), "bottomcenter topcenter");
}

#[test]
fn unit_numeric_offsets_verbatim() {
    // P3: the VERBATIM numeric offsets 0 (x) and 2 (y) reach the
    // openPopup seam.
    let offsets = RefCell::new((0u64, 0u64));
    open_advanced_color_options(
        55,
        |_| 9,
        |_, _, _, x, y| {
            *offsets.borrow_mut() = (x, y);
        },
    );
    assert_eq!(*offsets.borrow(), (0, 2));
}

#[test]
fn unit_target_passthrough() {
    // The event.target handle passes through to openPopup verbatim
    // (the host resolves the DOM event).
    let target_seen = std::cell::Cell::new(0);
    open_advanced_color_options(55, |_| 9, |_, t, _, _, _| target_seen.set(t));
    assert_eq!(target_seen.get(), 55);
}

#[test]
fn unit_panel_handle_forwards() {
    // The resolved panel handle flows from the get seam to the
    // openPopup seam.
    let panel_seen = std::cell::Cell::new(0);
    open_advanced_color_options(1, |_| 42, |p, _, _, _, _| panel_seen.set(p));
    assert_eq!(panel_seen.get(), 42);
}

#[test]
fn unit_order_get_then_open() {
    // The order witness: get FIRST, openPopup SECOND.
    let seen = RefCell::new(Vec::new());
    open_advanced_color_options(
        1,
        |_| {
            seen.borrow_mut().push("get");
            9
        },
        |_, _, _, _, _| seen.borrow_mut().push("open"),
    );
    assert_eq!(*seen.borrow(), vec!["get", "open"]);
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one get + one openPopup (no duplication).
    let calls = std::cell::Cell::new(0);
    open_advanced_color_options(
        1,
        |_| {
            calls.set(calls.get() + 1);
            9
        },
        |_, _, _, _, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_security_max_handles_no_panic() {
    // Security pin: the extreme handles (panel + target) pass
    // through cleanly.
    let pair = RefCell::new((0u64, 0u64));
    open_advanced_color_options(
        u64::MAX,
        |_| u64::MAX,
        |p, t, _, _, _| {
            *pair.borrow_mut() = (p, t);
        },
    );
    assert_eq!(*pair.borrow(), (u64::MAX, u64::MAX));
}

#[test]
fn family_pair_zen_boost_id_shape() {
    // Family pin: the "zen-boost-*" hyphenated id family — the B207
    // picker port carries "zen-boost-css-picker"; this port carries
    // "zen-boost-advanced-color-options-panel" (witness: the two id
    // literals coexist and differ — same prefix, different tails).
    let picker_id = RefCell::new(String::new());
    rewritten_rust::zen::boosts::on_update_picker_button_visual(
        |n| {
            *picker_id.borrow_mut() = n.to_string();
            1
        },
        |_| true,
        |_, _, _| (),
    );
    let panel_id = RefCell::new(String::new());
    open_advanced_color_options(
        1,
        |n| {
            *panel_id.borrow_mut() = n.to_string();
            9
        },
        |_, _, _, _, _| (),
    );
    assert_eq!(*picker_id.borrow(), "zen-boost-css-picker");
    assert_eq!(*panel_id.borrow(), "zen-boost-advanced-color-options-panel");
    assert_ne!(*picker_id.borrow(), *panel_id.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_advanced(&mut expect);
        let seen = RefCell::new(Vec::new());
        open_advanced_color_options(
            i as u64,
            |name| {
                seen.borrow_mut().push(name.to_string());
                9
            },
            |_, _, anchor, x, y| {
                seen.borrow_mut().push(anchor.to_string());
                seen.borrow_mut().push(x.to_string());
                seen.borrow_mut().push(y.to_string());
            },
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}
