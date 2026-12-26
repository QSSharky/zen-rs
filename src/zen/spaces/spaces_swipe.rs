// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B361: the CROSS-MODULE PAIR part 2 (Q2794 —
//     ZenSpacesSwipe.mjs; the spaces-swipe file joins the
//     established spaces module — the add_swipe.rs pattern
//     names the file after the class: ZenSpacesSwipe ->
//     spaces_swipe; every other spaces file stays UNTOUCHED).

/// Carrier for the two swipe-threshold numbers: the
/// `swipeSuccessThreshold` + `swipeSuccessVelocityContribution`
/// pair the original writes onto the event (:66-70) — the port
/// RETURNS the carrier (written-state convention; the host
/// applies it to the event object).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwipeThresholds {
    /// The `swipeSuccessThreshold` number.
    pub threshold: f64,
    /// The `swipeSuccessVelocityContribution` number.
    pub velocity_contribution: f64,
}

// PORT-OWNED local constants (the original class statics —
// literals defined in the Zen codebase, NOT Gecko values: the
// B359 MAX_CACHE_ENTRIES precedent applies; the B122
// VERBATIM-literal precedent in add_swipe.rs covers the same
// class of constants). The literals NEVER drift: 0.25/0.5/0.8/0
// are exact binary fractions (probe b361_probe.js S7).
const SUCCESS_THRESHOLD: f64 = 0.25; // ZenSpacesSwipe :29
const SUCCESS_VELOCITY_CONTRIBUTION: f64 = 0.5; // ZenSpacesSwipe :30
const ADD_SPACE_SUCCESS_THRESHOLD: f64 = 0.8; // ZenSpaceAddSwipe :24
const ADD_SPACE_SUCCESS_VELOCITY_CONTRIBUTION: f64 = 0.0; // ZenSpaceAddSwipe :25

/// Clean-room port: the two-pair threshold selection
/// (`#applySwipeThreshold`,
/// `src/zen/spaces/ZenSpacesSwipe.mjs:62-71`, Q2794 — size
/// 10): the `addingSpace` flag (:63-64 — the original compares
/// `#swipeState.action === ZenSpacesSwipe.ACTIONS.ADD_SPACE`
/// ("add-space", the ACTIONS table :24-27) — the comparison
/// rides the HOST seam `action_is_add_space: bool`) picks
/// BETWEEN two constant pairs: the add-space leg
/// (:66-67/:69-70 — ZenSpaceAddSwipe.SUCCESS_THRESHOLD 0.8 +
/// SUCCESS_VELOCITY_CONTRIBUTION 0) or the base leg (the
/// ZenSpacesSwipe.SUCCESS_THRESHOLD 0.25 +
/// SUCCESS_VELOCITY_CONTRIBUTION 0.5). The JS mutates the
/// event object — the port RETURNS the carrier (written-state
/// convention; the host applies). QUIRK (recorded, NOT fixed):
/// the else leg covers EVERY non-add action — today the only
/// other ACTIONS entry is LIBRARY ("library"), tomorrow any
/// new action rides the base pair. The `#`-private convention
/// is DROPPED (B171). Probe b361_probe.js 21/21 (pins S1-S8).
#[must_use]
pub fn apply_swipe_threshold(action_is_add_space: bool) -> SwipeThresholds {
    // JS :66-67 — event.swipeSuccessThreshold = addingSpace
    // ? ZenSpaceAddSwipe.SUCCESS_THRESHOLD :
    // ZenSpacesSwipe.SUCCESS_THRESHOLD;
    let threshold = if action_is_add_space {
        ADD_SPACE_SUCCESS_THRESHOLD
    } else {
        SUCCESS_THRESHOLD
    };
    // JS :69-70 — event.swipeSuccessVelocityContribution =
    // addingSpace ? ZenSpaceAddSwipe.SUCCESS_VELOCITY_
    // CONTRIBUTION : ZenSpacesSwipe.SUCCESS_VELOCITY_
    // CONTRIBUTION;
    let velocity_contribution = if action_is_add_space {
        ADD_SPACE_SUCCESS_VELOCITY_CONTRIBUTION
    } else {
        SUCCESS_VELOCITY_CONTRIBUTION
    };
    SwipeThresholds {
        threshold,
        velocity_contribution,
    }
}

// --- B227: the ZenSpacesSwipe gesture-attach pair (Q2796 + Q2797) ---
// The two mirror-symmetric registration methods of `ZenSpacesSwipe`
// (`src/zen/spaces/ZenSpacesSwipe.mjs`): `attachWorkspaceSwipeGestures`
// (:79) THEN `detachWorkspaceSwipeGestures` (:85) — source-adjacent,
// the SAME loop shape (the only difference is the add vs
// removeEventListener leg — the mirror symmetry is a witnessed
// pin, probe A7). Both iterate the static `GESTURE_EVENTS`
// array (:32-38) — a PORT-side literal constant (the B361
// PORT-OWNED constants block above — itself citing the B359
// MAX_CACHE_ENTRIES / B122 VERBATIM precedents; the literals
// NEVER drift — probe A6/D6 carry independent copies). The
// element and the
// handler (`this` — the swipe instance registers ITSELF as the
// listener) are opaque carriers with HOST-payload tags (the port
// NEVER inspects the payload; the witnesses compare the tags —
// probes A3/A4/D3/D4). The add/removeEventListener calls are
// host-conducted leg seams (DOM internals are not fabricated —
// the B226 opaque-carrier precedent).

/// Opaque carrier for the gesture target (the `element` argument
/// of both methods — the add/removeEventListener target). The
/// payload is a HOST tag; the port never inspects it (probe A3/D3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwipeGestureElementHandle(pub u64);

/// Opaque carrier for the listener handler — the `this` argument
/// of the leg calls (the swipe instance is its own listener). The
/// payload is a HOST tag; never inspected (probe A4/D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwipeGestureHandlerHandle(pub u64);

/// The static `GESTURE_EVENTS` array — `ZenSpacesSwipe.mjs:32-38`:
/// five event-type strings VERBATIM, in source order. PORT-owned
/// literals (the B359/B122 precedent for Zen-class constants);
/// PRIVATE — witnessed through the leg calls (probe A6/D6:
/// independent literal copies match, no case/suffix drift).
const GESTURE_EVENTS: [&str; 5] = [
    "MozSwipeGestureMayStart",
    "MozSwipeGestureStart",
    "MozSwipeGestureUpdate",
    "MozSwipeGesture",
    "MozSwipeGestureEnd",
];

/// Clean-room `attachWorkspaceSwipeGestures(element)`. Original
/// `src/zen/spaces/ZenSpacesSwipe.mjs:79-83` (Q2796 — size 5):
/// the loop `for (const type of ZenSpacesSwipe.GESTURE_EVENTS)
/// { element.addEventListener(type, this, true); }` folds into an
/// iteration over the port-side constant; the leg fires FIVE
/// times (one per event type — hence FnMut, NOT FnOnce); the
/// capture flag is the VERBATIM `true` literal (capture-phase
/// listening — recorded, NOT fixed); the handler rides as the
/// `this` carrier. QUIRKS (recorded, NOT fixed): (1) the bare
/// `MozSwipeGesture` (no suffix) and `MozSwipeGestureEnd` are
/// BOTH in the array — distinct types; (2) `popupshown` is NOT
/// registered here (the original handles it in handleEvent :107 —
/// out of this pair's scope); (3) no early exit, no dedup —
/// exactly five calls; (4) the `#`-private convention is DROPPED
/// (B171 — the same convention drop as apply_swipe_threshold
/// above, B361). Probe b227_probe.js A1-A7.
pub fn attach_workspace_swipe_gestures(
    element: &SwipeGestureElementHandle,
    handler: &SwipeGestureHandlerHandle,
    mut add_listener: impl FnMut(&SwipeGestureElementHandle, &str, &SwipeGestureHandlerHandle, bool),
) {
    // JS: for (const type of ZenSpacesSwipe.GESTURE_EVENTS) {
    //       element.addEventListener(type, this, true);
    //     }
    for event_type in GESTURE_EVENTS {
        add_listener(element, event_type, handler, true);
    }
}

/// Clean-room `detachWorkspaceSwipeGestures(element)`. Original
/// `src/zen/spaces/ZenSpacesSwipe.mjs:85-89` (Q2797 — size 5):
/// the EXACT MIRROR of the attach pair — the same loop over the
/// same constant with the `removeEventListener` leg (mirror
/// symmetry witnessed by probe A7; the leg args by D7). Same
/// QUIRKS as the attach half (capture `true` VERBATIM; exactly
/// five calls; the `this` handler carrier; no dedup). Probe
/// b227_probe.js D1-D7.
pub fn detach_workspace_swipe_gestures(
    element: &SwipeGestureElementHandle,
    handler: &SwipeGestureHandlerHandle,
    mut remove_listener: impl FnMut(&SwipeGestureElementHandle, &str, &SwipeGestureHandlerHandle, bool),
) {
    // JS: for (const type of ZenSpacesSwipe.GESTURE_EVENTS) {
    //       element.removeEventListener(type, this, true);
    //     }
    for event_type in GESTURE_EVENTS {
        remove_listener(element, event_type, handler, true);
    }
}
