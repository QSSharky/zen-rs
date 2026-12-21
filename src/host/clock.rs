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

use std::collections::BTreeMap;
use std::fmt;

/// A deterministic virtual clock: schedule/cancel/advance with the
/// JS setTimeout ordering semantics (fire_at first, insertion order
/// among equals). Not `Debug`-derived: the stored `Box<dyn FnOnce()>`
/// callbacks are not `Debug` — the manual impl prints the counters.
#[derive(Default)]
pub struct VirtualClock {
    now: u64,
    next_id: u64,
    pending: BTreeMap<(u64, u64), Box<dyn FnOnce()>>,
}

impl fmt::Debug for VirtualClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VirtualClock")
            .field("now", &self.now)
            .field("next_id", &self.next_id)
            .field("pending_len", &self.pending.len())
            .finish()
    }
}

impl VirtualClock {
    /// A fresh clock at t=0 with no pending callbacks.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The current virtual time.
    #[must_use]
    pub fn now(&self) -> u64 {
        self.now
    }

    /// The number of scheduled (uncancelled, not-yet-fired) callbacks.
    #[must_use]
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Schedule `f` at `now + delay`; returns the callback id (the
    /// `clear_timeout` argument domain — monotonically increasing).
    pub fn schedule(&mut self, delay: u64, f: impl FnOnce() + 'static) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.pending.insert((self.now + delay, id), Box::new(f));
        id
    }

    /// Cancel the callback with `id` (a no-op once fired or absent —
    /// the JS clearTimeout-on-unknown-id leg).
    pub fn cancel(&mut self, id: u64) {
        self.pending.retain(|&(_, cid), _| cid != id);
    }

    /// Advance the clock by `dt`, running every due callback in
    /// (fire_at, insertion) order; returns how many ran. The due set
    /// is collected BEFORE the first callback runs — callbacks
    /// scheduled by a running callback land at the NEW now and are
    /// NOT due in this advance (the single-pass leg; a delay-0
    /// reschedule runs on the next `advance`).
    pub fn advance(&mut self, dt: u64) -> usize {
        self.now += dt;
        let target = self.now;
        let due: Vec<(u64, u64)> = self
            .pending
            .range(..=(target, u64::MAX))
            .map(|(&k, _)| k)
            .collect();
        let mut ran = 0;
        for key in due {
            if let Some((_, f)) = self.pending.remove_entry(&key) {
                f();
                ran += 1;
            }
        }
        ran
    }
}
