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

// B410: `observe` (Q1842) is NON-FLAT — the module-path access
// (the B401 handle_event precedent; the name collides repo-wide).
use rewritten_rust::zen::live_folders::manager_ops::observe;
use rewritten_rust::zen::live_folders::{
    LiveFolder, LiveFolderState, TabsState, ZenLiveFoldersManager,
};

// Pins from probe b410_probe.js O1–O5 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFoldersManager.sys.mjs:101 — the queue row Q1842 (exact
// line, no ranges).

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

fn run(topic: &str, map: &HashMap<String, LiveFolder>, log: &Rc<RefCell<Vec<String>>>) {
    let log_stop = Rc::clone(log);
    let log_start = Rc::clone(log);
    observe(
        topic,
        map,
        &|f: &LiveFolder| log_stop.borrow_mut().push(format!("stop:{}", f.id)),
        &|f: &LiveFolder| log_start.borrow_mut().push(format!("start:{}", f.id)),
    );
}

#[test]
fn unit_wake_notification_stop_before_start_single() {
    // JS :105-107 — the per-folder stop() THEN start() order (O4):
    // one folder → exactly [stop, start].
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["solo"]);
    run("wake_notification", &map, &log);
    assert_eq!(
        *log.borrow(),
        vec!["stop:solo".to_string(), "start:solo".to_string()]
    );
}

#[test]
fn unit_two_folders_per_folder_adjacency() {
    // JS Map.values() = insertion order [a, b] → O1 log
    // [stop:a, start:a, stop:b, start:b]. The Rust HashMap order
    // diverges (QUIRK — recorded, NOT fixed): the pin is the
    // per-folder ADJACENCY (stop:x immediately before start:x)
    // plus the total count.
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["a", "b"]);
    run("wake_notification", &map, &log);
    let entries = log.borrow();
    assert_eq!(entries.len(), 4);
    for id in ["a", "b"] {
        let stop_at = entries
            .iter()
            .position(|e| e == &format!("stop:{id}"))
            .expect("stop entry");
        assert_eq!(
            entries[stop_at + 1],
            format!("start:{id}"),
            "adjacency broken for {id}"
        );
    }
}

#[test]
fn edge_unknown_topic_silent() {
    // JS :102 switch — NO default: unknown topics pass silently
    // (O2: "other-topic"/""/"Wake_Notification" → 0 calls).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["a"]);
    for topic in [
        "other-topic",
        "",
        "Wake_Notification",
        "wake_notification_x",
    ] {
        run(topic, &map, &log);
    }
    assert!(log.borrow().is_empty());
}

#[test]
fn edge_empty_map_wake_zero_calls() {
    // JS :105 — the values() loop over an EMPTY map → 0 seam calls
    // (O3).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = HashMap::new();
    run("wake_notification", &map, &log);
    assert!(log.borrow().is_empty());
}

#[test]
fn behavioral_case_sensitive_verbatim() {
    // The case string "wake_notification" is VERBATIM and
    // case-sensitive (O2): only the exact spelling matches.
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["a"]);
    run("WAKE_NOTIFICATION", &map, &log);
    run("Wake_Notification", &map, &log);
    assert!(log.borrow().is_empty());
    run("wake_notification", &map, &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_seam_call_counts() {
    // N folders → exactly N stop + N start calls (O1/O4 counts).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["x", "y", "z"]);
    run("wake_notification", &map, &log);
    let entries = log.borrow();
    assert_eq!(entries.iter().filter(|e| e.starts_with("stop:")).count(), 3);
    assert_eq!(
        entries.iter().filter(|e| e.starts_with("start:")).count(),
        3
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Two runs → the log DOUBLES (no state carried between calls);
    // the map is untouched (the seams take &references).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["a"]);
    run("wake_notification", &map, &log);
    let first = log.borrow().clone();
    run("wake_notification", &map, &log);
    let mut expected = first.clone();
    expected.extend(first);
    assert_eq!(*log.borrow(), expected);
    assert_eq!(map.len(), 1);
}

#[test]
fn security_map_not_mutated() {
    // The container parameter is &HashMap (immutable) — the port
    // CANNOT mutate the map (keys/values intact after the run).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&["a", "b"]);
    let before: Vec<String> = map.keys().cloned().collect();
    run("wake_notification", &map, &log);
    let after: Vec<String> = map.keys().cloned().collect();
    assert_eq!(before.len(), 2);
    assert_eq!(after.len(), 2);
    for key in &before {
        assert!(map.contains_key(key));
    }
}
