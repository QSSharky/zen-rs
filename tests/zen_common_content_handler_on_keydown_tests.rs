// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_keydown()` —
// `src/zen/common/actors/ZenContentHandlerChild.sys.mjs:188-197` (Q0706).
// Pins from probe b408_probe.js (K1-K8 — Node v24 host-language
// reimplementation; NOT original-code runs). The queue `dom=yes` flag lies
// systematically — body triage: the only DOM read is the
// `activeElement !== body` IDENTITY comparison, host-side per the B303
// precedent (`hasFocused` rides in as a fact).
use rewritten_rust::zen::common::{on_keydown, CloseGlancePayload};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Record {
    msg: &'static str,
    payload: CloseGlancePayload,
}

/// Run the handler with a private recorder; return the dispatch log.
fn run(default_prevented: bool, key: &str, has_focused: bool) -> Vec<Record> {
    let mut log: Vec<Record> = Vec::new();
    on_keydown(default_prevented, key, has_focused, |m, p| {
        log.push(Record { msg: m, payload: p });
    });
    log
}

// K1: Escape + not-defaultPrevented -> dispatch.
#[test]
fn unit_escape_dispatches() {
    let log = run(false, "Escape", true);
    assert_eq!(log.len(), 1);
}

// K2: defaultPrevented -> ZERO dispatches.
#[test]
fn unit_default_prevented_no_dispatch() {
    let log = run(true, "Escape", true);
    assert_eq!(log.len(), 0);
}

// K3: a different key -> ZERO dispatches.
#[test]
fn unit_other_key_no_dispatch() {
    let log = run(false, "Enter", true);
    assert_eq!(log.len(), 0);
}

// K4: the key equality is STRICT (case-sensitive) — "escape"/"ESCAPE" do
// not fire.
#[test]
fn unit_case_strict() {
    assert_eq!(run(false, "escape", true).len(), 0);
    assert_eq!(run(false, "ESCAPE", true).len(), 0);
    assert_eq!(run(false, "", true).len(), 0);
}

// K5: hasFocused rides VERBATIM (true).
#[test]
fn unit_has_focused_true() {
    let log = run(false, "Escape", true);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.has_focused, true);
}

// K6: hasFocused rides VERBATIM (false).
#[test]
fn unit_has_focused_false() {
    let log = run(false, "Escape", false);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].payload.has_focused, false);
}

// K7: the message name rides VERBATIM.
#[test]
fn unit_message_verbatim() {
    let log = run(false, "Escape", true);
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].msg, "ZenContentHandler:CloseGlance");
}

// K8: exactly one dispatch; the payload carries the single hasFocused key.
#[test]
fn unit_single_dispatch_single_key() {
    let log = run(false, "Escape", false);
    assert_eq!(log.len(), 1);
    // CloseGlancePayload has exactly one field (compile-time shape).
    assert_eq!(log[0].payload, CloseGlancePayload { has_focused: false });
}
