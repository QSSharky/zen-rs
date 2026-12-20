// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::live_folders::normalize_and_validate_encoding_label;

// Pins from probe b411_probe.js N1–N7 (Node v24 host-language
// reimplementation; NOT original-code runs). Citation:
// ZenLiveFolder.sys.mjs:331 — the queue row Q1837 (exact line, no
// ranges). The WHATWG TextDecoder validation rides the `validate`
// seam (Some = `.encoding`, None = the throw mirror).

// The seam harness: records the label it receives; maps known labels
// to a normalized form, unknown → None (the TextDecoder throw mirror).
fn harness(log: &Rc<RefCell<Vec<String>>>) -> impl Fn(&str) -> Option<String> + '_ {
    let log_validate = Rc::clone(log);
    move |l: &str| {
        log_validate.borrow_mut().push(format!("validate:{l}"));
        match l {
            "utf-8" => Some("utf-8".to_owned()),
            "UTF-8" => Some("utf-8".to_owned()),
            _ => None,
        }
    }
}

#[test]
fn unit_empty_label_null() {
    // JS :332-335 — "" trims to "" → falsy → null; validate NEVER
    // runs (N1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let result = normalize_and_validate_encoding_label("", &validate);
    assert_eq!(result, None);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_whitespace_only_null() {
    // JS :332 — "   ".trim() → "" → falsy → null (N2 — the trim
    // precedes the gate).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let result = normalize_and_validate_encoding_label("   \t ", &validate);
    assert_eq!(result, None);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_tab_newline_whitespace_null() {
    // The JS <ILS> line terminators (\n \r) + <WS> tab — Rust trim
    // covers both (the divergence quirk is U+200B/U+FEFF only — the
    // port doc).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let result = normalize_and_validate_encoding_label("\t\n \r ", &validate);
    assert_eq!(result, None);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_valid_label_validates() {
    // JS :336-338 — a non-empty label → TextDecoder → .encoding
    // (N4 — the seam result rides through).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let result = normalize_and_validate_encoding_label("utf-8", &validate);
    assert_eq!(result, Some("utf-8".to_owned()));
}

#[test]
fn unit_label_trimmed_before_seam() {
    // JS :332 — the trim lands BEFORE the TextDecoder constructor:
    // the seam receives the TRIMMED label (N5).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let result = normalize_and_validate_encoding_label("  UTF-8  ", &validate);
    assert_eq!(result, Some("utf-8".to_owned()));
    assert_eq!(*log.borrow(), vec!["validate:UTF-8".to_owned()]);
}

#[test]
fn unit_seam_null_result() {
    // JS :339-342 — the throwing constructor (invalid/unsupported
    // label) → catch → null (N6 — the seam None leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let result = normalize_and_validate_encoding_label("bogus-charset", &validate);
    assert_eq!(result, None);
    assert_eq!(*log.borrow(), vec!["validate:bogus-charset".to_owned()]);
}

#[test]
fn unit_empty_seam_result_rides_verbatim() {
    // N7 — the JS `return` has NO falsy check on `.encoding`: the
    // seam result rides VERBATIM (Some("") stays Some("") HERE — the
    // caller sniff_charset's truthy gate is THAT leg's business — the
    // N7/C8 split).
    let validate = |l: &str| Some(l.to_owned());
    let result = normalize_and_validate_encoding_label("weird", &validate);
    assert_eq!(result, Some("weird".to_owned()));
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let validate2 = |l: &str| {
        log2.borrow_mut().push(l.to_owned());
        Some(String::new())
    };
    let result2 = normalize_and_validate_encoding_label("weird", &validate2);
    assert_eq!(result2, Some(String::new()));
    assert_eq!(*log2.borrow(), vec!["weird".to_owned()]);
}

#[test]
fn unit_seam_call_counts() {
    // One non-empty call → validate ×1; one empty call → ×0 (the
    // gate precedes the seam — N1/N4 count leg).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let _ = normalize_and_validate_encoding_label("utf-8", &validate);
    let _ = normalize_and_validate_encoding_label("", &validate);
    let _ = normalize_and_validate_encoding_label("   ", &validate);
    let _ = normalize_and_validate_encoding_label("UTF-8", &validate);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn purity_repeated_calls_identical() {
    // Two identical calls → identical results (no carried state).
    let log = Rc::new(RefCell::new(Vec::new()));
    let validate = harness(&log);
    let first = normalize_and_validate_encoding_label("utf-8", &validate);
    let second = normalize_and_validate_encoding_label("utf-8", &validate);
    assert_eq!(first, second);
    assert_eq!(first, Some("utf-8".to_owned()));
}
