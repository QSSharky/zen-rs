// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openActions(event)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:814`
// (Q1750 — size 5): `document.getElementById("zenWorkspaceMoreActions")
// .openPopup(event.currentTarget, "after_end", 0, 0, true, false,
// event);` — the TWO legs with SEVEN VERBATIM arguments. Citation:
// ZenLibrarySpacesSection.mjs:814 — the queue row Q1750 (own line,
// exact, no range). Pins from probe b212_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::open_actions;
use std::cell::RefCell;

/// The IN-TEST reference — an independent popup-args model.
fn ref_actions(seen: &mut Vec<String>) {
    // JS: getElementById("zenWorkspaceMoreActions").openPopup(...).
    seen.push("zenWorkspaceMoreActions".to_string());
    seen.push("after_end".to_string());
    seen.push("0".to_string());
    seen.push("0".to_string());
    seen.push("true".to_string());
    seen.push("false".to_string());
}

#[test]
fn unit_menu_id_verbatim() {
    // P4: the VERBATIM id «zenWorkspaceMoreActions» reaches the
    // getElementById seam (camelCase — DISTINCT from the zen-boost-*
    // and zen-library-* hyphenated families).
    let id = RefCell::new(String::new());
    open_actions(
        55,
        66,
        |name| {
            *id.borrow_mut() = name.to_string();
            9
        },
        |_, _, _, _, _, _, _, _| (),
    );
    assert_eq!(*id.borrow(), "zenWorkspaceMoreActions");
}

#[test]
fn unit_anchor_offsets_bools_verbatim() {
    // P4: the VERBATIM anchor «after_end», the offsets 0/0, the
    // booleans true/false reach the openPopup seam.
    let args = RefCell::new((String::new(), (0u64, 0u64), (false, false)));
    open_actions(
        55,
        66,
        |_| 9,
        |_, _, anchor, x, y, a, b, _| {
            *args.borrow_mut() = (anchor.to_string(), (x, y), (a, b));
        },
    );
    let (anchor, offsets, bools) = &*args.borrow();
    assert_eq!(anchor, "after_end");
    assert_eq!(*offsets, (0, 0));
    assert_eq!(*bools, (true, false));
}

#[test]
fn unit_menu_handle_flows() {
    // The resolved menu handle flows from the get seam to openPopup.
    let menu_seen = std::cell::Cell::new(0);
    open_actions(
        1,
        2,
        |_| 42,
        |menu, _, _, _, _, _, _, _| menu_seen.set(menu),
    );
    assert_eq!(menu_seen.get(), 42);
}

#[test]
fn unit_target_and_event_forward() {
    // event.currentTarget + event forward verbatim to openPopup.
    let pair = RefCell::new((0u64, 0u64));
    open_actions(
        55,
        66,
        |_| 9,
        |_, target, _, _, _, _, _, event| {
            *pair.borrow_mut() = (target, event);
        },
    );
    assert_eq!(*pair.borrow(), (55, 66));
}

#[test]
fn unit_order_get_then_open() {
    // The order witness: get FIRST, openPopup SECOND.
    let order = RefCell::new(Vec::new());
    open_actions(
        1,
        2,
        |_| {
            order.borrow_mut().push("get");
            9
        },
        |_, _, _, _, _, _, _, _| order.borrow_mut().push("open"),
    );
    assert_eq!(*order.borrow(), vec!["get", "open"]);
}

#[test]
fn unit_each_seam_once() {
    // One call in — one get + one openPopup (no duplication).
    let calls = std::cell::Cell::new(0);
    open_actions(
        1,
        2,
        |_| {
            calls.set(calls.get() + 1);
            9
        },
        |_, _, _, _, _, _, _, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handles (target + event) pass
    // through cleanly.
    let pair = RefCell::new((0u64, 0u64));
    open_actions(
        u64::MAX,
        u64::MAX,
        |_| u64::MAX,
        |_, t, _, _, _, _, _, e| {
            *pair.borrow_mut() = (t, e);
        },
    );
    assert_eq!(*pair.borrow(), (u64::MAX, u64::MAX));
}

#[test]
fn family_pair_popup_open_shape() {
    // Family pin: the popup-open shape — the B209
    // open_advanced_color_options port does get → openPopup with
    // FIVE arguments (anchor + 2 offsets); this port does the same
    // get → openPopup with SEVEN arguments (anchor + 2 offsets +
    // 2 bools — the richer popup signature; witness: both ports
    // share the get→open leg order, the arity differs).
    let advanced_anchor = RefCell::new(String::new());
    rewritten_rust::zen::boosts::open_advanced_color_options(
        1,
        |_| 9,
        |_, _, anchor, _, _| *advanced_anchor.borrow_mut() = anchor.to_string(),
    );
    let actions_anchor = RefCell::new(String::new());
    open_actions(
        1,
        2,
        |_| 9,
        |_, _, anchor, _, _, _, _, _| {
            *actions_anchor.borrow_mut() = anchor.to_string();
        },
    );
    assert_eq!(*advanced_anchor.borrow(), "bottomcenter topcenter");
    assert_eq!(*actions_anchor.borrow(), "after_end");
    assert_ne!(*advanced_anchor.borrow(), *actions_anchor.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_actions(&mut expect);
        let seen = RefCell::new(Vec::new());
        open_actions(
            i as u64,
            i as u64 + 5,
            |name| {
                seen.borrow_mut().push(name.to_string());
                9
            },
            |_, _, anchor, x, y, a, b, ev| {
                seen.borrow_mut().push(anchor.to_string());
                seen.borrow_mut().push(x.to_string());
                seen.borrow_mut().push(y.to_string());
                seen.borrow_mut()
                    .push(if a { "true" } else { "false" }.to_string());
                seen.borrow_mut()
                    .push(if b { "true" } else { "false" }.to_string());
                seen.borrow_mut().push(ev.to_string());
            },
        );
        // expect holds the 6 literal pins (menu id, anchor, 2
        // offsets, 2 bools); the port additionally forwards the
        // event handle (position 6).
        assert_eq!(&seen.borrow()[0..6], &expect[..], "case {i}");
        assert_eq!(seen.borrow()[6], format!("{}", i as u64 + 5), "case {i}");
    }
}
