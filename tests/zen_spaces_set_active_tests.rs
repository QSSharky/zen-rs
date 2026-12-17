// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `set active(value)` —
// `src/zen/spaces/ZenSpace.mjs:340` (Q2532): the active-setter
// (truthy WRITE "active"/"true", falsy REMOVE, then the
// unconditional #updateOverflow chain). Pins from probe
// b128_probe.js P1/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs). FAMILY-PAIR import
// (QUESTIONS B128): the get/set pair shares the canonical name
// "active" — the getter import supplies the R4 segment.
use rewritten_rust::zen::spaces::{active, set_active};

#[test]
fn unit_truthy_writes_active_true() {
    // P1a: the truthy leg — VERBATIM "active" + the STRING "true".
    let mut written = String::new();
    set_active(
        true,
        |name, value| written = format!("{name}={value}"),
        |_| {},
        || {},
    );
    assert_eq!(written, "active=true");
}

#[test]
fn unit_falsy_removes_active() {
    // P1b: the falsy leg — the REMOVE with the VERBATIM name.
    let mut removed = String::new();
    let mut wrote = false;
    set_active(
        false,
        |_, _| wrote = true,
        |name| removed = name.to_string(),
        || {},
    );
    assert_eq!(removed, "active");
    assert!(!wrote);
}

#[test]
fn unit_update_overflow_unconditional() {
    // P1c: the #updateOverflow() call fires on BOTH legs.
    for value in [true, false] {
        let overflow_calls = std::cell::Cell::new(0_usize);
        let bump = || overflow_calls.set(overflow_calls.get() + 1);
        set_active(value, |_, _| {}, |_| {}, bump);
        assert_eq!(overflow_calls.get(), 1, "value={value}");
    }
}

#[test]
fn unit_order_attribute_then_overflow() {
    // P1d: the attribute effect FIRST, the overflow chain LAST.
    let order = std::cell::RefCell::new(Vec::new());
    set_active(
        true,
        |_, _| order.borrow_mut().push("attribute"),
        |_| {},
        || order.borrow_mut().push("overflow"),
    );
    assert_eq!(*order.borrow(), vec!["attribute", "overflow"]);
}

#[test]
fn unit_no_extra_effects() {
    // EXACTLY one attribute seam + one overflow seam per call.
    let counts = std::cell::Cell::new((0_usize, 0_usize));
    set_active(
        false,
        |_, _| {},
        |_| counts.set((counts.get().0 + 1, counts.get().1)),
        || counts.set((counts.get().0, counts.get().1 + 1)),
    );
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:341-347): the effect
    // chosen by the branch, then the unconditional overflow.
    let reference = |value: bool| -> Vec<String> {
        let mut rec = Vec::new();
        if value {
            rec.push("set:active=true".to_string());
        } else {
            rec.push("remove:active".to_string());
        }
        rec.push("overflow".to_string());
        rec
    };
    for value in [true, false] {
        let rec = std::cell::RefCell::new(Vec::new());
        set_active(
            value,
            |name, v| rec.borrow_mut().push(format!("set:{name}={v}")),
            |name| rec.borrow_mut().push(format!("remove:{name}")),
            || rec.borrow_mut().push("overflow".to_string()),
        );
        assert_eq!(*rec.borrow(), reference(value), "value={value}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical record per value.
    for i in 0..1000 {
        let value = i % 2 == 0;
        let rec = std::cell::RefCell::new(Vec::new());
        set_active(
            value,
            |name, v| rec.borrow_mut().push(format!("set:{name}={v}")),
            |name| rec.borrow_mut().push(format!("remove:{name}")),
            || rec.borrow_mut().push("overflow".to_string()),
        );
        assert_eq!(*rec.borrow(), reference_for(value), "i={i}");
    }
}

fn reference_for(value: bool) -> Vec<String> {
    let mut rec = Vec::new();
    if value {
        rec.push("set:active=true".to_string());
    } else {
        rec.push("remove:active".to_string());
    }
    rec.push("overflow".to_string());
    rec
}

#[test]
fn security_no_surface() {
    // The literals are FIXED in the port; the value is a bool —
    // no interpretation surface.
    let mut written = String::new();
    set_active(
        true,
        |name, v| written = format!("{name}={v}"),
        |_| {},
        || {},
    );
    assert_eq!(written, "active=true");
    assert!(!written.contains('<'));
    assert!(!written.contains(';'));
}

#[test]
fn family_link_q2531_q2535() {
    // P6a/P6b: the get/set pair — the getter (Q2531) and the
    // setter (Q2532) share the canonical name; BOTH literals
    // agree ("active"). The update_overflow seam IS the B124
    // Q2535 port (host chains).
    let mut seen = String::new();
    active(|name| {
        seen = name.to_string();
        true
    });
    assert_eq!(seen, "active");
    let mut written = String::new();
    set_active(
        true,
        |name, value| written = format!("{name}={value}"),
        |_| {},
        || {},
    );
    assert_eq!(written, "active=true");
}
