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

fn reference_disable_mod(log: &mut Vec<String>, id: &str) {
    // Independent test reference for the observed contract
    // `async disableMod(modId) { await gZenMods.disableMod(modId);
    // this._triggerBuildUpdateWithoutRebuild(); }` (zen-settings.js:173-177;
    // the member at :162-165 sets the flag true, then triggers the update):
    // one disableMod forwards the id once, then flag-true + update.
    log.push(format!("disable:{id}"));
    log.push("flag_true".to_string());
    log.push("update".to_string());
}

#[test]
fn unit_forwards_then_sets_flag_and_update_in_order() {
    // Observed contract (zen-settings.js:173-177, Q0010): exactly one
    // gZenMods.disableMod(modId), then `_triggerBuildUpdateWithoutRebuild()`
    // — ported as the composition of the already-ported member
    // (zen-settings.js:162-165): flag-true handle + update handle. The
    // gZenMods global is unported — injected FnOnce handles. The log IS
    // the exactly-once witness: the expected sequence appears exactly
    // once, nothing else.
    let log = new_log();
    disable_mod(
        "zen-theme-x",
        disable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["disable:zen-theme-x", "flag_true", "update"]
    );
}

#[test]
fn contract_pinned_literal_true_flag_and_verbatim_id() {
    // Pin the composed member's literal: the flag handle receives exactly
    // `true` (the `_doNotRebuildModsList = true` write of :163, host-side
    // via the handle); the id reaches the disable handle verbatim; the
    // sequence is op -> flag -> update, each exactly once.
    let log = new_log();
    disable_mod(
        "  spaced-id  ",
        disable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["disable:  spaced-id  ", "flag_true", "update"]
    );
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
        disable_mod(
            id,
            disable_handle(&log),
            flag_handle(&log),
            update_handle(&log),
        );
        let mut expected = Vec::new();
        reference_disable_mod(&mut expected, id);
        assert_eq!(log.borrow().as_slice(), expected.as_slice());
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: the unit holds no persistent flag (the
    // `_doNotRebuildModsList` write is host-side through the injected
    // handle); repeated calls each perform op + flag + update exactly
    // once — no memoization, no batching, no carry-over.
    let log = new_log();
    for id in ["a", "b", "a"] {
        disable_mod(
            id,
            disable_handle(&log),
            flag_handle(&log),
            update_handle(&log),
        );
    }
    assert_eq!(
        log.borrow().as_slice(),
        [
            "disable:a",
            "flag_true",
            "update",
            "disable:b",
            "flag_true",
            "update",
            "disable:a",
            "flag_true",
            "update",
        ]
    );
}

#[test]
fn behavioral_consumer_toggle_off_branch_witness() {
    // Independent witness (distinct code path): the marketplace toggle
    // listener (zen-settings.js:398) reads the mod id (:399-402), marks
    // the toggle disabled (:403), and in the toggle-off branch
    // (`!hasAttribute("pressed")`, :405) calls `await this.disableMod(modId)`
    // (:406) BEFORE the l10n attribute set (:408-411) and the
    // configure-button hide (:413-418) — all host-side DOM/l10n steps; the
    // unit sees only the id string.
    let mod_id_from_dom = "disabled-candidate-7"; // stands in for the :399-402 read
    let log = new_log();
    disable_mod(
        mod_id_from_dom,
        disable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["disable:disabled-candidate-7", "flag_true", "update"]
    );
}

#[test]
fn family_pin_sibling_shape_shared_with_enable() {
    // Family pin: disableMod and enableMod share the IDENTICAL shape (op
    // -> flag_true -> update; only the op handle differs), while removeMod
    // triggers directly without the flag step (zen-settings.js:176/:182 vs
    // :170) — the sibling asymmetry is part of the observed contract.
    let log = new_log();
    disable_mod(
        "off",
        disable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    enable_mod(
        "on",
        enable_handle(&log),
        flag_handle(&log),
        update_handle(&log),
    );
    remove_mod("gone", remove_handle(&log), update_handle(&log));
    // remove added one update but NO flag event (its signature has no flag
    // handle at all).
    assert_eq!(
        log.borrow().as_slice(),
        [
            "disable:off",
            "flag_true",
            "update",
            "enable:on",
            "flag_true",
            "update",
            "remove:gone",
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
        disable_mod(
            payload,
            disable_handle(&log),
            flag_handle(&log),
            update_handle(&log),
        );
        let expected_disable = format!("disable:{payload}");
        assert_eq!(
            log.borrow().as_slice(),
            [expected_disable.as_str(), "flag_true", "update"]
        );
    }
}
