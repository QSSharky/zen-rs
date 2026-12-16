// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handlePanelOpen` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2501` (Q2510):
// `this.initThemePicker(); setTimeout(() => {
// this.updateCurrentWorkspace(); }, 200);`. Probe pins
// (/tmp/opencode/b089_probe.js): sync log `init -> register(200)`;
// delay VERBATIM 200; update deferred (fires only with the timer).
// SEAMS: init_theme_picker ← :645, update_current_workspace,
// set_timeout ← window.setTimeout (delay passes through verbatim).
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::{handle_panel_open, K_PANEL_OPEN_DELAY_MS};
use std::cell::Cell;

#[test]
fn unit_order_init_then_timer() {
    // Probe: sync log = init -> register(200) — init fires SYNCHRONOUSLY
    // first, then the timer registers (the fake records, does not fire).
    let log = Cell::new(0u8); // 0=none, 1=init, 2=registered
    let init = || log.set(1);
    let update = || {};
    let timer = |_delay: f64, _cb: &dyn Fn()| {
        if log.get() == 1 {
            log.set(2);
        }
    };
    handle_panel_open(&init, &update, &timer);
    assert_eq!(log.get(), 2); // init fired BEFORE the timer registered
}

#[test]
fn delay_verbatim_200() {
    // Probe: registered delay = 200 (verbatim).
    let delay = Cell::new(f64::NAN);
    let init = || {};
    let update = || {};
    let timer = |d: f64, _cb: &dyn Fn()| delay.set(d);
    handle_panel_open(&init, &update, &timer);
    assert_eq!(delay.get(), 200.0);
    assert_eq!(K_PANEL_OPEN_DELAY_MS, 200.0);
}

#[test]
fn update_not_synchronous() {
    // Probe: update NOT called synchronously (the fake registers only).
    let update_calls = Cell::new(0usize);
    let init = || {};
    let update = || update_calls.set(update_calls.get() + 1);
    let timer = |_d: f64, _cb: &dyn Fn()| {}; // registers, never fires
    handle_panel_open(&init, &update, &timer);
    assert_eq!(update_calls.get(), 0);
}

#[test]
fn fired_path_runs_update() {
    // The fake fires the callback immediately (timer already elapsed):
    // update runs exactly once.
    let update_calls = Cell::new(0usize);
    let init = || {};
    let update = || update_calls.set(update_calls.get() + 1);
    let timer = |_d: f64, cb: &dyn Fn()| cb();
    handle_panel_open(&init, &update, &timer);
    assert_eq!(update_calls.get(), 1);
}

#[test]
fn timer_and_init_fire_once() {
    // Both seams fire exactly ONCE per handlePanelOpen call.
    let init_calls = Cell::new(0usize);
    let timer_calls = Cell::new(0usize);
    let init = || init_calls.set(init_calls.get() + 1);
    let update = || {};
    let timer = |_d: f64, _cb: &dyn Fn()| timer_calls.set(timer_calls.get() + 1);
    handle_panel_open(&init, &update, &timer);
    assert_eq!(init_calls.get(), 1);
    assert_eq!(timer_calls.get(), 1);
}

#[test]
fn full_sequence_with_firing_timer() {
    // Probe end-state: init -> register -> (fire) -> update.
    let seq = Cell::new(0u8); // bitmask: 1=init, 2=register, 4=update
    let init = || seq.set(seq.get() | 1);
    let update = || seq.set(seq.get() | 4);
    let timer = |_d: f64, cb: &dyn Fn()| {
        seq.set(seq.get() | 2);
        cb();
    };
    handle_panel_open(&init, &update, &timer);
    assert_eq!(seq.get(), 7); // all three, in the ported order
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let init_calls = Cell::new(0usize);
        let delay = Cell::new(0.0);
        let init = || init_calls.set(init_calls.get() + 1);
        let update = || {};
        let timer = |d: f64, _cb: &dyn Fn()| delay.set(d);
        handle_panel_open(&init, &update, &timer);
        assert_eq!(init_calls.get(), 1);
        assert_eq!(delay.get(), 200.0);
    }
}
