// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::make_composite_id;

#[test]
fn unit_joins_with_the_constant_colon() {
    // The unit: the template join `${folderId}:${itemId}` — the
    // constant ":" separator verbatim between the two arguments,
    // in the argument order folder-first, item-second.
    assert_eq!(make_composite_id("folder-1", "item-2"), "folder-1:item-2");
    assert_eq!(make_composite_id("a", "b"), "a:b");
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: manual push-chain concatenation — a
    // different construction path than the format! machinery —
    // agrees with the unit on every pair of the domain sample
    // (plain ids, hyphenated ids, empties, separator-bearing ids,
    // non-ASCII ids).
    let sample = [
        ("f1", "i1"),
        ("live", "tab-9"),
        ("", ""),
        ("x:y", "z"),
        ("\u{43A}\u{43B}\u{44E}\u{447}", "item"),
    ];
    for (folder_id, item_id) in sample {
        let mut expected = String::new();
        expected.push_str(folder_id);
        expected.push(':');
        expected.push_str(item_id);
        assert_eq!(make_composite_id(folder_id, item_id), expected);
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Repeated calls with the same inputs agree exactly — the join
    // reads no state and keeps none (no carrier, no cache); the
    // owned String is freshly allocated per call, like the JS
    // template literal allocates a new string per evaluation.
    for _ in 0..5 {
        assert_eq!(make_composite_id("folder", "item"), "folder:item");
    }
    assert_ne!(
        make_composite_id("folder", "item").as_ptr(),
        make_composite_id("folder", "item").as_ptr()
    );
}

#[test]
fn edge_empty_parts_and_the_non_injective_join() {
    // Edge: empty parts join to the bare separator or the
    // trailing/leading one; the non-injective quirk (recorded, not
    // fixed): ids containing ":" collide across positions —
    // ("a:b","c") and ("a","b:c") both yield "a:b:c" (the JS
    // template has the same property).
    assert_eq!(make_composite_id("", ""), ":");
    assert_eq!(make_composite_id("", "x"), ":x");
    assert_eq!(make_composite_id("x", ""), "x:");
    assert_eq!(make_composite_id("a:b", "c"), make_composite_id("a", "b:c"));
    assert_eq!(make_composite_id("a:b", "c"), "a:b:c");
}

#[test]
fn security_no_side_effects_and_no_panic_path() {
    // Security: the join allocates one String, cannot panic (no
    // indexing, no parsing, no arithmetic), and hostile-shaped
    // inputs (unicode, control characters, very long parts) pass
    // through verbatim between the constant separator.
    let long = "z".repeat(8192);
    let joined = make_composite_id(long.as_str(), "\u{1F600}\u{0000}");
    assert!(joined.starts_with(long.as_str()));
    assert!(joined.contains('\u{0000}'));
    assert!(joined.ends_with("\u{1F600}\u{0000}"));
}

#[test]
fn family_single_row_pin() {
    // Family pin (measured, not derived): the queue holds exactly
    // one row for makeCompositeId in both tables (Q1827, head rank
    // 3) — no sisters, no flip beyond this position; the port is
    // the crate's only make_composite_id.
    assert_eq!(make_composite_id("f", "i"), "f:i");
}

#[test]
fn consumer_shapes_the_call_sites_pass_string_ids() {
    // Consumer pin: all three call sites pass (liveFolder.id,
    // item.id) — String-typed ids (`:451` the item-id Set map,
    // `:502` the filter guard against existingItemIds/
    // dismissedItems, `:533` the tab attribute
    // zen-live-folder-item-id); the &str parameters accept the
    // String fields via deref coercion, and the result feeds the
    // Set-member shape as the owned String.
    let live_folder_id = String::from("live-1");
    let item_id = String::from("item-2");
    let composite = make_composite_id(&live_folder_id, &item_id);
    assert_eq!(composite, "live-1:item-2");
    let mut ids = std::collections::HashSet::new();
    ids.insert(composite.clone());
    assert!(ids.contains("live-1:item-2"));
    assert_eq!(ids.len(), 1);
}
