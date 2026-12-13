// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::{disable_mod, enable_mod, remove_mod};

type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn remove_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |id: &str| l.borrow_mut().push(format!("remove:{id}"))
}

fn disable_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |id: &str| l.borrow_mut().push(format!("disable:{id}"))
}

fn enable_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |id: &str| l.borrow_mut().push(format!("enable:{id}"))
}

fn flag_handle(log: &Log) -> impl FnMut(bool) {
    let l = log.clone();
    move |b: bool| {
        assert!(b); // the composed member's literal is true
        l.borrow_mut().push("flag_true".to_string())
    }
}

fn update_handle(log: &Log) -> impl FnMut() {
    let l = log.clone();
    move || l.borrow_mut().push("update".to_string())
}

fn reference_remove_mod(log: &mut Vec<String>, id: &str) {
    // Independent test reference for the observed contract
    // `async removeMod(modId) { await gZenMods.removeMod(modId);
    // gZenMods.triggerModsUpdate(); }` (zen-settings.js:167-171):
    // one removeMod forwards the id once, then triggers the update once.
    log.push(format!("remove:{id}"));
    log.push("update".to_string());
}

#[test]
fn unit_forwards_mod_id_then_update_exactly_once() {
    // Observed contract (zen-settings.js:167-171, Q0009): exactly one
    // gZenMods.removeMod(modId) followed by exactly one
    // gZenMods.triggerModsUpdate(); the gZenMods global is unported —
    // both calls are injected FnOnce handles (observe precedent, same
    // carrier file). The log IS the exactly-once witness: the expected
    // sequence appears exactly once, nothing else.
    let log = new_log();
    remove_mod("zen-theme-x", remove_handle(&log), update_handle(&log));
    assert_eq!(log.borrow().as_slice(), ["remove:zen-theme-x", "update"]);
}

#[test]
fn contract_pinned_sequence_and_verbatim_id() {
    // Pin the sequence shape: remove handle FIRST, update handle SECOND,
    // each exactly once; the id reaches the remove handle verbatim (no
    // trimming, no wrapping). The original has no rebuild-flag step here —
    // removeMod triggers the update directly (asymmetry vs the disable/
    // enable siblings, pinned in the family test).
    let log = new_log();
    remove_mod("  spaced-id  ", remove_handle(&log), update_handle(&log));
    assert_eq!(log.borrow().as_slice(), ["remove:  spaced-id  ", "update"]);
}

#[test]
fn edge_case_id_domain_vs_independent_reference() {
    // Witness domain for mod_id (empty/ASCII/unicode/emoji/long/control/
    // traversal): the unit forwards every id verbatim; the independent
    // reference model re-derives the expected log per call.
    let long_id = "x".repeat(1000);
    let ids = [
        "",
        "a",
        "zen-theme-1",
        "мод-юникод-тест",
        "🦀emoji-id",
        long_id.as_str(),
        "line\nbreak",
        "tab\there",
        "../traversal/id",
    ];
    for id in ids {
        let log = new_log();
        remove_mod(id, remove_handle(&log), update_handle(&log));
        let mut expected = Vec::new();
        reference_remove_mod(&mut expected, id);
        assert_eq!(log.borrow().as_slice(), expected.as_slice());
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: repeated calls (including the same id twice) each
    // perform exactly one remove + one update — no memoization, no
    // batching, no dedup, no carry-over between calls.
    let log = new_log();
    for id in ["a", "b", "a"] {
        remove_mod(id, remove_handle(&log), update_handle(&log));
    }
    assert_eq!(
        log.borrow().as_slice(),
        ["remove:a", "update", "remove:b", "update", "remove:a", "update"]
    );
}

#[test]
fn behavioral_consumer_uninstall_button_witness() {
    // Independent witness (distinct code path): the uninstall-button
    // consumer (zen-settings.js:458) reads the `zen-mod-id` attribute of
    // the clicked item and calls `await this.removeMod(id)` — the DOM read
    // and the button state are host-side; the unit sees only the id string
    // and forwards it verbatim into the remove handle.
    let attribute_value = "installed-mod-42"; // stands in for getAttribute("zen-mod-id")
    let log = new_log();
    remove_mod(attribute_value, remove_handle(&log), update_handle(&log));
    assert_eq!(
        log.borrow().as_slice(),
        ["remove:installed-mod-42", "update"]
    );
}

#[test]
fn family_pin_trigger_asymmetry_vs_siblings() {
    // Family pin: removeMod triggers the update DIRECTLY (no rebuild-flag
    // handle in its signature), while the disable/enable siblings route
    // through `_triggerBuildUpdateWithoutRebuild` (set-flag + update) —
    // the original asymmetry (zen-settings.js:170 vs :176/:182).
    let log = new_log();
    remove_mod("x", remove_handle(&log), update_handle(&log));
    disable_mod(
        "y",
        disable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    enable_mod(
        "z",
        enable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "remove:x",
            "update",
            "disable:y",
            "flag_true",
            "update",
            "enable:z",
            "flag_true",
            "update",
        ]
    );
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial ids are DATA forwarded verbatim — the unit
    // performs no parsing, escaping, normalization or interpolation; no
    // DOM, no FFI, no string interpretation, no panic on any input.
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
        "\" OR 1=1 --",
        "../../etc/passwd",
        "\u{0}nul\u{0}",
        "\u{200B}zwsp",
    ];
    for payload in payloads {
        let log = new_log();
        remove_mod(payload, remove_handle(&log), update_handle(&log));
        let expected_remove = format!("remove:{payload}");
        assert_eq!(
            log.borrow().as_slice(),
            [expected_remove.as_str(), "update"]
        );
    }
}
