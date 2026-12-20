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
    adopt_synced_folder, FolderStateValues, LiveFolder, LiveFolderState, TabsState,
    ZenLiveFoldersManager,
};

// Pins from probe b410_probe.js D1–D10 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFoldersManager.sys.mjs:230 — the queue row Q1850 (exact
// line, no ranges). The `await this.stateRestored.promise`
// barrier is HOST-SIDE (B205/B257/B406 — the port body starts
// after it).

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

// The ctor-state collector: the construct seam records the
// FolderStateValues it received (post apply-defaults) so the
// pins can assert the defaults leg.
struct Harness {
    log: Rc<RefCell<Vec<String>>>,
    ctor_states: Rc<RefCell<Vec<FolderStateValues>>>,
}

impl Harness {
    fn new() -> Self {
        Self {
            log: Rc::new(RefCell::new(Vec::new())),
            ctor_states: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn run(
        &self,
        id: &str,
        provider_type: Option<&str>,
        state: Option<FolderStateValues>,
        map: &mut HashMap<String, LiveFolder>,
    ) {
        let log_reg = Rc::clone(&self.log);
        let log_ctor = Rc::clone(&self.log);
        let log_start = Rc::clone(&self.log);
        let log_save = Rc::clone(&self.log);
        let ctor_states = Rc::clone(&self.ctor_states);
        adopt_synced_folder(
            id,
            provider_type,
            state,
            map,
            // registry_get: the wired map holds "rss"/"github"
            // class handles (None mirrors undefined — probe D2/D4).
            &|pt: Option<&str>| {
                log_reg
                    .borrow_mut()
                    .push(format!("reg:{}", pt.unwrap_or("undefined")));
                match pt {
                    Some("rss") | Some("github") => Some(7),
                    _ => None,
                }
            },
            // construct_provider: builds the folder from the ctor
            // facts (the host wiring maps the carrier onto
            // LiveFolderState; the received state is recorded).
            &|handle: u64, cid: &str, st: &FolderStateValues| {
                log_ctor.borrow_mut().push(format!("ctor:{handle}:{cid}"));
                ctor_states.borrow_mut().push(st.clone());
                let mut live = folder(cid);
                live.state.interval = st.interval.unwrap_or(0);
                live.state.last_fetched = st.last_fetched.unwrap_or(0);
                live.state.options = st.options.clone().unwrap_or_default();
                live
            },
            // start_provider: Q1828 seam stand-in.
            &|f: &LiveFolder| log_start.borrow_mut().push(format!("start:{}", f.id)),
            // save_state: the BARE dispatch stand-in (Q1864 DONE
            // side-effectful — the B255/B267 precedent).
            || log_save.borrow_mut().push("save-state".to_owned()),
        );
    }
}

#[test]
fn unit_has_gate_early_return() {
    // JS :232-234 — the id already in the map → early return
    // BEFORE the registry read (D1/D7 — registry 0 calls).
    let h = Harness::new();
    let mut map = map_with(&["dup"]);
    h.run(
        "dup",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    assert!(h.log.borrow().is_empty());
    assert_eq!(map.len(), 1);
    assert!(h.ctor_states.borrow().is_empty());
}

#[test]
fn unit_registry_missing_returns() {
    // JS :235-238 — registry.get(unknown) → undefined → the
    // ctor-gate; 0 constructs, map unchanged (D2).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "new1",
        Some("unknown"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    assert_eq!(*h.log.borrow(), vec!["reg:unknown".to_owned()]);
    assert_eq!(map.len(), 0);
}

#[test]
fn unit_state_none_returns() {
    // JS :236-238 — `!state` (undefined) → the ctor-gate; the
    // registry WAS called (D3 — the gate order).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run("new1", Some("rss"), None, &mut map);
    assert_eq!(*h.log.borrow(), vec!["reg:rss".to_owned()]);
    assert_eq!(map.len(), 0);
}

#[test]
fn edge_config_absent_both_none() {
    // JS `= {}` default destructuring: config absent → BOTH keys
    // undefined → registry.get(undefined) → undefined → return
    // (D4 — the "reg:undefined" pin).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run("new1", None, None, &mut map);
    assert_eq!(*h.log.borrow(), vec!["reg:undefined".to_owned()]);
    assert_eq!(map.len(), 0);
}

#[test]
fn behavioral_happy_path_order() {
    // JS :239-246 — the tail order: ctor → insert → start →
    // saveState (D5 — the full log sequence).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f9",
        Some("github"),
        Some(FolderStateValues {
            interval: Some(100),
            last_fetched: Some(5),
            options: Some(HashMap::new()),
        }),
        &mut map,
    );
    assert_eq!(
        *h.log.borrow(),
        vec![
            "reg:github".to_owned(),
            "ctor:7:f9".to_owned(),
            "start:f9".to_owned(),
            "save-state".to_owned(),
        ]
    );
    assert_eq!(map.len(), 1);
}

#[test]
fn unit_apply_defaults_interval_zero_replaced() {
    // JS :241 — the `{ ...state }` spread copy fed through
    // applyDefaultStateValues: the `||=` FALSY leg — interval 0
    // REPLACES with 1800000 (D6 — the Q1857 domain).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f1",
        Some("rss"),
        Some(FolderStateValues {
            interval: Some(0),
            last_fetched: Some(50),
            options: Some(HashMap::new()),
        }),
        &mut map,
    );
    let states = h.ctor_states.borrow();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].interval, Some(1800000));
}

#[test]
fn unit_apply_defaults_fills_absent() {
    // The `||=` fill legs: lastFetched undefined → 0; options
    // null → {} (D6 — the falsy-assignment domain).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f1",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    let states = h.ctor_states.borrow();
    assert_eq!(states[0].interval, Some(1800000));
    assert_eq!(states[0].last_fetched, Some(0));
    assert_eq!(states[0].options, Some(HashMap::new()));
}

#[test]
fn edge_empty_state_passes_gate() {
    // JS `!state` — the EMPTY OBJECT is truthy (D10): Some(empty
    // carrier) passes the gate → the construction fires.
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f7",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    assert_eq!(map.len(), 1);
    assert!(h.log.borrow().contains(&"ctor:7:f7".to_owned()));
}

#[test]
fn behavioral_start_receives_inserted_folder() {
    // JS :244-245 — set BEFORE start; the start seam receives
    // the INSERTED folder (D8 — the id matches the map key).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f5",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    assert!(map.contains_key("f5"));
    let start_entry = h
        .log
        .borrow()
        .iter()
        .find(|e| e.starts_with("start:"))
        .cloned()
        .expect("start entry");
    assert_eq!(start_entry, "start:f5");
}

#[test]
fn behavioral_save_state_is_last() {
    // JS :246 — saveState() closes the body (D9 — the log tail).
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f6",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    let log = h.log.borrow();
    assert_eq!(log.last().map(String::as_str), Some("save-state"));
}

#[test]
fn purity_second_call_has_gated() {
    // The second call with the SAME id hits the has-gate (the
    // first call inserted it — D1 leg): ctor stays ×1.
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        "f1",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    h.run(
        "f1",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    assert_eq!(h.ctor_states.borrow().len(), 1);
    assert_eq!(map.len(), 1);
}

#[test]
fn security_id_verbatim_key() {
    // The insert key is VERBATIM (no trimming — the D-legs
    // contract): a spaced id lands as the exact map key.
    let h = Harness::new();
    let mut map = map_with(&[]);
    h.run(
        " spaced ",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
    );
    assert!(map.contains_key(" spaced "));
    assert_eq!(map.len(), 1);
}
