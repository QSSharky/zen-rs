// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init()` — `src/zen/mods/ZenMods.mjs:485`
// (Q2027 — size 47): the promiseInitialized-FIRST await leg, the
// disable-all/safe-mode guard (the VERBATIM warn + EARLY RETURN —
// the observer tail is SKIPPED), the catch (the VERBATIM
// «[ZenMods]: Error loading Zen Mods:» — the tail STILL runs), the
// observer tail (the DIRECT lib::update_pref call + the VERBATIM
// «zen.themes.disable-all» x2 + the u64 bound-observer handles) +
// the unload cleanup box ("unload", once: true).
// Citation: ZenMods.mjs:485 — the queue row Q2027 (own line,
// exact, no range). Pins from probe b205_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
// Complexity 47 > 20 — PER-BRANCH unit tests on every branch
// (the GOAL §3 rule).
use rewritten_rust::zen::mods::ops::init;
use rewritten_rust::zen::mods::ops::{ModsMapInput, ModsMapOutput};
use std::cell::RefCell;
use std::rc::Rc;

// The expected literals (the port-owned VERBATIM set) + the observer
// handles (the opaque u64 identities — the B202 map-handle form).
const UPDATE_PREF_LITERAL: &str = "zen.mods.updated-value-observer";
const DISABLE_ALL_LITERAL: &str = "zen.themes.disable-all";
const WARN_LITERAL: &str = "[ZenMods]: Mods disabled by user or in safe mode.";
const ERROR_LITERAL: &str = "[ZenMods]: Error loading Zen Mods:";
const REBUILD_HANDLE: u64 = 11;
const DISABLE_HANDLE: u64 = 22;

/// The init leg answers — every leg is configurable per test.
#[derive(Clone)]
struct Config {
    in_safe_mode: bool,
    promise_answer: Result<(), String>,
    disable_all: bool,
    mods_answer: Result<Vec<ModsMapInput>, String>,
    map_answer: Result<Vec<ModsMapOutput>, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            in_safe_mode: false,
            promise_answer: Ok(()),
            disable_all: false,
            mods_answer: Ok(vec![mod_input("a", "A")]),
            map_answer: Ok(vec![map_output("A")]),
        }
    }
}

fn mod_input(id: &str, name: &str) -> ModsMapInput {
    ModsMapInput {
        id: id.to_string(),
        name: Some(name.to_string()),
        enabled: Some(true),
        preferences: Some("{}".to_string()),
    }
}

fn map_output(name: &str) -> ModsMapOutput {
    ModsMapOutput {
        name: Some(name.to_string()),
        enabled: Some(true),
        preferences: vec![],
    }
}

/// The port run — every leg logs into the Rc-shared event lists (the
/// remove_observer leg needs 'static for the cleanup box — the Rc
/// clone rides moved into it); the unload box rides OUT (the tests
/// fire it).
fn run(
    config: &Config,
) -> (
    Rc<RefCell<Vec<String>>>,
    Rc<RefCell<Vec<String>>>,
    Rc<RefCell<Vec<(String, String)>>>,
    Option<Box<dyn FnMut()>>,
) {
    let events = Rc::new(RefCell::new(Vec::new()));
    let warns = Rc::new(RefCell::new(Vec::new()));
    let errors = Rc::new(RefCell::new(Vec::new()));
    let mut unload_box: Option<Box<dyn FnMut()>> = None;
    let remove_events = Rc::clone(&events);
    init(
        config.in_safe_mode,
        || {
            events.borrow_mut().push("promiseInit".to_string());
            config.promise_answer.clone()
        },
        |pref, default| {
            events
                .borrow_mut()
                .push(format!("getBoolPref:{pref}:{default}"));
            config.disable_all
        },
        || {
            events.borrow_mut().push("getEnabledMods".to_string());
            config.mods_answer.clone()
        },
        |mods| {
            events.borrow_mut().push(format!("map:{}", mods.len()));
            config.map_answer.clone()
        },
        |outputs| {
            events
                .borrow_mut()
                .push(format!("writeToDom:{}", outputs.len()));
        },
        |message| warns.borrow_mut().push(message.to_string()),
        |message, detail| errors.borrow_mut().push((message.to_string(), detail)),
        |pref, handle| {
            events
                .borrow_mut()
                .push(format!("addObserver:{pref}:{handle}"))
        },
        move |pref, handle| {
            remove_events
                .borrow_mut()
                .push(format!("removeObserver:{pref}:{handle}"));
        },
        |event, once, listener| {
            events.borrow_mut().push(format!("unload:{event}:{once}"));
            unload_box = Some(listener);
        },
        REBUILD_HANDLE,
        DISABLE_HANDLE,
    );
    (events, warns, errors, unload_box)
}

/// I1: the disable-all guard — the VERBATIM warn + the EARLY RETURN;
/// the getEnabledMods leg and the WHOLE observer tail are SKIPPED.
#[test]
fn disable_all_warns_and_skips_tail() {
    let config = Config {
        disable_all: true,
        ..Config::default()
    };
    let (events, warns, errors, unload) = run(&config);
    assert_eq!(*warns.borrow(), vec![WARN_LITERAL.to_string()]);
    assert!(errors.borrow().is_empty());
    assert!(!events.borrow().iter().any(|e| e == "getEnabledMods"));
    assert!(!events.borrow().iter().any(|e| e.starts_with("addObserver")));
    assert!(unload.is_none());
}

/// I2: the safe-mode leg (Services.appinfo.inSafeMode — the
/// host-conducted parameter) — the SAME early return.
#[test]
fn safe_mode_warns_and_skips_tail() {
    let config = Config {
        in_safe_mode: true,
        ..Config::default()
    };
    let (events, warns, _, unload) = run(&config);
    assert_eq!(*warns.borrow(), vec![WARN_LITERAL.to_string()]);
    assert!(!events.borrow().iter().any(|e| e == "getEnabledMods"));
    assert!(!events.borrow().iter().any(|e| e.starts_with("addObserver")));
    assert!(unload.is_none());
}

/// I3+I7: the happy flow — the promiseInitialized FIRST (the order
/// witness), then the guard leg (the VERBATIM literal + the false
/// default), then getEnabledMods → map → writeToDom.
#[test]
fn happy_flow_order() {
    let (events, _, _, _) = run(&Config::default());
    let events = events.borrow();
    assert_eq!(events[0], "promiseInit");
    assert_eq!(events[1], "getBoolPref:zen.themes.disable-all:false");
    assert_eq!(events[2], "getEnabledMods");
    assert_eq!(events[3], "map:1");
    assert_eq!(events[4], "writeToDom:1");
}

/// I3: the observer registration — addObserver x2 (the DIRECT
/// lib::update_pref literal + the VERBATIM disable-all literal; the
/// u64 handles ride) + the unload listener ("unload", once: true).
#[test]
fn observer_registration() {
    let (events, _, _, unload) = run(&Config::default());
    let events = events.borrow();
    assert!(events.contains(&format!(
        "addObserver:{UPDATE_PREF_LITERAL}:{REBUILD_HANDLE}"
    )));
    assert!(events.contains(&format!(
        "addObserver:{DISABLE_ALL_LITERAL}:{DISABLE_HANDLE}"
    )));
    assert!(events.contains(&"unload:unload:true".to_string()));
    assert!(unload.is_some());
}

/// I4: the unload cleanup — firing the captured box removes BOTH
/// observers (the same literals + the same handles).
#[test]
fn unload_cleanup_removes_both() {
    let (events, _, _, mut unload) = run(&Config::default());
    let listener = unload.as_mut().expect("the unload listener registered");
    listener();
    let events = events.borrow();
    assert!(events.contains(&format!(
        "removeObserver:{UPDATE_PREF_LITERAL}:{REBUILD_HANDLE}"
    )));
    assert!(events.contains(&format!(
        "removeObserver:{DISABLE_ALL_LITERAL}:{DISABLE_HANDLE}"
    )));
}

/// I5: the getEnabledMods rejection — the catch logs the VERBATIM
/// template + the detail; the map/writeToDom legs never run; the
/// observer tail STILL registers (the catch does NOT skip it).
#[test]
fn get_enabled_reject_caught_tail_still_runs() {
    let config = Config {
        mods_answer: Err("mods-reject".to_string()),
        ..Config::default()
    };
    let (events, warns, errors, unload) = run(&config);
    assert_eq!(
        *errors.borrow(),
        vec![(ERROR_LITERAL.to_string(), "mods-reject".to_string())]
    );
    assert!(warns.borrow().is_empty());
    assert!(!events.borrow().iter().any(|e| e.starts_with("map:")));
    assert!(!events.borrow().iter().any(|e| e.starts_with("writeToDom")));
    assert!(events.borrow().contains(&format!(
        "addObserver:{UPDATE_PREF_LITERAL}:{REBUILD_HANDLE}"
    )));
    assert!(events.borrow().contains(&format!(
        "addObserver:{DISABLE_ALL_LITERAL}:{DISABLE_HANDLE}"
    )));
    assert!(unload.is_some());
}

/// I6: the map-chain rejection (the Q2028 seam — the host wires
/// ops::map; the exists-reject path of Q2025 lands here) — the same
/// catch + the tail.
#[test]
fn map_reject_caught_tail_still_runs() {
    let config = Config {
        map_answer: Err("map-reject".to_string()),
        ..Config::default()
    };
    let (events, _, errors, unload) = run(&config);
    assert_eq!(
        *errors.borrow(),
        vec![(ERROR_LITERAL.to_string(), "map-reject".to_string())]
    );
    assert!(!events.borrow().iter().any(|e| e.starts_with("writeToDom")));
    assert!(events.borrow().iter().any(|e| e.starts_with("addObserver")));
    assert!(unload.is_some());
}

/// The promiseInitialized rejection — the FIRST leg; the guard and
/// the rest of the try never run; the catch + the tail.
#[test]
fn promise_init_reject_caught() {
    let config = Config {
        promise_answer: Err("init-reject".to_string()),
        ..Config::default()
    };
    let (events, _, errors, unload) = run(&config);
    assert_eq!(
        *errors.borrow(),
        vec![(ERROR_LITERAL.to_string(), "init-reject".to_string())]
    );
    assert!(!events.borrow().iter().any(|e| e.starts_with("getBoolPref")));
    assert!(events.borrow().iter().any(|e| e.starts_with("addObserver")));
    assert!(unload.is_some());
}

/// The catch-path ORDER — the getEnabledMods leg runs BEFORE the
/// observer tail (the tail is the LAST block — :520-530).
#[test]
fn catch_path_tail_follows() {
    let config = Config {
        mods_answer: Err("x".to_string()),
        ..Config::default()
    };
    let (events, _, _, _) = run(&config);
    let events = events.borrow();
    let mods_index = events
        .iter()
        .position(|e| e == "getEnabledMods")
        .expect("the getEnabledMods leg runs");
    let tail_index = events
        .iter()
        .position(|e| e.starts_with("addObserver"))
        .expect("the tail registers");
    assert!(mods_index < tail_index);
}
