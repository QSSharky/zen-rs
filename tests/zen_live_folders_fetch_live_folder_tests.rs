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
    fetch_items, fetch_live_folder, LiveFolder, LiveFolderItems, LiveFolderProviderError,
    LiveFolderState, TabsState, ZenLiveFoldersManager,
};

// Pins from probe b411_probe.js F1–F6 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFolder.sys.mjs:73 — the queue row Q1830 (exact line, no
// ranges). The async barrier (await fetchItems) is HOST-RESOLVED
// (B406 — the mirror is synchronous; the call ORDER is the pin).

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

// The happy-leg harness: fetch → Ok(items), logging the seam calls.
fn run_ok(
    live: &mut LiveFolder,
    now: u64,
    log: &Rc<RefCell<Vec<String>>>,
) -> Option<LiveFolderItems> {
    let log_fetch = Rc::clone(log);
    let log_save = Rc::clone(log);
    let log_dispatch = Rc::clone(log);
    fetch_live_folder(
        live,
        now,
        move || {
            log_fetch.borrow_mut().push("fetch-items".to_owned());
            Ok(LiveFolderItems)
        },
        move || log_save.borrow_mut().push("save".to_owned()),
        move |f: &LiveFolder, _items: &LiveFolderItems| {
            log_dispatch
                .borrow_mut()
                .push(format!("dispatch:{}:{}", f.id, f.state.last_fetched));
        },
    )
}

#[test]
fn unit_ok_leg_full_sequence() {
    // JS :75-80 — the ok leg: fetch → mutate → save → dispatch →
    // return items (F1 — the full sequence).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut live = folder("f1");
    let result = run_ok(&mut live, 555, &log);
    assert_eq!(result, Some(LiveFolderItems));
    assert_eq!(live.state.last_fetched, 555);
    assert_eq!(
        *log.borrow(),
        vec![
            "fetch-items".to_owned(),
            "save".to_owned(),
            "dispatch:f1:555".to_owned(),
        ]
    );
}

#[test]
fn unit_state_mutation_before_save_before_dispatch() {
    // F2 — the order: the state mutation lands BEFORE save; the
    // dispatch seam SEES the mutated state (the :76-79 sequence —
    // the dispatch-log pin «dispatch:f1:555» proves mutation-first).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut live = folder("f2");
    let _ = run_ok(&mut live, 42, &log);
    assert_eq!(live.state.last_fetched, 42);
    assert!(log.borrow().contains(&"dispatch:f2:42".to_owned()));
}

#[test]
fn unit_err_leg_null_untouched() {
    // JS :81-83 — the catch leg: Err → null; the state UNTOUCHED;
    // save/dispatch 0 calls (F3).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut live = folder("f3");
    let log_fetch = Rc::clone(&log);
    let result = fetch_live_folder(
        &mut live,
        555,
        move || {
            log_fetch.borrow_mut().push("fetch-items".to_owned());
            Err(LiveFolderProviderError)
        },
        || panic!("save must not fire on the Err leg"),
        |_f: &LiveFolder, _i: &LiveFolderItems| panic!("dispatch must not fire on the Err leg"),
    );
    assert_eq!(result, None);
    assert_eq!(live.state.last_fetched, 0);
    assert_eq!(*log.borrow(), vec!["fetch-items".to_owned()]);
}

#[test]
fn unit_base_stub_always_null() {
    // F6 — the BASE-class reality: the Q1825 fetchItems stub ALWAYS
    // throws Unimplemented (B325 category E) → the fetch seam wired
    // to the REAL fetch_items port (the `Result<(), E>` → items-leg
    // wrapper — the stub Errs, so the wrapper NEVER produces items) →
    // the Err leg → None.
    let mut live = folder("base");
    let result = fetch_live_folder(
        &mut live,
        1,
        move || fetch_items().map(|()| LiveFolderItems),
        || {},
        |_f: &LiveFolder, _i: &LiveFolderItems| {},
    );
    assert_eq!(result, None);
    assert_eq!(live.state.last_fetched, 0);
}

#[test]
fn unit_error_value_unobservable() {
    // F4/opacity — the JS catch{} NEVER inspects the error (the error
    // type unobservable — the port doc): ANY Err rides the same null
    // leg (the base stub's LiveFolderProviderError is the only typed
    // value the base class produces — the message is pinned here).
    let mut live = folder("err");
    let result = fetch_live_folder(
        &mut live,
        1,
        || Err(LiveFolderProviderError),
        || {},
        |_f: &LiveFolder, _i: &LiveFolderItems| {},
    );
    assert_eq!(result, None);
    assert_eq!(LiveFolderProviderError.message(), "Unimplemented");
}

#[test]
fn unit_now_ms_lands_verbatim() {
    // JS :76 — state.lastFetched = Date.now() — the host-extracted
    // timestamp lands VERBATIM (no transform — the facts-in pin).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut live = folder("now");
    let _ = run_ok(&mut live, 1_734_000_000_000, &log);
    assert_eq!(live.state.last_fetched, 1_734_000_000_000);
}

#[test]
fn unit_seam_call_counts_ok_leg() {
    // One ok-leg call → fetch ×1 + save ×1 + dispatch ×1 (F1 counts).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut live = folder("counts");
    let _ = run_ok(&mut live, 1, &log);
    let entries = log.borrow();
    assert_eq!(entries.iter().filter(|e| *e == "fetch-items").count(), 1);
    assert_eq!(entries.iter().filter(|e| *e == "save").count(), 1);
    assert_eq!(
        entries
            .iter()
            .filter(|e| e.starts_with("dispatch:"))
            .count(),
        1
    );
}

#[test]
fn behavioral_second_call_reruns_sequence() {
    // The port is stateless — a second call re-runs the full sequence
    // (the log quadruples: 2×(fetch+save+dispatch); the timestamp
    // updates — no latching).
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut live = folder("twice");
    let _ = run_ok(&mut live, 10, &log);
    let _ = run_ok(&mut live, 20, &log);
    assert_eq!(log.borrow().len(), 6);
    assert_eq!(live.state.last_fetched, 20);
}

#[test]
fn security_folder_identity_to_dispatch() {
    // F5 — the dispatch seam receives THE folder (the `this` mirror —
    // the id pin) and the items by reference (the unit carrier —
    // equality).
    let mut live = folder("identity");
    let seen_id = Rc::new(RefCell::new(String::new()));
    let seen_id_clone = Rc::clone(&seen_id);
    let _ = fetch_live_folder(
        &mut live,
        1,
        || Ok(LiveFolderItems),
        || {},
        move |f: &LiveFolder, _i: &LiveFolderItems| {
            *seen_id_clone.borrow_mut() = f.id.clone();
        },
    );
    assert_eq!(*seen_id.borrow(), "identity");
}
