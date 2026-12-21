// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Integration phase LAYER 3, DOM GROUP 6 — the TIMER registration
//! log adapter (INTEGRATION-15). The timer legs ride the ports as
//! `impl Fn` seams (the census class — INTEGRATION.md §4); this
//! group serves the registration/cancel OBSERVABLES with the
//! shapes VERIFIED at the port call sites (the INTEGRATION-6
//! lesson — the seam shape rides the PORT) and the semantics read
//! from the JS mirrors.
//!
//! The relationship to the clock family (family 1 — `clock.rs` /
//! `clock_handle.rs`): the clock IS the deterministic fire engine
//! (VirtualClock — the fire order, the advance, the self-
//! reschedule); THIS group is the registration/cancel LOG — the
//! layer-4 oracle trace records the `requestAnimationFrame` /
//! `setTimeout` / `cancelAnimationFrame` / `clearTimeout` CALL
//! SEQUENCE (the schedule facts), and the callbacks themselves
//! stay host-side (the `Box<dyn FnOnce()>` closures ride the
//! PORT; the log records the registration fact, NOT the closure
//! body — the firing belongs to the clock family / the layer-4
//! harness wiring).
//!
//! The JS methods MERGE by method (the console precedent — the
//! port NAMES differ, the JS method is the SAME): `set_timeout`
//! (delay-only `u64` — manager_lifecycle.rs:1562, widget.rs:417 —
//! the JS number domain coerces `u64` to `f64`, the String()
//! coercion precedent), `set_timeout` (boxed + `f64` —
//! share_dialog_lifecycle.rs:851 — the computed delay rides),
//! `set_timeout_close` (win.setTimeout — share_dialog_lifecycle.rs
//! :862 — the SAME setTimeout method) and the TYPED
//! `set_timeout(ToastHideCallback, f64) -> TimerHandle`
//! (toast_manager.rs:84 — the opaque unit markers are pub and
//! HOST-CONSTRUCTIBLE — the library.rs port-type import
//! precedent) ALL log the SAME `SetTimeout` action. The delays
//! ride VERBATIM (the literals — CLOSE_DELAY_MS 200 (widget.rs:28
//! — PORT-OWNED), SUCCESS_CLOSE_MS — ride the PORT).
//!
//! The rAF shapes (TWO argument domains): the PLAIN
//! `request_animation_frame(Box<dyn FnOnce() + 'static>)` —
//! fire-and-forget (folders_ops.rs:87/:380 — the JS
//! `requestAnimationFrame(() => this.flushCollapsedRelayout())`;
//! boosts/share_dialog_lifecycle.rs:166, boosts/zap_dissolve.rs
//! :377) and the TIMESTAMP shape
//! `request_animation_frame(Box<dyn FnOnce(f64) + 'static>) -> u64`
//! — the callback takes the frame timestamp and the seam RETURNS
//! the raf handle (boosts/zap_dissolve.rs:599/:1214 — the
//! animation loop). The handles ride the LOG-OWNED monotonic
//! counter (the clock-family id-domain precedent — canceled ids
//! never reused; `clear()` resets BOTH fields — the fresh-run
//! semantics).
//!
//! The cancel shapes (TWO — the DIFFERENT semantics): the ONE-arg
//! `cancel_animation_frame(u64)` — the raf id rides, the WINDOW
//! is host-captured (boosts/zap_dissolve.rs:681/:723 — the JS
//! truthiness guard SKIPS both legs); the TWO-arg
//! `cancel_animation_frame(u64, Option<u64>)` — the window handle
//! RIDES as the first parameter (the Q0644 T-vs-R asymmetry —
//! window HOST-SIDE closed) and the raf id rides AS-IS, NULL
//! ALLOWED (boosts/zap_dissolve.rs:772/:817 — probes T4/T5).
//!
//! The clear shapes (THREE targets): the NO-ARG
//! `clear_timeout()` — the timer is host-captured (widget.rs:417
//! — the JS `clearTimeout(this.#closeTimer)`, library/sections/
//! spaces.rs:69); the HANDLE `clear_timeout(u64)` (downloads/
//! download_animation.rs:121, folders/folders_ops.rs:54,
//! drag_and_drop/zen_drag_and_drop.rs:224); the TYPED
//! `clear_timeout(TimerHandle)` — the opaque marker (common/
//! toast_manager.rs:146/:181 — the marker carries NO id: the
//! `ClearTypedTimer` action). The GENERIC
//! `clear_timeout: impl Fn(&T) + 'static` (mods/marketplace.rs:126
//! — the type parameter rides) is the TYPED domain (the same
//! class as the generic-error shapes) — RECORDED, not served.
//!
//! The `+ 'static` seam constraints (share_dialog_lifecycle.rs:736
//! set_timeout_close — the port requires the seam OWNED) are the
//! HOST-WIRING territory (the Rc-collector precedent — the
//! INTEGRATION-12 end-to-end): the adapter serves the BORROWED
//! seams; the owned wiring decides the log ownership.
//!
//! The STYLE: ONE RefCell bundle (TimerState — the actions log +
//! the handle counter; the INTEGRATION-9 judo — two fields, one
//! bundle; the borrows are SEQUENTIAL — no nested-borrow path).

use std::cell::RefCell;

use crate::zen::common::toast_manager::{TimerHandle, ToastHideCallback};

/// One recorded timer call (the sequence IS the observable — the
/// layer-4 equivalence report compares it against the oracle
/// trace: the METHOD + the args VERBATIM in call order — the
/// delay literals ride the PORT; the callbacks stay host-side).
/// NOTE: PartialEq ONLY (the f64 delay domain — f64 is NOT Eq,
/// the NaN domain; the float-dust precedent — the tests pin the
/// RUST values).
#[derive(Debug, Clone, PartialEq)]
pub enum TimerAction {
    /// The `requestAnimationFrame(cb)` leg — the PLAIN shape logs
    /// `takes_timestamp: false`, the TIMESTAMP shape (the
    /// callback takes the frame `f64`) logs `true`; the handle
    /// rides the log-owned monotonic counter BOTH ways (the
    /// plain shape ignores the return — the id domain still
    /// continues).
    RequestAnimationFrame { takes_timestamp: bool, handle: u64 },
    /// The ONE-arg `cancelAnimationFrame(rafId)` leg — the window
    /// is host-captured (invisible to the log).
    CancelAnimationFrame { handle: u64 },
    /// The TWO-arg `window.cancelAnimationFrame(rafId)` leg — the
    /// window handle RIDES (the Q0644 asymmetry) and the raf id
    /// rides AS-IS, NULL ALLOWED (probes T4/T5).
    CancelAnimationFrameOnWindow { window: u64, raf_id: Option<u64> },
    /// The `setTimeout(cb, delay)` leg — the set_timeout /
    /// set_timeout_close / typed shapes MERGE (the SAME JS
    /// method); the delay rides VERBATIM in the JS number domain
    /// (the `u64` delay-only shape coerces — the String()
    /// coercion precedent).
    SetTimeout { delay: f64 },
    /// The `clearTimeout(id)` leg — the NO-arg shape (the timer
    /// host-captured) logs `handle: None`; the HANDLE shape
    /// logs `Some(id)`.
    ClearTimeout { handle: Option<u64> },
    /// The TYPED `clearTimeout(timer)` leg (toast_manager — the
    /// opaque `TimerHandle` marker carries NO id).
    ClearTypedTimer,
}

/// The bundled timer state (the actions log + the handle counter
/// — the INTEGRATION-9 bundle judo; every value type is Debug).
#[derive(Debug, Default)]
struct TimerState {
    actions: Vec<TimerAction>,
    next_handle: u64,
}

/// The timer-registration ambient log (the RefCell bundle — every
/// seam closure stays `Fn` (the seam types) while recording; the
/// ElementLog/ConsoleLog precedent; the handle counter continues
/// the clock-family id-domain convention).
#[derive(Debug, Default)]
pub struct TimerLog {
    state: RefCell<TimerState>,
}

impl TimerLog {
    /// An empty log (the counter starts at zero — the fresh-run
    /// semantics).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The `request_animation_frame` seam — the PLAIN shape
    /// (`impl FnOnce(Box<dyn FnOnce() + 'static>)`;
    /// folders/folders_ops.rs:87/:380 — fire-and-forget; the
    /// callback body stays host-side, the log records the
    /// registration fact).
    #[must_use = "the seam closure"]
    pub fn request_animation_frame_seam(&self) -> impl Fn(Box<dyn FnOnce() + 'static>) + '_ {
        |_cb| {
            let handle = self.next_handle();
            self.push_action(TimerAction::RequestAnimationFrame {
                takes_timestamp: false,
                handle,
            });
        }
    }

    /// The `request_animation_frame` seam — the TIMESTAMP shape
    /// (`impl FnOnce(Box<dyn FnOnce(f64) + 'static>) -> u64`;
    /// boosts/zap_dissolve.rs:599/:1214 — the animation loop):
    /// the seam RETURNS the log-owned handle.
    #[must_use = "the seam closure"]
    pub fn request_animation_frame_ts_seam(
        &self,
    ) -> impl Fn(Box<dyn FnOnce(f64) + 'static>) -> u64 + '_ {
        |_cb| {
            let handle = self.next_handle();
            self.push_action(TimerAction::RequestAnimationFrame {
                takes_timestamp: true,
                handle,
            });
            handle
        }
    }

    /// The `cancel_animation_frame` seam — the ONE-arg shape
    /// (`impl FnOnce(u64)`; boosts/zap_dissolve.rs:681/:723 — the
    /// window is host-captured, the raf id rides).
    #[must_use = "the seam closure"]
    pub fn cancel_animation_frame_seam(&self) -> impl Fn(u64) + '_ {
        |handle| self.push_action(TimerAction::CancelAnimationFrame { handle })
    }

    /// The `cancel_animation_frame` seam — the TWO-arg shape
    /// (`impl FnOnce(u64, Option<u64>)`; boosts/zap_dissolve.rs
    /// :772/:817 — the window handle RIDES (the Q0644 asymmetry),
    /// the raf id rides AS-IS, NULL ALLOWED (probe T5)).
    #[must_use = "the seam closure"]
    pub fn cancel_animation_frame_on_window_seam(&self) -> impl Fn(u64, Option<u64>) + '_ {
        |window, raf_id| {
            self.push_action(TimerAction::CancelAnimationFrameOnWindow { window, raf_id })
        }
    }

    /// The `set_timeout` seam — the DELAY-ONLY shape
    /// (`impl FnOnce(u64)`; glance/manager_lifecycle.rs:1562,
    /// library/widget.rs:417 — the JS number domain coerces the
    /// `u64` delay to `f64`; the CLOSE_DELAY_MS 200 literal rides
    /// the PORT VERBATIM).
    #[must_use = "the seam closure"]
    pub fn set_timeout_delay_seam(&self) -> impl Fn(u64) + '_ {
        |delay| {
            self.push_action(TimerAction::SetTimeout {
                delay: delay as f64,
            })
        }
    }

    /// The `set_timeout` seam — the BOXED + delay shape
    /// (`impl FnOnce(Box<dyn FnOnce() + 'static>, f64)`; boosts/
    /// share_dialog_lifecycle.rs:851 — the computed delay rides
    /// VERBATIM; the callback body stays host-side).
    #[must_use = "the seam closure"]
    pub fn set_timeout_seam(&self) -> impl Fn(Box<dyn FnOnce() + 'static>, f64) + '_ {
        |_cb, delay| self.push_action(TimerAction::SetTimeout { delay })
    }

    /// The `set_timeout_close` seam (the
    /// `impl FnOnce(Box<dyn FnOnce() + 'static>, f64) + 'static`
    /// shape — boosts/share_dialog_lifecycle.rs:862 — the JS
    /// `win.setTimeout` IS the SAME setTimeout method: the SAME
    /// SetTimeout action — the console merge precedent; the
    /// SUCCESS_CLOSE_MS literal rides the PORT).
    #[must_use = "the seam closure"]
    pub fn set_timeout_close_seam(&self) -> impl Fn(Box<dyn FnOnce() + 'static>, f64) + '_ {
        |_cb, delay| self.push_action(TimerAction::SetTimeout { delay })
    }

    /// The `set_timeout` seam — the TYPED shape
    /// (`impl FnOnce(ToastHideCallback, f64) -> TimerHandle`;
    /// common/toast_manager.rs:84 — the opaque unit markers are
    /// pub and HOST-CONSTRUCTIBLE — the library.rs port-type
    /// import precedent): the seam RETURNS the marker (the
    /// store-side witness — the port keeps the map).
    #[must_use = "the seam closure"]
    pub fn set_timeout_typed_seam(&self) -> impl Fn(ToastHideCallback, f64) -> TimerHandle + '_ {
        |_cb, delay| {
            self.push_action(TimerAction::SetTimeout { delay });
            TimerHandle
        }
    }

    /// The `clear_timeout` seam — the NO-ARG shape
    /// (`impl FnOnce()`; library/widget.rs:417 — the JS
    /// `clearTimeout(this.#closeTimer)` — the timer is
    /// host-captured; library/sections/spaces.rs:69).
    #[must_use = "the seam closure"]
    pub fn clear_timeout_seam(&self) -> impl Fn() + '_ {
        || self.push_action(TimerAction::ClearTimeout { handle: None })
    }

    /// The `clear_timeout` seam — the HANDLE shape
    /// (`impl FnOnce(u64)`; downloads/download_animation.rs:121 —
    /// the S5 quirk domain is PORT-SIDE (the truthy gate), the
    /// seam records the id VERBATIM).
    #[must_use = "the seam closure"]
    pub fn clear_timeout_handle_seam(&self) -> impl Fn(u64) + '_ {
        |handle| {
            self.push_action(TimerAction::ClearTimeout {
                handle: Some(handle),
            })
        }
    }

    /// The `clear_timeout` seam — the TYPED shape
    /// (`impl FnOnce(TimerHandle)`; common/toast_manager.rs:146/
    /// :181 — the opaque marker carries NO id: the ClearTypedTimer
    /// action).
    #[must_use = "the seam closure"]
    pub fn clear_timeout_typed_seam(&self) -> impl Fn(TimerHandle) + '_ {
        |_marker| self.push_action(TimerAction::ClearTypedTimer)
    }

    /// The recorded action sequence (a snapshot clone — the ORDER
    /// is the observable).
    #[must_use]
    pub fn actions(&self) -> Vec<TimerAction> {
        self.state.borrow().actions.clone()
    }

    /// Reset the log AND the handle counter (the next run starts
    /// empty — the fresh-run semantics; the counter restarts at
    /// zero like the fresh clock).
    pub fn clear(&self) {
        *self.state.borrow_mut() = TimerState::default();
    }

    fn push_action(&self, action: TimerAction) {
        self.state.borrow_mut().actions.push(action);
    }

    fn next_handle(&self) -> u64 {
        let mut state = self.state.borrow_mut();
        let handle = state.next_handle;
        state.next_handle += 1;
        handle
    }
}
