// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
#![forbid(unsafe_code)]
use rewritten_rust::zen::library::moving_elements;

#[test]
fn pin_none_moving_tabs_default_leg() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:54 — item._dragData?.movingTabs ?? [item]:
    // нога None -> [item].
    let r = moving_elements("it", None, |_| false, |_| "grp".to_string());
    assert_eq!(r, vec!["it".to_string()]);
}

#[test]
fn pin_group_branch_maps_to_group() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:55-57 — isTabGroupLabel(element) ? element.group : element.
    let r = moving_elements(
        "it",
        Some(vec!["a".to_string(), "b".to_string()]),
        |e| e == "a",
        |e| format!("grp-{}", e),
    );
    assert_eq!(r, vec!["grp-a".to_string(), "b".to_string()]);
}

#[test]
fn pin_plain_passthrough() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:56 — не-групповые элементы проходят как есть.
    let r = moving_elements(
        "it",
        Some(vec!["x".to_string()]),
        |_| false,
        |_| "grp".to_string(),
    );
    assert_eq!(r, vec!["x".to_string()]);
}

#[test]
fn pin_empty_array_not_default_leg() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:54 — ?? только nullish: [] ИСТИННО (не nullish) ->
    // map по [] -> [] (широта falsy 0/""/false записана — SQ7 B263-класс).
    let r = moving_elements("it", Some(vec![]), |_| true, |_| "grp".to_string());
    assert!(r.is_empty());
}

#[test]
fn pin_order_preserved() {
    // Наблюдение: ZenLibraryDragAndDrop.mjs:55 — map сохраняет порядок следования.
    let r = moving_elements(
        "it",
        Some(vec!["m1".to_string(), "m2".to_string(), "m3".to_string()]),
        |e| e == "m2",
        |_| "G".to_string(),
    );
    assert_eq!(r, vec!["m1".to_string(), "G".to_string(), "m3".to_string()]);
}
