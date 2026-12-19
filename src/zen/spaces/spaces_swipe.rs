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
