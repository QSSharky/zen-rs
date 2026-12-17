// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `fetchFontList()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:508` (Q0466 — size 7):
// `const enumerator = Cc["@mozilla.org/gfx/fontenumerator;1"]
// .createInstance(Ci.nsIFontEnumerator); return enumerator
// .EnumerateFonts(null, null);` — the VERBATIM contract id in the
// port; the nulls + the list shape host-side. Citation:
// ZenBoostsEditor.mjs:508 — the queue row Q0466 (own line, exact,
// no range). Pins from probe b210_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::fetch_font_list;
use std::cell::RefCell;

/// The IN-TEST reference — an independent literal model.
fn ref_font_list(seen: &mut Vec<String>) -> Vec<String> {
    // JS: Cc["@mozilla.org/gfx/fontenumerator;1"]
    seen.push("@mozilla.org/gfx/fontenumerator;1".to_string());
    // JS: enumerate + forward the list (host shape) — empty here.
    Vec::new()
}

#[test]
fn unit_contract_id_verbatim() {
    // P1: the VERBATIM contract id reaches the createInstance seam
    // (the semicolon + the trailing 1 are part of the literal).
    let id = RefCell::new(String::new());
    fetch_font_list(
        |name| {
            *id.borrow_mut() = name.to_string();
            5
        },
        |_| Vec::new(),
    );
    assert_eq!(*id.borrow(), "@mozilla.org/gfx/fontenumerator;1");
}

#[test]
fn unit_list_forwards() {
    // The EnumerateFonts result forwards unchanged.
    let fonts = vec!["font-a".to_string(), "font-b".to_string()];
    let expected = fonts.clone();
    let actual = fetch_font_list(|_| 5, |_| fonts);
    assert_eq!(actual, expected);
}

#[test]
fn unit_empty_list_forwards() {
    // An EMPTY font list is a legitimate result — it forwards as-is.
    let actual = fetch_font_list(|_| 5, |_| Vec::new());
    assert!(actual.is_empty());
}

#[test]
fn unit_order_create_then_enumerate() {
    // P1 order witness: createInstance FIRST, EnumerateFonts SECOND
    // — and the enumerate seam receives the CREATED handle.
    let order = RefCell::new(Vec::new());
    let handle_seen = std::cell::Cell::new(0);
    fetch_font_list(
        |_| {
            order.borrow_mut().push("create");
            42
        },
        |h| {
            order.borrow_mut().push("enumerate");
            handle_seen.set(h);
            Vec::new()
        },
    );
    assert_eq!(*order.borrow(), vec!["create", "enumerate"]);
    assert_eq!(handle_seen.get(), 42);
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one create + one enumerate (no caching).
    let calls = std::cell::Cell::new(0);
    fetch_font_list(
        |_| {
            calls.set(calls.get() + 1);
            1
        },
        |_| {
            calls.set(calls.get() + 1);
            Vec::new()
        },
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_security_extreme_handle_no_panic() {
    // Security pin: the extreme enumerator handle forwards cleanly.
    let actual = fetch_font_list(|_| u64::MAX, |_| vec!["x".to_string()]);
    assert_eq!(actual, vec!["x".to_string()]);
}

#[test]
fn family_pair_contract_forwarder_shape() {
    // Family pin: the literal-in-port forwarder family — the B209
    // zen_boosts_parent port carries the VERBATIM actor name
    // "ZenBoosts"; this port carries the VERBATIM contract id
    // "@mozilla.org/gfx/fontenumerator;1" (witness: both literals
    // reach their seams and DIFFER — actor name vs contract id).
    let actor = RefCell::new(String::new());
    rewritten_rust::zen::boosts::zen_boosts_parent(|n| {
        *actor.borrow_mut() = n.to_string();
        1
    });
    let contract = RefCell::new(String::new());
    fetch_font_list(
        |n| {
            *contract.borrow_mut() = n.to_string();
            2
        },
        |_| Vec::new(),
    );
    assert_eq!(*actor.borrow(), "ZenBoosts");
    assert_eq!(*contract.borrow(), "@mozilla.org/gfx/fontenumerator;1");
    assert_ne!(*actor.borrow(), *contract.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_font_list(&mut expect);
        let seen = RefCell::new(Vec::new());
        let actual = fetch_font_list(
            |name| {
                seen.borrow_mut().push(name.to_string());
                1
            },
            |_| Vec::new(),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
        assert_eq!(actual, Vec::<String>::new(), "case {i}");
    }
}
