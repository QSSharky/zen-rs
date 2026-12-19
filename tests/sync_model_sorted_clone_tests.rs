// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `sortedClone(value)` —
// `src/zen/sync/ZenSpacesSyncModel.sys.mjs:100` (Q2943 — size 13):
// the recursive deterministic clone (array order preserved, object
// keys lexicographic, leaf passthrough except undefined → null).
// Citation: ZenSpacesSyncModel.sys.mjs:100 — the queue row Q2943
// (own line, exact, no range). Pins from probe b333_probe.js C1-C14
// (Node host-language reimplementation; NOT original-code runs).
// The integer-key renormalization divergence (the JS engine outputs
// numeric-ascending integer keys; the Rust BTreeMap keeps byte
// order — the determinism holds on both sides) is documented at the
// port; the C9 test pins the RUST output.
use rewritten_rust::zen::sync::model::sorted_clone;
use serde_json::{json, Value};

fn s(value: Value) -> String {
    serde_json::to_string(&sorted_clone(&value)).expect("serialize")
}

// C1: a number — the leaf passthrough.
#[test]
fn clone_number_passthrough() {
    assert_eq!(sorted_clone(&json!(42)), json!(42));
}

// C2: a string — passthrough.
#[test]
fn clone_string_passthrough() {
    assert_eq!(sorted_clone(&json!("abc")), json!("abc"));
}

// C3: a boolean — passthrough.
#[test]
fn clone_boolean_passthrough() {
    assert_eq!(sorted_clone(&json!(true)), json!(true));
}

// C4: null — passthrough (the STRICT === undefined check; null is
// NOT converted — it lands on the leaf untransformed).
#[test]
fn clone_null_passthrough() {
    assert_eq!(sorted_clone(&Value::Null), Value::Null);
}

// C5: undefined is unrepresentable in serde_json — the host maps it
// to Null; the leaf result is identical (the probe C5 witnesses the
// JS undefined → null conversion).
#[test]
fn clone_undefined_domain_is_null() {
    // the host-resolved undefined → Null mirror:
    assert_eq!(sorted_clone(&Value::Null), Value::Null);
}

// C6: the array order is PRESERVED (arrays are NOT sorted — only
// object keys are).
#[test]
fn clone_array_order_preserved() {
    assert_eq!(s(json!([3, 1, 2])), "[3,1,2]");
}

// C7: the nested array + object recursion (the inner array keeps its
// order; the object keys sort).
#[test]
fn clone_nested_array_object() {
    assert_eq!(
        s(json!([[2, 1], { "b": 1, "a": 2 }])),
        "[[2,1],{\"a\":2,\"b\":1}]"
    );
}

// C8: the object keys sort lexicographic.
#[test]
fn clone_object_keys_sorted() {
    assert_eq!(s(json!({ "b": 1, "a": 2 })), "{\"a\":2,\"b\":1}");
}

// C9: integer-like keys — the RUST output is byte-lexicographic
// ({"10","2","9"}); the JS engine renormalizes them to numeric
// ascending (the probe C9) — the documented divergence (the
// determinism holds on both sides; the digest equality is internal).
#[test]
fn clone_integer_keys_byte_order() {
    assert_eq!(
        s(json!({ "10": 1, "9": 2, "2": 3 })),
        "{\"10\":1,\"2\":3,\"9\":2}"
    );
}

// C9b: the lexicographic sort is observable for string keys.
#[test]
fn clone_string_keys_lexicographic() {
    assert_eq!(
        s(json!({ "b": 1, "a": 2, "10x": 3 })),
        "{\"10x\":3,\"a\":2,\"b\":1}"
    );
}

// C10: the empty containers.
#[test]
fn clone_empty_containers() {
    assert_eq!(s(json!({})), "{}");
    assert_eq!(s(json!([])), "[]");
}

// C11: the deep nesting — the sort applies at EVERY level.
#[test]
fn clone_deep_nesting() {
    assert_eq!(
        s(json!({ "z": { "y": { "b": 1, "a": 2 } } })),
        "{\"z\":{\"y\":{\"a\":2,\"b\":1}}}"
    );
}

// C12: the object inside an array inside an object.
#[test]
fn clone_mixed_recursion() {
    assert_eq!(
        s(json!({ "o": [{ "b": 2, "a": 1 }] })),
        "{\"o\":[{\"a\":1,\"b\":2}]}"
    );
}

// C13: the function domain — unrepresentable in serde_json (the host
// maps it host-side); the JS leaf-passthrough identity (probe C13) is
// documented. The Rust mirror: a non-container value clones as-is —
// here pinned with the string twin.
#[test]
fn clone_non_container_leaf() {
    // the JS function identity has no serde_json twin; the leaf
    // passthrough shape is pinned with a nested non-container:
    assert_eq!(
        s(json!({ "f": "leaf", "a": 1 })),
        "{\"a\":1,\"f\":\"leaf\"}"
    );
}

// C14: the non-plain object domain (a Date) — unrepresentable in
// serde_json; the JS flat-{} result (the probe C14) is documented.
// The Rust mirror: an object with zero keys clones to an empty object.
#[test]
fn clone_zero_key_object_is_flat() {
    // the Date-domain mirror: an object whose own keys are empty
    assert_eq!(s(json!({})), "{}");
    // a null-nested value stays Null (the truthy-object guard
    // excludes null from the object branch — the probe C4 shape)
    assert_eq!(s(json!({ "d": null })), "{\"d\":null}");
}

// C15: the clone is deep — the input is UNTOUCHED (the & borrow
// mirror of the JS fresh-object construction).
#[test]
fn clone_input_untouched() {
    let input = json!({ "b": { "d": 1, "c": 2 } });
    let out = sorted_clone(&input);
    assert_eq!(input, json!({ "b": { "d": 1, "c": 2 } })); // unchanged
    assert_eq!(out, input); // structurally equal
    assert_eq!(
        s(json!({ "b": { "d": 1, "c": 2 } })),
        "{\"b\":{\"c\":2,\"d\":1}}"
    );
}
