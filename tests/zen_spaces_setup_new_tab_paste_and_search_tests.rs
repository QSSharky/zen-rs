// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupNewTabPasteAndSearch()` —
// `src/zen/spaces/ZenSpace.mjs:626` (Q2555): the button-listener
// setup (mouseenter → watch, mouseleave → unwatch). Pins from
// probe b126_probe.js P1/P6/P7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{setup_new_tab_paste_and_search, PasteAndSearchListener};

#[test]
fn unit_button_resolved_first() {
    // P1a: the button resolves BEFORE any registration.
    let order = std::cell::RefCell::new(Vec::new());
    setup_new_tab_paste_and_search(
        || {
            order.borrow_mut().push("resolve");
            7
        },
        |_, _, _| order.borrow_mut().push("addListener"),
    );
    assert_eq!(order.borrow()[0], "resolve");
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn unit_enter_literal_verbatim() {
    // P1b: the "mouseenter" event-type literal — VERBATIM, first.
    let mut seen = String::new();
    setup_new_tab_paste_and_search(
        || 7,
        |_, ty, listener| {
            if listener == PasteAndSearchListener::EnterWatch {
                seen = ty.to_string();
            }
        },
    );
    assert_eq!(seen, "mouseenter");
}

#[test]
fn unit_leave_literal_verbatim() {
    // P1b: the "mouseleave" event-type literal — VERBATIM, second.
    let mut seen = String::new();
    setup_new_tab_paste_and_search(
        || 7,
        |_, ty, listener| {
            if listener == PasteAndSearchListener::LeaveUnwatch {
                seen = ty.to_string();
            }
        },
    );
    assert_eq!(seen, "mouseleave");
}

#[test]
fn unit_order_enter_then_leave() {
    // P1a/P1c: the registrations fire in the pinned order —
    // enter FIRST, leave second.
    let mut kinds = Vec::new();
    setup_new_tab_paste_and_search(|| 7, |_, _, listener| kinds.push(listener));
    assert_eq!(
        kinds,
        vec![
            PasteAndSearchListener::EnterWatch,
            PasteAndSearchListener::LeaveUnwatch
        ]
    );
}

#[test]
fn unit_button_handle_flows() {
    // The resolved button handle reaches the seam.
    let mut got = 0;
    setup_new_tab_paste_and_search(|| 42, |btn, _, _| got = btn);
    assert_eq!(got, 42);
}

#[test]
fn unit_exactly_two_registrations() {
    // EXACTLY two addEventListener calls (no extra registration).
    let calls = std::cell::Cell::new(0_usize);
    setup_new_tab_paste_and_search(|| 7, |_, _, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:627-633): the record
    // built as a fixed sequence.
    let reference = |button: u64| -> Vec<(u64, &'static str, &'static str)> {
        vec![
            (button, "mouseenter", "enter-watch"),
            (button, "mouseleave", "leave-unwatch"),
        ]
    };
    let got = std::cell::RefCell::new(Vec::new());
    setup_new_tab_paste_and_search(
        || 9,
        |btn, ty, listener| {
            got.borrow_mut().push((
                btn,
                ty.to_string(),
                if listener == PasteAndSearchListener::EnterWatch {
                    "enter-watch".to_string()
                } else {
                    "leave-unwatch".to_string()
                },
            ));
        },
    );
    let expected: Vec<(u64, String, String)> = reference(9)
        .into_iter()
        .map(|(b, a, c)| (b, a.to_string(), c.to_string()))
        .collect();
    assert_eq!(*got.borrow(), expected);
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical sequence each time.
    for i in 0..1000 {
        let button = i as u64;
        let mut got = Vec::new();
        setup_new_tab_paste_and_search(
            move || button,
            |btn, ty, _| got.push((btn, ty.to_string())),
        );
        assert_eq!(
            got,
            vec![
                (button, "mouseenter".to_string()),
                (button, "mouseleave".to_string())
            ],
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The event-type literals are FIXED in the port; the button
    // handle is inert data — no interpretation surface.
    let mut types = Vec::new();
    setup_new_tab_paste_and_search(|| u64::MAX, |_, ty, _| types.push(ty.to_string()));
    for ty in &types {
        assert!(!ty.contains('<'));
        assert!(!ty.contains(";"));
    }
    assert_eq!(
        types,
        vec!["mouseenter".to_string(), "mouseleave".to_string()]
    );
}

#[test]
fn family_link_q2558() {
    // P1c/P6a: the LeaveUnwatch identity is the Q2558 port
    // (unwatchNewTabPasteModifier); the EnterWatch identity is the
    // Q2556 row (:636 — deferred batch). The enum pins WHICH
    // lambda goes where; the host wires the effects.
    let mut identities = Vec::new();
    setup_new_tab_paste_and_search(|| 7, |_, _, listener| identities.push(listener));
    assert!(identities.contains(&PasteAndSearchListener::LeaveUnwatch));
    assert!(identities.contains(&PasteAndSearchListener::EnterWatch));
}
