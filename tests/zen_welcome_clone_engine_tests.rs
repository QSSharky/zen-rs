// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B330 (2026-12-19): backs queue Q3168 _cloneEngine — original
// ZenWelcome.mjs:505. Ground truth: probe b330_probe.js 31/31 (cases
// C1-C8; Node host-language reimplementation, FIRST run green).
#![forbid(unsafe_code)]

use rewritten_rust::zen::welcome::{clone_engine, ClonedEngine, EngineFields};

fn full_fields() -> EngineFields {
    EngineFields {
        name: Some("Google".into()),
        alias: Some("g".into()),
        icon_uri: Some("uri://1".into()),
        hidden: Some(false),
    }
}

// C1: full engine — all four fields carried + the back-reference handle.
#[test]
fn clone_engine_full_fields() {
    let c = clone_engine(42, &full_fields());
    assert_eq!(c.name.as_deref(), Some("Google"));
    assert_eq!(c.alias.as_deref(), Some("g"));
    assert_eq!(c.icon_uri.as_deref(), Some("uri://1"));
    assert_eq!(c.hidden, Some(false)); // false copied WITHOUT coercion
    assert_eq!(c.original_engine, 42);
}

// C2: the clone carries EXACTLY the four inspected fields — the
// EngineFields struct IS the domain (extra source fields cannot ride;
// the JS loop copies only ["name","alias","_iconURI","hidden"]).
#[test]
fn clone_engine_domain_is_four_fields() {
    let c = clone_engine(1, &full_fields());
    // structural: ClonedEngine has exactly 5 fields (4 + back-ref) —
    // pinned by the type shape; behavioral: every field arrives.
    let expected = ClonedEngine {
        name: Some("Google".into()),
        alias: Some("g".into()),
        icon_uri: Some("uri://1".into()),
        hidden: Some(false),
        original_engine: 1,
    };
    assert_eq!(c, expected);
}

// C3: the _iconURI value rides VERBATIM (the Rust field drops the
// leading underscore per convention — the VALUE is untouched).
#[test]
fn clone_engine_icon_uri_verbatim_value() {
    let uri = "chrome://global/skin/icons/defaultFavicon.svg";
    let fields = EngineFields {
        icon_uri: Some(uri.into()),
        ..full_fields()
    };
    let c = clone_engine(7, &fields);
    assert_eq!(c.icon_uri.as_deref(), Some(uri));
}

// C4: hidden MISSING in the source → the key still EXISTS (None mirror
// of the JS undefined-value-with-key-present quirk, C4).
#[test]
fn clone_engine_missing_hidden_key_present() {
    let fields = EngineFields {
        hidden: None,
        ..full_fields()
    };
    let c = clone_engine(3, &fields);
    assert_eq!(c.hidden, None); // the field exists; the value is None
}

// C5: original_engine is the BACK-REFERENCE (identity of the input
// handle — :512, assigned AFTER the loop).
#[test]
fn clone_engine_original_engine_identity() {
    let handle = 99;
    let c = clone_engine(handle, &full_fields());
    assert_eq!(c.original_engine, handle);
    // the back-ref is the handle itself — two clones of the SAME handle
    // carry the SAME back-ref value (identity, not per-clone uniqueness).
    let c2 = clone_engine(handle, &full_fields());
    assert_eq!(c.original_engine, c2.original_engine);
}

// C6: the flat carrier cannot inherit — the JS prototype-chain read
// (aEngine[i] reads THROUGH the chain, C6) is a HOST-side resolution;
// the port copies the resolved values faithfully.
#[test]
fn clone_engine_flat_carrier_values_faithful() {
    // host resolved an inherited name → the carrier carries it.
    let fields = EngineFields {
        name: Some("fromProto".into()),
        ..full_fields()
    };
    let c = clone_engine(5, &fields);
    assert_eq!(c.name.as_deref(), Some("fromProto"));
}

// C7: alias MISSING → the key exists with None (the unconditional
// assignment quirk — C7).
#[test]
fn clone_engine_missing_alias_none() {
    let fields = EngineFields {
        alias: None,
        ..full_fields()
    };
    let c = clone_engine(11, &fields);
    assert_eq!(c.alias, None);
    // the other fields still arrive (the loop is per-key independent).
    assert_eq!(c.name.as_deref(), Some("Google"));
}

// C8 (Rust mirror): key ORDER is structural — the ClonedEngine
// declaration order (name, alias, icon_uri, hidden, originalEngine)
// is pinned by the type; the runtime value is the full-struct equality.
#[test]
fn clone_engine_declaration_order_pinned() {
    let c = clone_engine(
        13,
        &EngineFields {
            name: Some("n".into()),
            alias: Some("a".into()),
            icon_uri: Some("u".into()),
            hidden: Some(true),
        },
    );
    let expected = ClonedEngine {
        name: Some("n".into()),
        alias: Some("a".into()),
        icon_uri: Some("u".into()),
        hidden: Some(true),
        original_engine: 13,
    };
    assert_eq!(c, expected);
    assert_eq!(c.hidden, Some(true));
}

// C9: all fields missing → every field None + the back-ref intact.
#[test]
fn clone_engine_all_fields_missing() {
    let fields = EngineFields {
        name: None,
        alias: None,
        icon_uri: None,
        hidden: None,
    };
    let c = clone_engine(0, &fields);
    assert_eq!(c.name, None);
    assert_eq!(c.alias, None);
    assert_eq!(c.icon_uri, None);
    assert_eq!(c.hidden, None);
    assert_eq!(c.original_engine, 0); // handle 0 = falsy convention
}

// C10: purity — the same input yields the same clone (no hidden state);
// clones are independent values.
#[test]
fn clone_engine_pure_and_independent() {
    let fields = full_fields();
    let a = clone_engine(21, &fields);
    let b = clone_engine(21, &fields);
    assert_eq!(a, b);
    // independence: mutating one clone does not touch the other.
    let mut a_mut = a.clone();
    a_mut.name = Some("changed".into());
    assert_eq!(b.name.as_deref(), Some("Google"));
    // the source carrier is untouched by cloning.
    assert_eq!(fields.name.as_deref(), Some("Google"));
}
