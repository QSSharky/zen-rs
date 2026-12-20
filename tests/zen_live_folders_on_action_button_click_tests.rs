// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use rewritten_rust::zen::live_folders::{
    on_action_button_click, LiveFolder, LiveFolderState, TabsState, ZenLiveFoldersManager,
};

// Pins from probe b410_probe.js A1–A6 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFoldersManager.sys.mjs:185 — the queue row Q1846 (exact
// line, no ranges). The leading-`#` private convention DROPPED
// (B171).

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

fn map_with(ids: &[&str]) -> HashMap<String, LiveFolder> {
    ids.iter()
        .map(|id| ((*id).to_string(), folder(id)))
        .collect()
}

fn run(
    action: Option<&str>,
    l10n: Option<&str>,
    map: &HashMap<String, LiveFolder>,
    log: &Rc<RefCell<Vec<String>>>,
) {
    let log_dispatch = Rc::clone(log);
    on_action_button_click(
        action,
        l10n,
        map,
        &|f: &LiveFolder, l: Option<&str>| {
            log_dispatch
                .borrow_mut()
                .push(format!("abc:{}:{}", f.id, l.unwrap_or("<null>")));
        },
    );
}

#[test]
fn unit_folder_found_dispatches_with_l10n() {
    // JS :186-189 — the action attribute resolves a folder → the
    // dispatch fires with the l10n attribute (A1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1"]);
    run(Some("f1"), Some("zen-copy"), &map, &log);
    assert_eq!(*log.borrow(), vec!["abc:f1:zen-copy".to_string()]);
}

#[test]
fn unit_l10n_null_forwards_none() {
    // getAttribute("data-l10n-id") absent → null → the seam
    // receives None (A2 — the null domain rides host-side).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1"]);
    run(Some("f1"), None, &map, &log);
    assert_eq!(*log.borrow(), vec!["abc:f1:<null>".to_string()]);
}

#[test]
fn edge_action_attr_null_short_circuits() {
    // JS :187 — getFolder(null) → Map.get(null) → undefined → the
    // `?.` skips the dispatch entirely (A3 — 0 calls).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1"]);
    run(None, Some("zen-copy"), &map, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn edge_id_absent_from_map_no_dispatch() {
    // The attribute resolves an id NOT in the map → get_folder
    // None → `?.` short-circuit (A4).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1"]);
    run(Some("ghost"), Some("zen-copy"), &map, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_id_verbatim_key() {
    // The map key match is EXACT (Map.get semantics — A5): a
    // spaced id key hits verbatim.
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[" spaced id "]);
    run(Some(" spaced id "), Some("x"), &map, &log);
    assert_eq!(log.borrow().len(), 1);
    // A near-miss (trimmed) does NOT hit:
    run(Some("spaced id"), Some("x"), &map, &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_empty_string_id() {
    // "" is a VALID string key (unlike null): a map holding the
    // "" key dispatches; without it, no dispatch.
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut map = HashMap::new();
    map.insert(String::new(), folder(""));
    run(Some(""), Some("x"), &map, &log);
    assert_eq!(*log.borrow(), vec!["abc::x".to_string()]);
    let empty_map: HashMap<String, LiveFolder> = HashMap::new();
    run(Some(""), Some("x"), &empty_map, &log);
    assert_eq!(log.borrow().len(), 1); // still 1 — no second dispatch
}

#[test]
fn behavioral_l10n_value_verbatim() {
    // The l10n attribute string rides VERBATIM to the seam (A1 —
    // the real-world value shape).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1"]);
    let l10n = "zen-live-folder-action-button-copy";
    run(Some("f1"), Some(l10n), &map, &log);
    assert_eq!(*log.borrow(), vec![format!("abc:f1:{l10n}")]);
}

#[test]
fn purity_repeated_calls_identical() {
    // Two identical runs → two identical dispatch entries (no
    // carried state).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1"]);
    run(Some("f1"), Some("x"), &map, &log);
    run(Some("f1"), Some("x"), &map, &log);
    assert_eq!(*log.borrow(), vec!["abc:f1:x".to_string(), "abc:f1:x".to_string()]);
}

#[test]
fn security_dispatch_count_exactly_one() {
    // One port call → at most ONE dispatch (the `?.` gate fires
    // once — A6 count leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["f1", "f2"]);
    run(Some("f1"), Some("x"), &map, &log);
    assert_eq!(log.borrow().len(), 1);
}