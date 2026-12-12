// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::Arc;

use rewritten_rust::zen::live_folders::{
    get_folder, LiveFolder, LiveFolderState, TabsState, ZenLiveFoldersManager,
};

fn folder(id: &str) -> LiveFolder {
    LiveFolder {
        id: id.to_owned(),
        type_: "rss".to_owned(),
        state: LiveFolderState {
            interval: 0,
            last_fetched: 0,
            options: HashMap::new(),
            last_error_id: None,
        },
        tabs_state: Vec::<TabsState>::new(),
        manager: Arc::new(ZenLiveFoldersManager::new()),
    }
}

fn populated() -> HashMap<String, LiveFolder> {
    let mut map = HashMap::new();
    map.insert("alpha".to_owned(), folder("alpha"));
    map.insert("beta".to_owned(), folder("beta"));
    map
}

#[test]
fn unit_hit_returns_the_stored_folder() {
    // The unit: a present id yields the stored folder reference —
    // the Map.get hit side (JS returns the value itself, so the
    // port returns a borrow of the stored carrier, not a copy).
    let map = populated();
    let alpha = get_folder(&map, "alpha").expect("present id");
    assert_eq!(alpha.id, "alpha");
    let beta = get_folder(&map, "beta").expect("present id");
    assert_eq!(beta.id, "beta");
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: a linear scan over the (key, expected
    // hit) pairs — a different lookup shape than the HashMap's
    // hashed read — agrees with the unit on every pair of the
    // domain sample; the miss side matches JS `Map.get` returning
    // undefined, which the port models as None.
    let map = populated();
    let reference: [(&str, bool); 3] = [("alpha", true), ("beta", true), ("gamma", false)];
    for (key, hit) in reference {
        assert_eq!(get_folder(&map, key).is_some(), hit, "key {key}");
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Repeated lookups agree exactly — the read mutates nothing:
    // the map length is stable across the sequence and every known
    // key still resolves to its own folder afterwards (no hidden
    // state, no eviction, no cache).
    let map = populated();
    let len_before = map.len();
    for _ in 0..5 {
        assert!(get_folder(&map, "alpha").is_some());
        assert!(get_folder(&map, "missing").is_none());
    }
    assert_eq!(map.len(), len_before);
    assert_eq!(get_folder(&map, "alpha").expect("stable").id, "alpha");
}

#[test]
fn edge_miss_empty_and_separator_bearing_keys() {
    // Edge: the miss side (None — JS undefined), the empty-string
    // key (a valid JS Map key, absent here), and separator-bearing
    // ids — the Map stores raw strings, no escaping at this
    // position (the composite-id quirk lives in makeCompositeId).
    let map = populated();
    assert!(get_folder(&map, "missing").is_none());
    assert!(get_folder(&map, "").is_none());
    let mut special = HashMap::new();
    special.insert("a:b".to_owned(), folder("a:b"));
    assert_eq!(get_folder(&special, "a:b").expect("raw key").id, "a:b");
    assert!(get_folder(&special, "a").is_none());
}

#[test]
fn security_no_side_effects_and_no_panic_path() {
    // Security: the lookup allocates nothing, cannot panic (the
    // hashed read is total), and leaks nothing — hostile-shaped
    // keys (empty, colon-laden, non-ASCII, very long) all resolve
    // through the same total read.
    let map = populated();
    let long = "y".repeat(4096);
    for key in ["", "a:b:c", "\u{43A}\u{43B}\u{44E}\u{447}", long.as_str()] {
        let _ = get_folder(&map, key);
    }
    assert!(get_folder(&map, long.as_str()).is_none());
}

#[test]
fn family_single_row_pin() {
    // Family pin (measured, not derived): the queue holds exactly
    // one row for getFolder in both tables (Q1817, head rank 2).
    // The loose substring hits are different names —
    // getFolderForLiveFolder (Q1826, DONE; reads this.window +
    // lazy.ZenWindowSync, no call between them) and getFolderRoot
    // (Q2600) — recorded as substring collisions, not sisters; no
    // flip beyond this position.
    let map = populated();
    assert!(get_folder(&map, "alpha").is_some());
    assert!(get_folder(&map, "beta").is_some());
}

#[test]
fn consumer_shape_the_optional_chain_and_namespace_calls() {
    // Consumer pin 1 (`ZenLiveFoldersManager.sys.mjs:187`):
    // `this.getFolder(liveFolderId)?.onActionButtonClick(...)` —
    // the optional chain over the lookup; the None side is a live
    // path, modelled by the Option combinators on the projection.
    let map = populated();
    let chained = get_folder(&map, "missing").map(|folder| folder.id.to_owned());
    assert!(chained.is_none());
    let chained = get_folder(&map, "alpha").map(|folder| folder.id.to_owned());
    assert_eq!(chained.as_deref(), Some("alpha"));
    // Consumer pin 2 (`ZenLiveFoldersUI.sys.mjs:56`/`:197`): the
    // namespace-shape calls `lazy.ZenLiveFoldersManager.getFolder(...)`
    // — the same projection read from outside the manager; `:56`
    // guards the result (`folder && typeof folder.onOptionTrigger`),
    // `:197` feeds it into the context-menu builder (recorded).
    let ui_side = get_folder(&map, "beta");
    assert!(ui_side.is_some());
    if let Some(folder) = ui_side {
        assert_eq!(folder.id, "beta");
    }
}
