// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetContainerStyle(container,
// removeDeckSelected = false)` — `src/zen/split-view/
// ZenViewSplitter.mjs:2026` (Q2872 — size 6):
// `container.removeAttribute("zen-split"); if (removeDeckSelected)
// { container.classList.remove("deck-selected"); }` — the attribute
// leg UNCONDITIONAL, the class leg GUARDED. Citation:
// ZenViewSplitter.mjs:2026 — the queue row Q2872 (own line, exact,
// no range). Pins from probe b203_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::split_view::reset_container_style;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guarded-literal model.
fn ref_reset(remove_deck_selected: bool, seen: &mut Vec<String>) {
    // JS: container.removeAttribute("zen-split"); — UNCONDITIONAL.
    seen.push("zen-split".to_string());
    // JS: if (removeDeckSelected) { ... "deck-selected" ... }
    if remove_deck_selected {
        seen.push("deck-selected".to_string());
    }
}

#[test]
fn unit_attribute_unconditional() {
    // P4: the "zen-split" attribute leg runs EVEN with the flag off
    // (the default-off case still removes the attribute).
    let seen = RefCell::new(Vec::new());
    reset_container_style(
        1,
        false,
        |_, name| seen.borrow_mut().push(name.to_string()),
        |_, _| (),
    );
    assert_eq!(*seen.borrow(), vec!["zen-split".to_string()]);
}

#[test]
fn unit_guard_off_class_silent() {
    // P4: flag false — the classList seam NEVER runs (the guard
    // short-circuits).
    let calls = std::cell::Cell::new(0);
    reset_container_style(1, false, |_, _| (), |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_guard_on_both_literals() {
    // P4: flag true — BOTH VERBATIM literals reach their seams in
    // order: "zen-split" (attribute) THEN "deck-selected" (class).
    let seen = RefCell::new(Vec::new());
    reset_container_style(
        1,
        true,
        |_, name| seen.borrow_mut().push(format!("attr:{name}")),
        |_, name| seen.borrow_mut().push(format!("class:{name}")),
    );
    assert_eq!(
        *seen.borrow(),
        vec![
            "attr:zen-split".to_string(),
            "class:deck-selected".to_string()
        ]
    );
}

#[test]
fn unit_literals_verbatim_distinct() {
    // The two literals are VERBATIM and DISTINCT (attribute name
    // vs class name — different seams, different spellings).
    let attr = RefCell::new(String::new());
    let class = RefCell::new(String::new());
    reset_container_style(
        1,
        true,
        |_, name| *attr.borrow_mut() = name.to_string(),
        |_, name| *class.borrow_mut() = name.to_string(),
    );
    assert_eq!(*attr.borrow(), "zen-split");
    assert_eq!(*class.borrow(), "deck-selected");
    assert_ne!(*attr.borrow(), *class.borrow());
}

#[test]
fn unit_handles_flow_unchanged() {
    // Both seams receive the container handle verbatim.
    let handles = RefCell::new(Vec::new());
    reset_container_style(
        42,
        true,
        |c, _| handles.borrow_mut().push(("attr", c)),
        |c, _| handles.borrow_mut().push(("class", c)),
    );
    assert_eq!(*handles.borrow(), vec![("attr", 42u64), ("class", 42u64)]);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: extreme handles never panic (the port is pure
    // seam orchestration + guard).
    let seen = RefCell::new(Vec::new());
    reset_container_style(
        u64::MAX,
        true,
        |c, name| seen.borrow_mut().push((c, name.to_string())),
        |_, _| (),
    );
    assert_eq!(seen.borrow()[0], (u64::MAX, "zen-split".to_string()));
}

#[test]
fn family_pair_unconditional_first_leg() {
    // Family pin: the guard-then-write family — the B201
    // remove_parent_background gates the ONLY literal behind the
    // guard; this port runs the FIRST leg unconditionally and gates
    // only the SECOND (witness: flag-off still produces one seam
    // call — the attribute leg).
    let calls = std::cell::Cell::new(0);
    reset_container_style(
        1,
        false,
        |_, _| calls.set(calls.get() + 1),
        |_, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 1); // the attribute leg only
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every flag value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let flag = i % 2 == 0;
        let mut expect = Vec::new();
        ref_reset(flag, &mut expect);
        let actual = RefCell::new(Vec::new());
        reset_container_style(
            1,
            flag,
            |_, name| actual.borrow_mut().push(name.to_string()),
            |_, name| actual.borrow_mut().push(name.to_string()),
        );
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
