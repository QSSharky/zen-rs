// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use rewritten_rust::zen::kbs::{get_default_conflict, CONFLICT_ASK};

/// Observed subset of the `CONFLICT_DEFAULT_BY_ID` map
/// (`ZenKeyboardShortcuts.sys.mjs:48-101`): `key_find` is a website
/// default, `zen-copy-url` a zen default; ids absent from the map miss.
fn observed_map() -> BTreeMap<&'static str, &'static str> {
    BTreeMap::from([
        ("zen-copy-url", "zen"),
        ("key_newNavigator", "zen"),
        ("key_find", "website"),
        ("zen-library-toggle", "website"),
    ])
}

#[test]
fn unit_present_entry_returns_value_unchanged() {
    // Observed contract (`ZenKeyboardShortcuts.sys.mjs:361-363`): a map
    // hit returns the stored conflict value as-is — no `CONFLICT_VALUES`
    // filtering inside this unit.
    let map = observed_map();
    let result = get_default_conflict("key_find", |id| map.get(id).map(|v| v.to_string()));
    assert_eq!(result, "website");
    let result = get_default_conflict("zen-copy-url", |id| map.get(id).map(|v| v.to_string()));
    assert_eq!(result, "zen");
}

#[test]
fn unit_missing_entry_folds_to_ask() {
    // `Map.get` miss (`undefined`) folds through `??` to the pinned
    // `CONFLICT_ASK`.
    let map = observed_map();
    let result = get_default_conflict("key_unknown", |id| map.get(id).map(|v| v.to_string()));
    assert_eq!(result, "ask");
    assert_eq!(CONFLICT_ASK, "ask");
    let empty = get_default_conflict("", |id| map.get(id).map(|v| v.to_string()));
    assert_eq!(empty, "ask");
}

#[test]
fn edge_present_empty_string_wins_over_default() {
    // A present entry whose value is `""` still returns `""` — the `??`
    // folds only `null`/`undefined` (the seam's `None`), not emptiness.
    let map = BTreeMap::from([("empty-val", "")]);
    let result = get_default_conflict("empty-val", |id| map.get(id).map(|v| v.to_string()));
    assert_eq!(result, "");
    let missing = get_default_conflict("nope", |id| map.get(id).map(|v| v.to_string()));
    assert_eq!(missing, "ask");
}

#[test]
fn behavioral_default_only_on_none() {
    // Independent reference model (distinct code path: linear search over
    // pairs instead of the unit's injected seam): the unit must agree on
    // present, absent, and empty-id inputs.
    let pairs: [(&str, &str); 4] = [
        ("zen-copy-url", "zen"),
        ("key_find", "website"),
        ("key_stop", "website"),
        ("key_quitApplication", "zen"),
    ];
    let reference = |id: &str| -> String {
        for (key, value) in pairs {
            if key == id {
                return value.to_string();
            }
        }
        "ask".to_string()
    };
    for id in [
        "zen-copy-url",
        "key_find",
        "key_stop",
        "key_quitApplication",
        "nope",
        "",
    ] {
        let unit = get_default_conflict(id, |received| {
            for (key, value) in pairs {
                if key == received {
                    return Some(value.to_string());
                }
            }
            None
        });
        assert_eq!(unit, reference(id), "id={id:?}");
    }
}

#[test]
fn receiver_id_reaches_the_seam_verbatim() {
    // The seam receives the caller's id byte-for-byte (the map lookup is
    // keyed by it); empty, short, observed, and payload ids all pass.
    let map = observed_map();
    let mut seen: Option<String> = None;
    let result = get_default_conflict("key_find", |id| {
        seen = Some(id.to_string());
        map.get(id).map(|v| v.to_string())
    });
    assert_eq!(seen.as_deref(), Some("key_find"));
    assert_eq!(result, "website");
    let mut empty_seen: Option<String> = None;
    let _ = get_default_conflict("", |id| {
        empty_seen = Some(id.to_string());
        None
    });
    assert_eq!(empty_seen.as_deref(), Some(""));
}

#[test]
fn security_inert_payload_ids_untouched() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — they travel as map keys into the seam; a miss folds
    // to `"ask"` and the payload never leaks into the result (no
    // interpolation, no DOM, no command execution, no panic).
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let mut seen: Option<String> = None;
        let result = get_default_conflict(payload, |id| {
            seen = Some(id.to_string());
            None
        });
        assert_eq!(seen.as_deref(), Some(payload), "payload={payload:?}");
        assert_eq!(result, "ask", "payload={payload:?}");
    }
}
