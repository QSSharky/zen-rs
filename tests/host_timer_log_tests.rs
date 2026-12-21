// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the timer group 6 adapter
// (src/host/timer_log.rs): the timer registration log. The
// adapter SERVES the registration/cancel observables as the seams
// the ports take (the shapes VERIFIED at the call sites — the
// INTEGRATION-6 lesson; the semantics read from the JS mirrors);
// these tests witness the wiring: adapter -> DONE port ->
// recorded/expected observable. Witness pins: the set_timeout /
// set_timeout_close / typed shapes MERGE (the SAME JS setTimeout
// method); the cancel shapes carry DIFFERENT semantics (window
// host-captured vs window-riding Q0644 asymmetry, the raf id
// NULL-ALLOWED — probe T5); the u64 delay coerces through the JS
// number domain (the String() coercion precedent); the handles
// ride the log-owned monotonic counter (the clock-family id-
// domain convention); the END-TO-ENDs: schedule_close (the
// CLOSE_DELAY_MS 200 literal rides the PORT — widget.rs:28) and
// schedule_hide (the store-side witness — the port keeps the
// timeouts map; the clear leg runs FIRST — JS :101-102).

use rewritten_rust::host::timer_log::{TimerAction, TimerLog};
use rewritten_rust::zen::common::{
    schedule_hide, TimerHandle, ToastHideCallback, ToastTimeoutStore,
};
use rewritten_rust::zen::library::schedule_close;
use std::cell::RefCell;

#[test]
fn raf_plain_and_timestamped() {
    // The TWO rAF argument domains: the PLAIN shape (folders_ops.rs
    // :87 — fire-and-forget, the callback body stays host-side)
    // and the TIMESTAMP shape (zap_dissolve.rs:599 — the seam
    // RETURNS the handle). BOTH consume the log-owned counter (the
    // plain shape ignores the return — the id domain still
    // continues).
    let log = TimerLog::new();
    log.request_animation_frame_seam()(Box::new(|| {}));
    let handle = log.request_animation_frame_ts_seam()(Box::new(|_t| {}));
    assert_eq!(handle, 1, "the ts shape RETURNS the handle");
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::RequestAnimationFrame {
                takes_timestamp: false,
                handle: 0,
            },
            TimerAction::RequestAnimationFrame {
                takes_timestamp: true,
                handle: 1,
            },
        ],
        "the plain + timestamp legs"
    );
}

#[test]
fn cancel_two_shapes() {
    // The ONE-arg shape (the window HOST-CAPTURED — zap_dissolve.rs
    // :681/:723) and the TWO-arg shape (the window RIDES — the
    // Q0644 asymmetry; the raf id rides AS-IS, NULL ALLOWED —
    // probe T5).
    let log = TimerLog::new();
    log.cancel_animation_frame_seam()(5);
    log.cancel_animation_frame_on_window_seam()(9, Some(3));
    log.cancel_animation_frame_on_window_seam()(9, None);
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::CancelAnimationFrame { handle: 5 },
            TimerAction::CancelAnimationFrameOnWindow {
                window: 9,
                raf_id: Some(3),
            },
            TimerAction::CancelAnimationFrameOnWindow {
                window: 9,
                raf_id: None,
            },
        ],
        "the null-allowed raf_id rides (probe T5)"
    );
}

#[test]
fn set_timeout_delay_coercion() {
    // The JS number domain: the u64 delay-only shape (widget.rs:417
    // — CLOSE_DELAY_MS 200) coerces to f64 (the String()
    // coercion precedent); the f64 delay rides VERBATIM.
    let log = TimerLog::new();
    log.set_timeout_delay_seam()(200);
    log.set_timeout_seam()(Box::new(|| {}), 12.5);
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::SetTimeout { delay: 200.0 },
            TimerAction::SetTimeout { delay: 12.5 },
        ],
        "the u64->f64 coercion + the verbatim f64"
    );
}

#[test]
fn set_timeout_boxed_and_close_merge() {
    // The set_timeout (boxed + f64 — share_dialog_lifecycle.rs:851)
    // and set_timeout_close (win.setTimeout — :862) legs log the
    // SAME SetTimeout action — the SAME JS method (the console
    // merge precedent).
    let log = TimerLog::new();
    log.set_timeout_seam()(Box::new(|| {}), 30.0);
    log.set_timeout_close_seam()(Box::new(|| {}), 250.0);
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::SetTimeout { delay: 30.0 },
            TimerAction::SetTimeout { delay: 250.0 },
        ],
        "the same JS method — the SAME action"
    );
}

#[test]
fn clear_targets() {
    // The THREE clear legs: the NO-ARG (the timer host-captured —
    // widget.rs:417), the HANDLE (download_animation.rs:121), the
    // TYPED marker (toast_manager.rs:146 — the ClearTypedTimer
    // action, the marker carries NO id).
    let log = TimerLog::new();
    log.clear_timeout_seam()();
    log.clear_timeout_handle_seam()(7);
    log.clear_timeout_typed_seam()(TimerHandle);
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::ClearTimeout { handle: None },
            TimerAction::ClearTimeout { handle: Some(7) },
            TimerAction::ClearTypedTimer,
        ],
        "the three clear targets"
    );
}

#[test]
fn typed_marker_round_trip() {
    // The TYPED toast legs (toast_manager.rs:84/:146): the set
    // seam RETURNS the opaque marker (the port keeps the map);
    // the clear seam accepts it — the marker rides pub
    // host-constructible (the library.rs port-type import
    // precedent).
    let log = TimerLog::new();
    let handle = log.set_timeout_typed_seam()(ToastHideCallback, 250.0);
    assert_eq!(handle, TimerHandle, "the marker round-trips");
    log.clear_timeout_typed_seam()(handle);
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::SetTimeout { delay: 250.0 },
            TimerAction::ClearTypedTimer,
        ],
        "the typed set + clear legs"
    );
}

#[test]
fn handle_ids_are_monotonic() {
    // The log-owned counter (the clock-family id-domain convention
    // — canceled ids never reused): the handles continue 0, 1, 2
    // across the rAF legs; the cancel references the returned id.
    let log = TimerLog::new();
    let ts = log.request_animation_frame_ts_seam();
    let h0 = ts(Box::new(|_t| {}));
    let h1 = ts(Box::new(|_t| {}));
    log.cancel_animation_frame_seam()(h1);
    let h2 = ts(Box::new(|_t| {}));
    assert_eq!((h0, h1, h2), (0, 1, 2), "the monotonic domain");
    assert_eq!(log.actions().len(), 4, "3 rAF + 1 cancel");
}

#[test]
fn order_is_the_observable() {
    // The call ORDER across the methods (the layer-4 report
    // compares the sequence).
    let log = TimerLog::new();
    log.request_animation_frame_seam()(Box::new(|| {}));
    log.set_timeout_seam()(Box::new(|| {}), 10.0);
    log.cancel_animation_frame_seam()(0);
    log.clear_timeout_seam()();
    assert!(matches!(
        log.actions().as_slice(),
        [
            TimerAction::RequestAnimationFrame { .. },
            TimerAction::SetTimeout { .. },
            TimerAction::CancelAnimationFrame { .. },
            TimerAction::ClearTimeout { .. },
        ]
    ));
}

#[test]
fn schedule_close_end_to_end() {
    // The END-TO-END composition (library/widget.rs:417 —
    // schedule_close): the clear leg runs FIRST (the previous
    // timer cancelled before re-scheduling — the JS order), then
    // the set leg with the CLOSE_DELAY_MS 200 literal RIDING THE
    // PORT (widget.rs:28 — the VERBATIM constant domain).
    let log = TimerLog::new();
    schedule_close(log.clear_timeout_seam(), log.set_timeout_delay_seam());
    assert_eq!(
        log.actions(),
        vec![
            TimerAction::ClearTimeout { handle: None },
            TimerAction::SetTimeout { delay: 200.0 },
        ],
        "the clear-then-set order + the VERBATIM 200 (CLOSE_DELAY_MS)"
    );
}

#[test]
fn schedule_hide_end_to_end() {
    // The END-TO-END composition (common/toast_manager.rs:78 —
    // schedule_hide, Q0782): the clear_timer leg runs FIRST
    // (JS :101-102 — the previous timer cancelled before
    // re-scheduling); the typed set seam RETURNS the marker; the
    // STORE-side witness — the port keeps the timeouts map
    // (the marker lands under the message id — the port-owned
    // state, the B367 precedent).
    let mut store = ToastTimeoutStore::new();
    let cleared = RefCell::new(Vec::<String>::new());
    let log = TimerLog::new();
    schedule_hide(
        &mut store,
        "m1",
        ToastHideCallback,
        250.0,
        |message_id| cleared.borrow_mut().push(message_id.to_owned()),
        log.set_timeout_typed_seam(),
    );
    assert_eq!(
        store.timeouts.get("m1"),
        Some(&TimerHandle),
        "the store-side witness — the port keeps the map"
    );
    assert_eq!(
        *cleared.borrow(),
        vec!["m1".to_owned()],
        "the clear leg runs FIRST (JS :101-102)"
    );
    assert_eq!(
        log.actions(),
        vec![TimerAction::SetTimeout { delay: 250.0 }],
        "the typed set — the delay VERBATIM"
    );
}

#[test]
fn clear_resets_log_and_counter() {
    // The reset leg: the actions AND the handle counter (the next
    // run starts empty — the fresh-run semantics; the counter
    // restarts at zero like the fresh clock).
    let log = TimerLog::new();
    log.request_animation_frame_ts_seam()(Box::new(|_t| {}));
    log.set_timeout_seam()(Box::new(|| {}), 10.0);
    log.clear();
    assert!(log.actions().is_empty(), "the log reset");
    let handle = log.request_animation_frame_ts_seam()(Box::new(|_t| {}));
    assert_eq!(handle, 0, "the counter restarts at zero");
}
