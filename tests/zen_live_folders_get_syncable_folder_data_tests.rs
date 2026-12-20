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
    get_syncable_folder_data, LiveFolder, LiveFolderState, SyncableEnvelope, SyncableState,
    TabsState, ZenLiveFoldersManager,
};

// Pins from probe b410_probe.js S1–S5 + S2b (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenLiveFoldersManager.sys.mjs:212 — the queue row
// Q1849 (exact line, no ranges).

fn folder(id: &str, type_: &str) -> LiveFolder {
    LiveFolder {
        id: id.to_owned(),
        type_: type_.to_owned(),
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

fn map_with(entries: &[(&str, &str)]) -> HashMap<String, LiveFolder> {
    entries
        .iter()
        .map(|(id, type_)| ((*id).to_string(), folder(id, type_)))
        .collect()
}

// The seam harness: `serialize_state` returns the TWO deleted keys
// present (Some/Some); `constructor_type` stands in for the JS
// static class read (`liveFolder.constructor.type`) via the
// instance `type_` field (the host wires the static — probe S2b
// pins the static values "github"/"rss").
fn run(
    map: &HashMap<String, LiveFolder>,
    id: &str,
    log: &Rc<RefCell<Vec<String>>>,
) -> Option<SyncableEnvelope> {
    let log_serialize = Rc::clone(log);
    let log_type = Rc::clone(log);
    get_syncable_folder_data(
        map,
        id,
        &|_f: &LiveFolder| {
            log_serialize
                .borrow_mut()
                .push("serialize".to_owned());
            SyncableState {
                last_fetched: Some(555),
                last_error_id: Some("err-1".to_owned()),
            }
        },
        &|f: &LiveFolder| {
            log_type.borrow_mut().push("type".to_owned());
            f.type_.clone()
        },
    )
}

#[test]
fn unit_absent_id_returns_none_and_seams_stay_silent() {
    // JS :213-216 — the falsy gate: absent folder → null, BOTH
    // seams silent (S1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "rss")]);
    let result = run(&map, "ghost", &log);
    assert!(result.is_none());
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_found_deletes_both_keys() {
    // JS :218-219 — the two deletes → the envelope state carries
    // None/None (S2 — Some/Some inputs).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "rss")]);
    let envelope = run(&map, "f1", &log).expect("present id");
    assert_eq!(envelope.state.last_fetched, None);
    assert_eq!(envelope.state.last_error_id, None);
}

#[test]
fn unit_seam_none_inputs_stay_none() {
    // The delete legs are NO-OPs when the keys are already absent
    // (S3 — None/None in → None/None out).
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let log_serialize = Rc::clone(&log);
    let map = map_with(&[("f1", "rss")]);
    let result = get_syncable_folder_data(
        &map,
        "f1",
        &|_f: &LiveFolder| {
            log_serialize.borrow_mut().push("serialize".to_owned());
            SyncableState {
                last_fetched: None,
                last_error_id: None,
            }
        },
        &|_f: &LiveFolder| "rss".to_owned(),
    );
    let envelope = result.expect("present id");
    assert_eq!(envelope.state.last_fetched, None);
    assert_eq!(envelope.state.last_error_id, None);
    // serialize fired ×1 (the seam ran; the deletes are no-ops).
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_folder_type_verbatim() {
    // JS :220 — `liveFolder.constructor.type` rides VERBATIM into
    // the envelope (S2/S2b — the static values "rss"/"github").
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "github"), ("f2", "rss")]);
    let github = run(&map, "f1", &log).expect("f1");
    assert_eq!(github.folder_type, "github");
    let rss = run(&map, "f2", &log).expect("f2");
    assert_eq!(rss.folder_type, "rss");
}

#[test]
fn behavioral_seam_order_serialize_before_type() {
    // JS :217 serialize THEN :220 type-read (S5 — the order pin).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "rss")]);
    let _ = run(&map, "f1", &log);
    assert_eq!(*log.borrow(), vec!["serialize".to_owned(), "type".to_owned()]);
}

#[test]
fn unit_seam_call_counts_exactly_one_each() {
    // One port call → serialize ×1 + type ×1 (S5/S6 legs).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "rss")]);
    let _ = run(&map, "f1", &log);
    let entries = log.borrow();
    assert_eq!(entries.iter().filter(|e| *e == "serialize").count(), 1);
    assert_eq!(entries.iter().filter(|e| *e == "type").count(), 1);
}

#[test]
fn edge_empty_map_returns_none() {
    // The empty container → the gate fires (S1 leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map: HashMap<String, LiveFolder> = HashMap::new();
    assert!(run(&map, "f1", &log).is_none());
    assert!(log.borrow().is_empty());
}

#[test]
fn purity_repeated_calls_identical() {
    // Two runs with fresh seams → EQUAL envelopes (the carrier is
    // owned; no shared mutation).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "rss")]);
    let first = run(&map, "f1", &log).expect("f1");
    let second = run(&map, "f1", &log).expect("f1");
    assert_eq!(first, second);
}

#[test]
fn security_map_not_mutated() {
    // The container is &HashMap (immutable) — the keys survive
    // (the deletes hit the OWNED carrier copy, probe S4).
    let log = Rc::new(RefCell::new(Vec::new()));
    let map = map_with(&[("f1", "rss"), ("f2", "github")]);
    let _ = run(&map, "f1", &log);
    assert_eq!(map.len(), 2);
    assert!(map.contains_key("f1"));
    assert!(map.contains_key("f2"));
}