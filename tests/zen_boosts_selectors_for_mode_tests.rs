// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#selectorsForMode(boostData, mode)` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:342` (queue row Q0542 — own
// line, exact, no range; size 7): the «focus»-ternary over the two
// selector-list keys + the falsy-create guard + the return.
// Pins from probe b247_probe.js S1–S7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::selectors_for_mode;
use std::cell::RefCell;

/// The boostData seam log: one entry per read/write with the key and
/// (for writes) the created value — the probe S-series witness.
#[derive(Debug, PartialEq, Eq)]
enum Event {
    Read(String),
    Write(String, Vec<String>),
}

#[derive(Default)]
struct DataLog {
    events: RefCell<Vec<Event>>,
}

/// The get_key seam: records the key, answers from the modelled value.
fn get_seam(
    log: &DataLog,
    value: Option<Vec<String>>,
) -> impl FnOnce(&str) -> Option<Vec<String>> + '_ {
    move |key: &str| {
        log.events.borrow_mut().push(Event::Read(key.to_string()));
        value.clone()
    }
}

/// The set_key seam: records the key + the written (created) list.
fn set_seam(log: &DataLog) -> impl FnOnce(&str, Vec<String>) + '_ {
    move |key: &str, value: Vec<String>| {
        log.events
            .borrow_mut()
            .push(Event::Write(key.to_string(), value));
    }
}

/// Independent test reference for the original body
/// (ZenBoostsManager.sys.mjs:342-348): the ternary + the falsy guard.
fn reference_selectors_for_mode(
    mode: &str,
    value: Option<Vec<String>>,
) -> (String, Vec<String>, bool) {
    let key = if mode == "focus" {
        "focusSelectors".to_string()
    } else {
        "zapSelectors".to_string()
    };
    match value {
        Some(v) => (key, v, false),
        None => (key, Vec::new(), true),
    }
}

#[test]
fn unit_focus_absent_creates_empty_list() {
    // Probe S1: «focus» → «focusSelectors»; absent → the [] CREATE
    // fires; the result is the created empty list.
    let log = DataLog::default();
    let r = selectors_for_mode("focus", get_seam(&log, None), set_seam(&log));
    assert_eq!(r, Vec::<String>::new());
    assert_eq!(
        *log.events.borrow(),
        vec![
            Event::Read("focusSelectors".to_string()),
            Event::Write("focusSelectors".to_string(), Vec::new()),
        ]
    );
}

#[test]
fn unit_zap_absent_creates_empty_list() {
    // Probe S2: «zap» → «zapSelectors»; absent → create [].
    let log = DataLog::default();
    let r = selectors_for_mode("zap", get_seam(&log, None), set_seam(&log));
    assert_eq!(r, Vec::<String>::new());
    assert_eq!(
        *log.events.borrow(),
        vec![
            Event::Read("zapSelectors".to_string()),
            Event::Write("zapSelectors".to_string(), Vec::new()),
        ]
    );
}

#[test]
fn unit_non_focus_modes_take_else_leg() {
    // Probe S3/S3b: «» AND «FOCUS» (=== is case-sensitive) → the else
    // leg → «zapSelectors».
    for mode in ["", "FOCUS", "Focus", "focu", "zap2"] {
        let log = DataLog::default();
        selectors_for_mode(mode, get_seam(&log, None), set_seam(&log));
        assert_eq!(
            *log.events.borrow(),
            vec![
                Event::Read("zapSelectors".to_string()),
                Event::Write("zapSelectors".to_string(), Vec::new()),
            ],
            "mode {mode:?} must take the else leg"
        );
    }
}

#[test]
fn unit_existing_array_returned_without_create() {
    // Probe S4: a present list → NO create; returned AS-IS (the port
    // carries the seam VALUE; the JS reference-identity nuance is
    // recorded in the port doc).
    let log = DataLog::default();
    let stored = vec!["a".to_string(), ".b".to_string()];
    let r = selectors_for_mode("zap", get_seam(&log, Some(stored.clone())), set_seam(&log));
    assert_eq!(r, stored);
    assert_eq!(
        *log.events.borrow(),
        vec![Event::Read("zapSelectors".to_string())]
    );
}

#[test]
fn unit_empty_array_is_truthy_no_create() {
    // Probe S5: `[]` is TRUTHY in JS — the falsy guard does NOT fire
    // on the empty array; returned as-is.
    let log = DataLog::default();
    let r = selectors_for_mode("focus", get_seam(&log, Some(Vec::new())), set_seam(&log));
    assert_eq!(r, Vec::<String>::new());
    assert_eq!(
        *log.events.borrow(),
        vec![Event::Read("focusSelectors".to_string())]
    );
}

#[test]
fn unit_none_value_triggers_create() {
    // Probe S6: null/undefined (the seam None) → FALSY → the []
    // create fires; the result is the created list.
    let log = DataLog::default();
    let r = selectors_for_mode("focus", get_seam(&log, None), set_seam(&log));
    let (key, value, created) = reference_selectors_for_mode("focus", None);
    assert_eq!(key, "focusSelectors".to_string());
    assert!(created);
    assert_eq!(r, value);
    assert_eq!(
        *log.events.borrow(),
        vec![
            Event::Read("focusSelectors".to_string()),
            Event::Write("focusSelectors".to_string(), Vec::new()),
        ]
    );
}

#[test]
fn unit_key_literals_verbatim() {
    // The two key literals are port-owned VERBATIM («focusSelectors» /
    // «zapSelectors» — the ternary legs) and the read precedes the
    // write (the collapsed read→write→read sequence, probe S1b).
    let log_focus = DataLog::default();
    selectors_for_mode("focus", get_seam(&log_focus, None), set_seam(&log_focus));
    let focus_keys: Vec<String> = log_focus
        .events
        .borrow()
        .iter()
        .map(|e| match e {
            Event::Read(k) | Event::Write(k, _) => k.clone(),
        })
        .collect();
    assert_eq!(
        focus_keys,
        vec!["focusSelectors".to_string(), "focusSelectors".to_string()]
    );
    let log_zap = DataLog::default();
    selectors_for_mode("zap", get_seam(&log_zap, None), set_seam(&log_zap));
    let zap_keys: Vec<String> = log_zap
        .events
        .borrow()
        .iter()
        .map(|e| match e {
            Event::Read(k) | Event::Write(k, _) => k.clone(),
        })
        .collect();
    assert_eq!(
        zap_keys,
        vec!["zapSelectors".to_string(), "zapSelectors".to_string()]
    );
}

#[test]
fn unit_present_value_matches_reference() {
    // The present-value branch against the independent reference:
    // Some(v) → (key, v, no create) for both modes.
    for mode in ["focus", "zap", "other"] {
        let value = vec!["sel".to_string()];
        let (key, expected, created) = reference_selectors_for_mode(mode, Some(value.clone()));
        assert!(!created);
        let log = DataLog::default();
        let r = selectors_for_mode(mode, get_seam(&log, Some(value.clone())), set_seam(&log));
        assert_eq!(r, expected);
        assert_eq!(*log.events.borrow(), vec![Event::Read(key)]);
    }
}
