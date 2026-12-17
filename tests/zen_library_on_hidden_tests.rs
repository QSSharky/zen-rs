// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onHidden()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:220`
// (Q1721 — size 5): `window.clearTimeout(this.#sizingTimer);
// this.library?.removeAttribute("sizing"); this.library?.style
// .removeProperty("--zen-library-content-width");` — the
// unconditional clear + the optional-chain library legs. Citation:
// ZenLibrarySpacesSection.mjs:220 — the queue row Q1721 (own line,
// exact, no range). Pins from probe b211_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::on_hidden;
use std::cell::RefCell;

/// The IN-TEST reference — an independent optional-chain model.
fn ref_hidden(library: Option<u64>, order: &mut Vec<String>) {
    // JS: clear FIRST (unconditional), then the optional legs.
    order.push("clear".to_string());
    if let Some(handle) = library {
        order.push(format!("attr:{handle}:sizing"));
        order.push(format!("prop:{handle}:--zen-library-content-width"));
    }
}

#[test]
fn unit_order_clear_then_attr_then_prop() {
    // P1 order witness: clear FIRST, removeAttribute SECOND,
    // removeProperty THIRD (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    on_hidden(
        Some(7),
        || order.borrow_mut().push("clear".to_string()),
        |_, a| order.borrow_mut().push(format!("attr:{a}")),
        |_, p| order.borrow_mut().push(format!("prop:{p}")),
    );
    assert_eq!(
        *order.borrow(),
        vec!["clear", "attr:sizing", "prop:--zen-library-content-width"]
    );
}

#[test]
fn unit_null_library_only_clear() {
    // P1: the NULL library (optional chain) — ONLY the clear leg
    // runs (both library legs skipped).
    let order = RefCell::new(Vec::new());
    on_hidden(
        None,
        || order.borrow_mut().push("clear".to_string()),
        |_, _| order.borrow_mut().push("attr".to_string()),
        |_, _| order.borrow_mut().push("prop".to_string()),
    );
    assert_eq!(*order.borrow(), vec!["clear"]);
}

#[test]
fn unit_attr_name_verbatim() {
    // P1: the VERBATIM attribute name «sizing» reaches the
    // removeAttribute seam.
    let name = RefCell::new(String::new());
    on_hidden(
        Some(1),
        || (),
        |_, a| *name.borrow_mut() = a.to_string(),
        |_, _| (),
    );
    assert_eq!(*name.borrow(), "sizing");
}

#[test]
fn unit_prop_name_verbatim() {
    // P1: the VERBATIM CSS custom-property name
    // «--zen-library-content-width» reaches the removeProperty
    // seam (the --zen- prefix + the full name).
    let name = RefCell::new(String::new());
    on_hidden(
        Some(1),
        || (),
        |_, _| (),
        |_, p| *name.borrow_mut() = p.to_string(),
    );
    assert_eq!(*name.borrow(), "--zen-library-content-width");
}

#[test]
fn unit_handles_forward() {
    // The library handle flows from the input to BOTH legs.
    let pair = RefCell::new((0u64, 0u64));
    on_hidden(
        Some(42),
        || (),
        |h, _| pair.borrow_mut().0 = h,
        |h, _| pair.borrow_mut().1 = h,
    );
    assert_eq!(*pair.borrow(), (42, 42));
}

#[test]
fn unit_each_leg_once() {
    // One call in — one clear + one attr + one prop (no repeat).
    let calls = std::cell::Cell::new(0);
    on_hidden(
        Some(1),
        || calls.set(calls.get() + 1),
        |_, _| calls.set(calls.get() + 1),
        |_, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_extreme_handle_no_panic() {
    // Security pin: the extreme library handle flows through both
    // legs cleanly.
    let pair = RefCell::new((0u64, 0u64));
    on_hidden(
        Some(u64::MAX),
        || (),
        |h, _| pair.borrow_mut().0 = h,
        |h, _| pair.borrow_mut().1 = h,
    );
    assert_eq!(*pair.borrow(), (u64::MAX, u64::MAX));
}

#[test]
fn family_pair_literal_in_port_shape() {
    // Family pin: the literal-in-port family — the B210
    // fetch_font_list port carries the VERBATIM contract id
    // "@mozilla.org/gfx/fontenumerator;1"; this port carries the
    // VERBATIM attribute/property names «sizing» and
    // «--zen-library-content-width» (witness: both ports hand their
    // literals to the seams unchanged).
    let contract = RefCell::new(String::new());
    rewritten_rust::zen::boosts::fetch_font_list(
        |n| {
            *contract.borrow_mut() = n.to_string();
            1
        },
        |_| Vec::new(),
    );
    let attr = RefCell::new(String::new());
    on_hidden(
        Some(1),
        || (),
        |_, a| *attr.borrow_mut() = a.to_string(),
        |_, _| (),
    );
    assert_eq!(*contract.borrow(), "@mozilla.org/gfx/fontenumerator;1");
    assert_eq!(*attr.borrow(), "sizing");
    assert_ne!(*contract.borrow(), *attr.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%2 spread covers
    // the Some AND the None library branches).
    for i in 0..1000 {
        let library = if i % 2 == 0 { Some(i as u64) } else { None };
        let mut expect = Vec::new();
        ref_hidden(library, &mut expect);
        let order = RefCell::new(Vec::new());
        on_hidden(
            library,
            || order.borrow_mut().push("clear".to_string()),
            |h, a| order.borrow_mut().push(format!("attr:{h}:{a}")),
            |h, p| order.borrow_mut().push(format!("prop:{h}:{p}")),
        );
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}
