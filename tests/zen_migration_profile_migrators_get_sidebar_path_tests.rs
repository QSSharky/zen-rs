// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::get_sidebar_path;
use std::cell::RefCell;
use std::rc::Rc;

// Probe b261_probe.js 28/28 (pins M1-M7) — Node ground truth with
// mocked PathUtils (parent/join recorders). PURE ASCII. The mocks
// below mirror the probe: parent strips the last segment (i > 0),
// join concatenates with "/".

fn parent_mock(log: &Rc<RefCell<Vec<String>>>) -> impl Fn(&str) -> String {
    let log = Rc::clone(log);
    move |p: &str| {
        log.borrow_mut().push(format!("parent:{p}"));
        match p.rfind('/') {
            Some(i) if i > 0 => p[..i].to_string(),
            _ => "/".to_string(),
        }
    }
}

fn join_mock(log: &Rc<RefCell<Vec<String>>>) -> impl Fn(String, &'static str) -> String {
    let log = Rc::clone(log);
    move |a: String, b: &'static str| {
        log.borrow_mut().push(format!("join:{a}:{b}"));
        format!("{a}/{b}")
    }
}

#[test]
fn unit_null_data_path_returns_none_without_seams() {
    // :123-125 — the `_getChromeUserDataPathIfExists` absent leg: a
    // null data path answers null and the PathUtils seams NEVER run
    // (probe M1).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = get_sidebar_path(None, parent_mock(&log), join_mock(&log));
    assert_eq!(result, None);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_empty_data_path_is_falsy_returns_none() {
    // :124 `if (!dataPath)` — the JS falsy gate: the empty string
    // answers null exactly like undefined does (B359 A8 truthiness
    // precedent; probe M2 — the seams stay unrun).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = get_sidebar_path(Some(""), parent_mock(&log), join_mock(&log));
    assert_eq!(result, None);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_golden_joined_sidebar_path() {
    // Probe M3 golden: "/mock/chrome/data" -> the mock parent
    // "/mock/chrome" joined with the VERBATIM "StorableSidebar.json"
    // (the port-owned constant, never host-supplied).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = get_sidebar_path(
        Some("/mock/chrome/data"),
        parent_mock(&log),
        join_mock(&log),
    );
    assert_eq!(
        result,
        Some("/mock/chrome/StorableSidebar.json".to_string())
    );
}

#[test]
fn unit_seam_args_data_path_and_verbatim_file() {
    // :127 — the nested call: parent receives the data path AS-IS,
    // then join receives the parent result + the VERBATIM
    // "StorableSidebar.json" (probe M4 — the literal rides the port).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = get_sidebar_path(
        Some("/mock/chrome/data"),
        parent_mock(&log),
        join_mock(&log),
    );
    assert_eq!(result.is_some(), true);
    assert_eq!(
        *log.borrow(),
        vec![
            "parent:/mock/chrome/data".to_string(),
            "join:/mock/chrome:StorableSidebar.json".to_string(),
        ]
    );
}

#[test]
fn unit_parent_runs_before_join() {
    // :127 — the call order inside the expression: parent(dataPath)
    // FIRST, then join(parent_result, file) (probe M5).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = get_sidebar_path(Some("/a/b/c"), parent_mock(&log), join_mock(&log));
    assert_eq!(result, Some("/a/b/StorableSidebar.json".to_string()));
    let log = log.borrow();
    assert!(log[0].starts_with("parent:"));
    assert!(log[1].starts_with("join:"));
}

#[test]
fn unit_injectable_seams_custom_result() {
    // The seams are injectable (probe M6): a custom parent answering
    // "X" + a concatenating join produce "XStorableSidebar.json" —
    // the port composes whatever the host supplies.
    let result = get_sidebar_path(
        Some("/any"),
        |_| "X".to_string(),
        |a: String, b: &'static str| format!("{a}{b}"),
    );
    assert_eq!(result, Some("XStorableSidebar.json".to_string()));
}

#[test]
fn unit_deep_path_golden() {
    // Probe M7 golden: "/a/b/c/d" -> parent "/a/b/c" ->
    // "/a/b/c/StorableSidebar.json" (the mock strips the last
    // segment; the result keeps every ancestor intact).
    let log = Rc::new(RefCell::new(Vec::new()));
    let result = get_sidebar_path(Some("/a/b/c/d"), parent_mock(&log), join_mock(&log));
    assert_eq!(result, Some("/a/b/c/StorableSidebar.json".to_string()));
}
