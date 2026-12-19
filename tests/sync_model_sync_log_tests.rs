// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `syncLog(message, ...args)` —
// `src/zen/sync/ZenSpacesSyncModel.sys.mjs:38` (Q2941 — size 6):
// the lazy.syncDebug gate + the VERBATIM «ZenSpacesSync: » template
// prefix. Citation: ZenSpacesSyncModel.sys.mjs:38 — the queue row
// Q2941 (own line, exact, no range). Pins from probe b333_probe.js
// L1-L5 (Node host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::sync::model::sync_log;

// L1: debug true → the log seam fires ONCE with the VERBATIM prefix.
#[test]
fn sync_log_debug_on_prefix() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(true, "hello", |msg| calls.push(msg));
    assert_eq!(calls, vec!["ZenSpacesSync: hello".to_string()]);
}

// L2: debug false → the seam NEVER fires (the gate short-circuits).
#[test]
fn sync_log_debug_off_silent() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(false, "hello", |msg| calls.push(msg));
    assert!(calls.is_empty());
}

// L3: the empty message keeps the trailing space (VERBATIM prefix).
#[test]
fn sync_log_empty_message_trailing_space() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(true, "", |msg| calls.push(msg));
    assert_eq!(calls, vec!["ZenSpacesSync: ".to_string()]);
}

// L4: the message rides VERBATIM (the rest-args are host-side).
#[test]
fn sync_log_message_verbatim() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(true, "record written (3 items)", |msg| calls.push(msg));
    assert_eq!(
        calls,
        vec!["ZenSpacesSync: record written (3 items)".to_string()]
    );
}

// L5: unicode rides untouched (the template literal has no transform).
#[test]
fn sync_log_unicode_kept() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(true, "привет мир", |msg| calls.push(msg));
    assert_eq!(calls, vec!["ZenSpacesSync: привет мир".to_string()]);
}

// L6: format-special characters pass through (the format! placeholder
// consumes only the message; braces/quotes are literal payload).
#[test]
fn sync_log_special_chars_literal() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(true, "{a} \"quoted\" %{}", |msg| calls.push(msg));
    assert_eq!(calls, vec!["ZenSpacesSync: {a} \"quoted\" %{}".to_string()]);
}

// L7: the seam fires EXACTLY ONCE per gated call (no double log).
#[test]
fn sync_log_seam_once() {
    let mut calls: Vec<String> = Vec::new();
    sync_log(true, "m", |msg| calls.push(msg));
    sync_log(true, "m2", |msg| calls.push(msg));
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0], "ZenSpacesSync: m");
    assert_eq!(calls[1], "ZenSpacesSync: m2");
}
