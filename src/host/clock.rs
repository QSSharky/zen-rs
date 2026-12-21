// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 1 — TIMER legs (the layer-1 catalog class 4).
//!
//! The ports that disarm timers ride the `clear_timeout`-style
//! functional seams (e.g. `clean_box_animation_state(state,
//! clear_timeout: impl FnOnce(u64))` — download_animation.rs:121).
//! The harness feed needs a DETERMINISTIC clock: no wall time, no
//! threads, fire order = (fire_at, insertion) — the JS setTimeout
//! same-delay order is the insertion order.
//!
//! The SELF-RESCHEDULE handle (INTEGRATION-8): the scheduled
//! closures reach the clock through a `handle()` clone (the JS
//! setTimeout-self pattern — the layer-4 time-ordered scenarios;
//! the family-1 NOTE in the tests anticipated exactly this). The
//! handle SHARES the state (the monotonic id domain continues
//! across both entries; the now mirrors) and the single-pass leg
//! holds: a reschedule — any delay, INCLUDING 0 — is NOT due in
//! the advance that ran the scheduling callback.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use crate::host::clock_handle::ClockHandle;

/// The clock state (the shared core behind the `&mut` API and the
/// self-reschedule handle — the Rc<RefCell> bundle; `Box<dyn
/// FnOnce()>` callbacks are not `Debug` — the manual impls below
/// print the counters). The handle module (`clock_handle`) imports
/// it — the per-file fn-uniqueness dup canon keeps the two types
/// (and their mirrored method domains) in SEPARATE files.
#[derive(Default)]
pub(crate) struct ClockState {
    pub(crate) now: u64,
    pub(crate) next_id: u64,
    pub(crate) pending: BTreeMap<(u64, u64), Box<dyn FnOnce()>>,
}

/// A deterministic virtual clock: schedule/cancel/advance with the
/// JS setTimeout ordering semantics (fire_at first, insertion order
/// among equals). Not `Debug`-derived: the stored `Box<dyn FnOnce()>`
/// callbacks are not `Debug` — the manual impl prints the counters.
#[derive(Default)]
pub struct VirtualClock {
    inner: Rc<RefCell<ClockState>>,
}

impl fmt::Debug for VirtualClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.inner.borrow();
        f.debug_struct("VirtualClock")
            .field("now", &state.now)
            .field("next_id", &state.next_id)
            .field("pending_len", &state.pending.len())
            .finish()
    }
}

impl VirtualClock {
    /// A fresh clock at t=0 with no pending callbacks.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The self-reschedule HANDLE: a Clone-able shared handle the
    /// scheduled closures capture (the JS setTimeout-self pattern —
    /// the layer-4 harness feed for the time-ordered scenarios).
    /// The handle shares the clock state: its schedule ids continue
    /// the clock counter (monotonic across BOTH entries) and its
    /// schedules land at the CURRENT now.
    #[must_use]
    pub fn handle(&self) -> ClockHandle {
        ClockHandle {
            inner: Rc::clone(&self.inner),
        }
    }

    /// The current virtual time.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.inner.borrow().now
    }

    /// The number of scheduled (uncancelled, not-yet-fired) callbacks.
    #[must_use]
    pub fn pending_len(&self) -> usize {
        self.inner.borrow().pending.len()
    }

    /// Schedule `f` at `now + delay`; returns the callback id (the
    /// `clear_timeout` argument domain — monotonically increasing).
    pub fn schedule(&mut self, delay: u64, f: impl FnOnce() + 'static) -> u64 {
        self.handle().schedule(delay, f)
    }

    /// Cancel the callback with `id` (a no-op once fired or absent —
    /// the JS clearTimeout-on-unknown-id leg).
    pub fn cancel(&mut self, id: u64) {
        self.handle().cancel(id)
    }

    /// Advance the clock by `dt`, running every due callback in
    /// (fire_at, insertion) order; returns how many ran. The due set
    /// is collected BEFORE the first callback runs — callbacks
    /// scheduled by a running callback (through a HANDLE — the
    /// self-reschedule leg) land at the NEW now and are NOT due in
    /// this advance (the single-pass leg; a delay-0 reschedule runs
    /// on the next `advance`).
    pub fn advance(&mut self, dt: u64) -> usize {
        self.inner.borrow_mut().now += dt;
        let target = self.now();
        let due: Vec<(u64, u64)> = {
            let state = self.inner.borrow();
            state
                .pending
                .range(..=(target, u64::MAX))
                .map(|(&k, _)| k)
                .collect()
        };
        let mut ran = 0;
        for key in due {
            // BIND-FIRST (the RefCell trap — INTEGRATION-8): the
            // borrow guard dies at the end of the let statement, so
            // f() may re-enter through a handle (the nested
            // borrow_mut) WITHOUT panicking.
            let entry = self.inner.borrow_mut().pending.remove_entry(&key);
            if let Some((_, f)) = entry {
                f();
                ran += 1;
            }
        }
        ran
    }
}
