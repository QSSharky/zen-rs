// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! Adapter family 1 (INTEGRATION-8) — the clock SELF-RESCHEDULE
//! handle: the scheduled closures' entry into the shared clock
//! state (the JS setTimeout-self pattern — the layer-4 time-ordered
//! scenarios). The handle SHARES the `clock::ClockState` (the
//! monotonic id domain continues across both entries; the now
//! mirrors); the single-pass leg of `VirtualClock::advance` holds
//! (a reschedule — any delay, including 0 — is NOT due in the
//! advance that ran the scheduling callback).
//!
//! The SEPARATE module: the per-file fn-uniqueness dup canon — the
//! handle MIRRORS the clock method domain (schedule/cancel/now/
//! pending_len), so the two types live in separate files (the
//! INTEGRATION-8 dup-fix record; the rename pattern would break
//! the shared-domain semantics the tests pin).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use crate::host::clock::ClockState;

/// The self-reschedule handle (Clone — the Rc-shared clock state;
/// the scheduled closures capture it for the setTimeout-self
/// pattern).
#[derive(Clone)]
pub struct ClockHandle {
    /// The shared state (pub(crate) — `VirtualClock::handle` in the
    /// `clock` module constructs the handle from its own Rc; the
    /// dup canon keeps the two types in separate files).
    pub(crate) inner: Rc<RefCell<ClockState>>,
}

impl fmt::Debug for ClockHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.inner.borrow();
        f.debug_struct("ClockHandle")
            .field("now", &state.now)
            .field("next_id", &state.next_id)
            .field("pending_len", &state.pending.len())
            .finish()
    }
}

impl ClockHandle {
    /// Schedule `f` at the CURRENT now + delay; the id domain is
    /// SHARED with the clock (monotonic across both entries).
    pub fn schedule(&self, delay: u64, f: impl FnOnce() + 'static) -> u64 {
        let mut state = self.inner.borrow_mut();
        let id = state.next_id;
        state.next_id += 1;
        // The fire_at leg FIRST (the E0502 lesson — the Deref
        // mutable borrow of the insert call conflicts with the
        // immutable field read in the SAME expression).
        let fire_at = state.now + delay;
        state.pending.insert((fire_at, id), Box::new(f));
        id
    }

    /// Cancel the callback with `id` (the same no-op legs as the
    /// clock entry — the JS clearTimeout-on-unknown-id).
    pub fn cancel(&self, id: u64) {
        self.inner
            .borrow_mut()
            .pending
            .retain(|&(_, cid), _| cid != id);
    }

    /// The current virtual time (mirrors the clock — shared state).
    #[must_use]
    pub fn now(&self) -> u64 {
        self.inner.borrow().now
    }

    /// The number of scheduled callbacks (shared with the clock).
    #[must_use]
    pub fn pending_len(&self) -> usize {
        self.inner.borrow().pending.len()
    }
}
