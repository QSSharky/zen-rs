// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Inert pinned-tab listener registration; data only, never invoked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedTabListener {
    /// Handler label recorded at registration; no callback storage or invocation.
    pub handler: String,
}

/// Clean-room `ZenPinnedTabsObserver.addPinnedTabListener`. Original `src/zen/tabs/ZenPinnedTabManager.mjs:61-63`: `addPinnedTabListener(listener)` pushes the
/// details: FUNCTIONS.md (add_pinned_tab_listener).
pub fn add_pinned_tab_listener(listeners: &mut Vec<PinnedTabListener>, handler: impl Into<String>) {
    listeners.push(PinnedTabListener {
        handler: handler.into(),
    });
}

// --- B229: `ZenPinnedTabsObserver.#eventListener` (queue Q2987) ---
// The dispatch fold of the SAME listener domain the registration
// above feeds (`src/zen/tabs/ZenPinnedTabManager.mjs:55-59`).

/// Clean-room `#eventListener(event)`. Original
/// `src/zen/tabs/ZenPinnedTabManager.mjs:55-59` (queue Q2987 — size
/// 5): the for-of fold over `this.#listeners` calling
/// `listener(event.type, event)` for EVERY registered listener. The
/// registry is the INERT `PinnedTabListener` slice above (the Q2988
/// DONE port stores the handler label only — data, never invoked);
/// the actual call rides the `dispatch` seam: the host closure
/// receives `(event_type, listener)` and conducts the real
/// invocation (the B228 leg-seam precedent — `decide_action`'s
/// `set_action`/`start_*` legs; the B226 host-state-slice precedent
/// for the registry input). The FULL event OBJECT is host plumbing —
/// the port carries `event.type` (the documented seam; house
/// pure-data-domain precedent `PinnedTabEventInput`). QUIRKS
/// (recorded, NOT fixed): (1) JS for-of is a LIVE index iteration —
/// mutations of `#listeners` DURING the loop are visible (push
/// extends the walk, splice shifts the cursor); the port takes a
/// SLICE — in-place mutation during iteration is impossible at the
/// type level (borrow discipline); (2) the second argument of the
/// original call is the WHOLE event — the port forwards only its
/// type (seam above); (3) the `#`-private convention is DROPPED
/// (B171); (4) the implicit `undefined` return maps to unit;
/// (5) an EMPTY registry walks vacuously (zero calls, no error).
/// Probe b229_probe.js P1.1-P1.8.
pub fn event_listener(
    listeners: &[PinnedTabListener],
    event_type: &str,
    mut dispatch: impl FnMut(&str, &PinnedTabListener),
) {
    // JS: for (const listener of this.#listeners) {
    //       listener(event.type, event);
    //     }
    // The dispatch argument order MIRRORS the original call
    // (event.type first); the whole event object stays host-side.
    for listener in listeners {
        dispatch(event_type, listener);
    }
}
