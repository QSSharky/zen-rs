// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{
    data_without_cloning, set_data, SidebarDataTypeError, SidebarDataValue, ZenSidebarObject,
    ZenSidebarState,
};

/// Build a carrier over an injected slot value.
fn carrier(identity: u64) -> ZenSidebarObject {
    ZenSidebarObject::new(ZenSidebarState { identity })
}

/// Build a state over an identity tag.
fn state(identity: u64) -> ZenSidebarState {
    ZenSidebarState { identity }
}

/// Independent reference model: the guard + write as a pure function over a
/// `bool` pass-side flag and a `u64` value — distinct code path from the
/// unit's enum. Returns (slot after, whether the write happened).
fn reference_set(slot: u64, is_object: bool, value: u64) -> (u64, bool) {
    if is_object {
        (value, true)
    } else {
        (slot, false)
    }
}

/// The unit's result as a plain `bool` (Ok side) — no `unwrap` in tests.
fn outcome_is_ok(result: Result<(), SidebarDataTypeError>) -> bool {
    match result {
        Ok(()) => true,
        Err(_) => false,
    }
}

#[test]
fn unit_object_side_writes_the_slot() {
    // Observed contract (`ZenSessionManager.sys.mjs:76-81`): the guard
    // passes the object side, the `#sidebar` slot is assigned.
    let mut obj = carrier(7);
    let result = set_data(&mut obj, SidebarDataValue::Object(state(42)));
    assert!(outcome_is_ok(result));
    assert_eq!(data_without_cloning(&obj), state(42));
}

#[test]
fn edge_not_object_side_errors_and_leaves_the_slot_untouched() {
    // Guard order pin: the fail side throws before the assignment — the
    // observed message is the constant, and the slot keeps its prior value.
    let mut obj = carrier(7);
    let result = set_data(&mut obj, SidebarDataValue::NotObject);
    assert!(!outcome_is_ok(result));
    if let Err(error) = result {
        assert_eq!(error.message(), "Sidebar data must be an object");
    }
    assert_eq!(data_without_cloning(&obj), state(7));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over initial slots × input sides against the reference.
    for initial in [0u64, 7, u64::MAX] {
        for (is_object, value) in [(true, 42u64), (true, 0), (false, 0)] {
            let mut obj = carrier(initial);
            let input = if is_object {
                SidebarDataValue::Object(state(value))
            } else {
                SidebarDataValue::NotObject
            };
            let result = set_data(&mut obj, input);
            let (ref_slot, wrote) = reference_set(initial, is_object, value);
            assert_eq!(
                outcome_is_ok(result),
                wrote,
                "initial={initial} is_object={is_object}"
            );
            let got = data_without_cloning(&obj);
            assert_eq!(got.identity, ref_slot, "initial={initial}");
        }
    }
}

#[test]
fn write_overwrites_previous_slot_value() {
    // The setter assigns, never merges: a second write replaces the slot.
    let mut obj = carrier(1);
    let first = set_data(&mut obj, SidebarDataValue::Object(state(2)));
    assert!(outcome_is_ok(first));
    assert_eq!(data_without_cloning(&obj), state(2));
    let second = set_data(&mut obj, SidebarDataValue::Object(state(3)));
    assert!(outcome_is_ok(second));
    assert_eq!(data_without_cloning(&obj), state(3));
    // A fail side between writes leaves the last written value.
    let failed = set_data(&mut obj, SidebarDataValue::NotObject);
    assert!(!outcome_is_ok(failed));
    assert_eq!(data_without_cloning(&obj), state(3));
}

#[test]
fn purity_two_carriers_are_independent() {
    // No hidden state across carriers: the same input sequence over two
    // carriers yields identical final states.
    for _ in 0..3 {
        let mut first = carrier(0);
        let mut second = carrier(0);
        assert!(outcome_is_ok(set_data(
            &mut first,
            SidebarDataValue::Object(state(5))
        )));
        assert!(outcome_is_ok(set_data(
            &mut second,
            SidebarDataValue::Object(state(5))
        )));
        assert!(!outcome_is_ok(set_data(
            &mut first,
            SidebarDataValue::NotObject
        )));
        assert!(!outcome_is_ok(set_data(
            &mut second,
            SidebarDataValue::NotObject
        )));
        assert!(outcome_is_ok(set_data(
            &mut first,
            SidebarDataValue::Object(state(9))
        )));
        assert!(outcome_is_ok(set_data(
            &mut second,
            SidebarDataValue::Object(state(9))
        )));
        assert_eq!(data_without_cloning(&first), data_without_cloning(&second));
        assert_eq!(data_without_cloning(&first), state(9));
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the input domain is the `SidebarDataValue` enum
    // (`Object(u64`-tagged state`)` / `NotObject`); the fail side folds the
    // whole non-object domain (undefined, strings, numbers, booleans — the
    // original's `typeof` guard; `null` passes the guard but is folded at
    // the observed producer `:293` — recorded); inert strings are not
    // representable at the seam (pinned by the type). The observed message
    // is the strict constant. No DOM, no command execution, no panic — the
    // throw side is a `Result::Err`, the unit itself never panics.
    let mut obj = carrier(0);
    let payload = SidebarDataValue::NotObject;
    let result = set_data(&mut obj, payload);
    assert!(!outcome_is_ok(result));
    if let Err(error) = result {
        assert_eq!(error.message(), "Sidebar data must be an object");
    }
    let strict: SidebarDataValue = SidebarDataValue::Object(state(u64::MAX));
    let ok_result = set_data(&mut obj, strict);
    assert!(outcome_is_ok(ok_result));
    assert_eq!(data_without_cloning(&obj), state(u64::MAX));
}
