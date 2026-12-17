// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `log(message)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:97` (Q2990 — size 6): the
// _canLog flag guard + VERBATIM prefix + template interpolation.
// Citation: ZenPinnedTabManager.mjs:97 — the queue row Q2990 (own
// line, exact, no range). Pins from probe b198_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::pinned_tab_manager::log;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guard+prefix model.
fn ref_log(can_log: bool, message: &str, emitted: &mut Option<String>) {
    // JS: if (this._canLog) { console.log(`[ZenPinnedTabManager] ${message}`); }
    if can_log {
        *emitted = Some(format!("[ZenPinnedTabManager] {message}"));
    }
}

#[test]
fn unit_guard_off_silence() {
    // P1: _canLog false — the emit seam NEVER runs (silence).
    let emitted = RefCell::new(None::<String>);
    log(false, "hello", |m| *emitted.borrow_mut() = Some(m));
    assert_eq!(*emitted.borrow(), None::<String>);
}

#[test]
fn unit_guard_on_prefix_verbatim() {
    // P1: _canLog true — the VERBATIM prefix
    // "[ZenPinnedTabManager] " (trailing space before the
    // interpolation) + the message.
    let emitted = RefCell::new(None::<String>);
    log(true, "hello", |m| *emitted.borrow_mut() = Some(m));
    assert_eq!(
        *emitted.borrow(),
        Some("[ZenPinnedTabManager] hello".to_string())
    );
}

#[test]
fn unit_empty_message_prefix_only() {
    // P1: the empty message — the prefix alone (trailing space
    // kept; the template interpolates nothing).
    let emitted = RefCell::new(None::<String>);
    log(true, "", |m| *emitted.borrow_mut() = Some(m));
    assert_eq!(
        *emitted.borrow(),
        Some("[ZenPinnedTabManager] ".to_string())
    );
}

#[test]
fn unit_interpolation_spaces_and_unicode() {
    // P1: the message content flows UNCHANGED (spaces, unicode —
    // the template does not transform it).
    for msg in ["a b", "тест", "x\ny", "  leading", "trailing  "] {
        let emitted = RefCell::new(None::<String>);
        log(true, msg, |m| *emitted.borrow_mut() = Some(m));
        assert_eq!(
            *emitted.borrow(),
            Some(format!("[ZenPinnedTabManager] {msg}")),
            "msg={msg:?}"
        );
    }
}

#[test]
fn unit_emit_called_exactly_once_when_on() {
    // One call in — one emit out (guard on); zero when off.
    let calls = std::cell::Cell::new(0);
    log(true, "m", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    log(false, "m", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1); // unchanged — the guard held
}

#[test]
fn family_pair_window_sync_log_shape() {
    // Family pin (B195 — zen_window_sync::log Q2099): the same
    // guard+prefix+interpolation SHAPE across the codebase — but
    // the prefixes are DISTINCT literals (per-module): the B195 log
    // uses "ZenWindowSync:" (no brackets, trailing colon, spread
    // args joined); the Q2990 prefix uses brackets + a trailing
    // space. Witnessed by the two ports coexisting with different
    // VERBATIM strings.
    let out_sync = RefCell::new(None::<String>);
    rewritten_rust::zen::sessionstore::zen_window_sync::log(true, &["x"], |v| {
        *out_sync.borrow_mut() = Some(v.join("|"))
    });
    let sync_val = out_sync.borrow().clone();
    // the B195 shape: prefix "ZenWindowSync:" + spread args:
    assert_eq!(sync_val, Some("ZenWindowSync:|x".to_string()));
    // the Q2990 prefix uses brackets + a trailing space:
    let out_pinned = RefCell::new(None::<String>);
    log(true, "x", |m| *out_pinned.borrow_mut() = Some(m));
    let pinned_val = out_pinned.borrow().clone();
    assert_eq!(pinned_val, Some("[ZenPinnedTabManager] x".to_string()));
    assert_ne!(sync_val, pinned_val);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (guard, message) shape matches the
    // independent reference — stable answers, no drift. NOTE: the
    // reference and the port get SEPARATE sinks (the B197 lesson:
    // a shared counter would double).
    for i in 0..1000 {
        let can_log = i % 2 == 0;
        let msg = format!("m{i}");
        let mut expect = None;
        ref_log(can_log, &msg, &mut expect);
        let actual = RefCell::new(None::<String>);
        log(can_log, &msg, |m| *actual.borrow_mut() = Some(m));
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}
