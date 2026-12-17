// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `removeChangeListeners(func)` —
// `src/zen/spaces/ZenSpaceManager.mjs:1944` (Q2723 — size 8): the
// falsy-guard + filter body (the field starts UNDEFINED;
// `addChangeListeners` :1938-1940 lazily inits). Citation:
// ZenSpaceManager.mjs:1944 — the queue row Q2723 (own line,
// exact, no range). Pins from probe b194_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{remove_change_listeners, ChangeListener, ChangeListenerOptions};
use std::cell::Cell;

fn listener(func: &str, once: bool) -> ChangeListener<&str> {
    ChangeListener::new(func, ChangeListenerOptions { once })
}

/// The IN-TEST reference — an independent guard+filter model.
fn ref_remove<'a>(
    listeners: &mut Option<Vec<ChangeListener<&'a str>>>,
    func: &str,
) -> Option<Vec<ChangeListener<&'a str>>> {
    match listeners {
        None => None, // the falsy guard — early return
        Some(list) => Some(list.iter().filter(|l| l.func != func).cloned().collect()),
    }
}

#[test]
fn unit_undefined_field_early_return() {
    // P4: the undefined field → EARLY return — the field STAYS
    // undefined (no filter ran, no reassignment to a list).
    let mut listeners: Option<Vec<ChangeListener<&str>>> = None;
    remove_change_listeners(&mut listeners, "f");
    assert!(listeners.is_none());
}

#[test]
fn unit_matching_removed_order_kept() {
    // P4: the filter — matching entries removed, the rest KEEP
    // their order.
    let mut listeners = Some(vec![
        listener("f", true),
        listener("g", false),
        listener("h", true),
    ]);
    remove_change_listeners(&mut listeners, "f");
    assert_eq!(
        listeners.unwrap(),
        vec![listener("g", false), listener("h", true)]
    );
}

#[test]
fn unit_duplicates_all_removed() {
    // P4: EVERY matching entry is removed (duplicates — no dedup
    // semantics beyond the filter).
    let mut listeners = Some(vec![
        listener("f", false),
        listener("x", true),
        listener("f", true),
        listener("f", false),
    ]);
    remove_change_listeners(&mut listeners, "f");
    assert_eq!(listeners.unwrap(), vec![listener("x", true)]);
}

#[test]
fn unit_opts_preserved() {
    // P4: the kept entries carry their `opts` unchanged.
    let mut listeners = Some(vec![listener("f", true), listener("g", true)]);
    remove_change_listeners(&mut listeners, "f");
    let kept = listeners.unwrap();
    assert_eq!(kept.len(), 1);
    assert!(kept[0].opts.once);
}

#[test]
fn unit_empty_list_truthy_guard_passes() {
    // P4: an EMPTY array is TRUTHY — the guard passes (the field
    // stays Some with an empty list; no early-return artifact).
    let mut listeners: Option<Vec<ChangeListener<&str>>> = Some(vec![]);
    remove_change_listeners(&mut listeners, "f");
    assert_eq!(listeners, Some(vec![]));
}

#[test]
fn unit_reference_equivalence() {
    // The port's field state equals the IN-TEST reference's for
    // every shape.
    for shape in [
        None,
        Some(vec![]),
        Some(vec![listener("f", false)]),
        Some(vec![
            listener("a", false),
            listener("f", true),
            listener("a", true),
        ]),
    ] {
        let mut port = shape.clone();
        remove_change_listeners(&mut port, "a");
        let mut reference = shape;
        let expected = ref_remove(&mut reference, "a");
        // the reference returns the filtered list; the port keeps
        // it in place — compare the final field states:
        match expected {
            None => assert!(port.is_none()),
            Some(list) => assert_eq!(port, Some(list)),
        }
    }
}

#[test]
fn unit_family_q2722_add_roundtrip() {
    // Family pin: the Q2722 `add_change_listeners` lazy-init +
    // push shape — a remove after an add round-trips to the
    // pre-add state (the witness: add f, add g, remove f → [g]).
    let mut listeners: Option<Vec<ChangeListener<&str>>> = None;
    let list = listeners.get_or_insert_with(Vec::new); // the :1938-1940 lazy init
    rewritten_rust::zen::spaces::add_change_listeners(list, "f", None);
    rewritten_rust::zen::spaces::add_change_listeners(
        list,
        "g",
        Some(ChangeListenerOptions { once: true }),
    );
    remove_change_listeners(&mut listeners, "f");
    assert_eq!(listeners.unwrap(), vec![listener("g", true)]);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the filter result is exact every
    // round (the port holds no state).
    let count = Cell::new(0);
    for i in 0..1000 {
        let mut listeners = Some(vec![listener("f", false), listener("keep", true)]);
        remove_change_listeners(&mut listeners, "f");
        assert_eq!(listeners.as_ref().unwrap().len(), 1);
        assert_eq!(listeners.as_ref().unwrap()[0].func, "keep");
        count.set(count.get() + 1);
    }
    assert_eq!(count.get(), 1000);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the func identity is inert data — no JS callback
    // invocation, DOM event or FFI at this position; the payload
    // strings stay data.
    let mut listeners = Some(vec![listener("<script>alert(1)</script>", false)]);
    remove_change_listeners(&mut listeners, "rm -rf /");
    // no match — the entry survives untouched:
    assert_eq!(
        listeners.unwrap(),
        vec![listener("<script>alert(1)</script>", false)]
    );
}
