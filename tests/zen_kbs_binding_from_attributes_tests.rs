// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::kbs::{binding_from_attributes, CustomKeysBinding};

/// Sentinel the `bindingFrom` target (host side) is modeled to return; the
/// unit must pass it through unchanged.
fn sentinel() -> CustomKeysBinding {
    CustomKeysBinding {
        modifiers: Some("SENTINEL".to_string()),
        key: None,
        keycode: None,
    }
}

/// Run the unit; records what the `bindingFrom` target saw: the received
/// modifier-name list, the received `key`/`keycode` options, and the call
/// count. The outer `Option` distinguishes "seam saw `None`" from "seam
/// never fired".
fn run(
    modifiers: Option<&str>,
    key: Option<&str>,
    keycode: Option<&str>,
) -> (
    Vec<String>,
    Option<Option<String>>,
    Option<Option<String>>,
    u64,
) {
    let mut seen_names: Option<Vec<String>> = None;
    let mut seen_key: Option<Option<String>> = None;
    let mut seen_keycode: Option<Option<String>> = None;
    let mut fired: u64 = 0;
    let result = binding_from_attributes(modifiers, key, keycode, |names, k, kc| {
        seen_names = Some(names);
        seen_key = Some(k.map(str::to_string));
        seen_keycode = Some(kc.map(str::to_string));
        fired += 1;
        sentinel()
    });
    let _ = result;
    (
        seen_names.unwrap_or_default(),
        seen_key,
        seen_keycode,
        fired,
    )
}

#[test]
fn unit_splits_and_forwards_all_three() {
    // Observed contract (`ZenKeyboardShortcuts.sys.mjs:220-222`): a
    // truthy `modifiers` string splits on commas into the name list; all
    // three arguments reach the `bindingFrom` target exactly once, and
    // its result comes back unchanged.
    let (names, seen_key, seen_keycode, fired) = run(Some("ctrl,alt,shift"), Some("K"), Some("C"));
    assert_eq!(names, vec!["ctrl", "alt", "shift"]);
    assert_eq!(seen_key, Some(Some("K".to_string())));
    assert_eq!(seen_keycode, Some(Some("C".to_string())));
    assert_eq!(fired, 1);
    let result = binding_from_attributes(Some("ctrl"), None, None, |_, _, _| sentinel());
    assert_eq!(result, sentinel());
}

#[test]
fn falsy_modifiers_fold_to_empty_list() {
    // JS truthiness fold: `null` (absent attribute, consumer `:260`
    // `getAttribute`) and `""` both take the `[]` side — the empty-list
    // branch, distinct from `Some("")`-split (which would give `[""]`).
    let (none_names, _, _, none_fired) = run(None, None, None);
    assert_eq!(none_names, Vec::<String>::new());
    assert_eq!(none_fired, 1);
    let (empty_names, _, _, empty_fired) = run(Some(""), None, None);
    assert_eq!(empty_names, Vec::<String>::new());
    assert_eq!(empty_fired, 1);
}

#[test]
fn edge_comma_positions_match_js_split() {
    // `String.prototype.split(",")` keeps empty fields at the edges and
    // between consecutive commas; Rust `split(',')` matches exactly.
    let (trailing, _, _, _) = run(Some("a,"), None, None);
    assert_eq!(trailing, vec!["a", ""]);
    let (leading, _, _, _) = run(Some(",a"), None, None);
    assert_eq!(leading, vec!["", "a"]);
    let (double, _, _, _) = run(Some("a,,b"), None, None);
    assert_eq!(double, vec!["a", "", "b"]);
    let (single, _, _, _) = run(Some("a"), None, None);
    assert_eq!(single, vec!["a"]);
}

#[test]
fn key_and_keycode_pass_through_untouched() {
    // The unit folds nothing into `key`/`keycode` — `Some` stays `Some`
    // (even `Some("")`), `None` stays `None`; the falsy folding is the
    // `bindingFrom` target's (host side, `:205-209`).
    let (_, seen_key, seen_keycode, _) = run(Some("ctrl"), Some(""), Some(""));
    assert_eq!(seen_key, Some(Some("".to_string())));
    assert_eq!(seen_keycode, Some(Some("".to_string())));
    let (names, none_key, none_keycode, _) = run(None, None, None);
    assert_eq!(names, Vec::<String>::new());
    assert_eq!(none_key, Some(None));
    assert_eq!(none_keycode, Some(None));
}

#[test]
fn behavioral_split_join_roundtrip() {
    // Independent witness (distinct from the unit's `collect`): for every
    // truthy input, `split(",")` followed by `join(",")` is the identity,
    // and the field count is the comma count plus one.
    for input in [
        "ctrl",
        "ctrl,alt",
        "a,",
        ",a",
        "a,,b",
        ",,",
        "shift+ctrl,meta,alt",
    ] {
        let (names, _, _, fired) = run(Some(input), None, None);
        assert_eq!(
            names.len(),
            input.chars().filter(|&c| c == ',').count() + 1,
            "input={input:?}"
        );
        assert_eq!(names.join(","), input, "input={input:?}");
        assert_eq!(fired, 1);
    }
}

#[test]
fn security_inert_payloads_pass_through_literally() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — they arrive as plain attribute text; the unit splits
    // and forwards literally (no interpretation, no DOM, no command
    // execution, no panic).
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let (names, seen_key, seen_keycode, fired) =
            run(Some(payload), Some(payload), Some(payload));
        assert_eq!(names, vec![payload], "payload={payload:?}");
        assert_eq!(seen_key, Some(Some(payload.to_string())));
        assert_eq!(seen_keycode, Some(Some(payload.to_string())));
        assert_eq!(fired, 1, "payload={payload:?}");
    }
    let (mixed, _, _, _) = run(Some("ctrl,<script>; rm -rf /"), None, None);
    assert_eq!(mixed, vec!["ctrl", "<script>; rm -rf /"]);
}
