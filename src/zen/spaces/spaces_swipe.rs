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

// --- B228: the ZenSpacesSwipe «swipe-state pair» (Q2803 + Q2807) ---
// The two `#swipeState`-domain readers/writers of `ZenSpacesSwipe`
// (`src/zen/spaces/ZenSpacesSwipe.mjs`): `#decideAction` (:251) THEN
// the `isGestureActive` getter (:329) — the pair ESTABLISHES the
// SwipeState port domain in this house (the B227 deferral reason for
// Q2807 — «the SwipeState domain is not yet established» — is
// satisfied IN this batch). Same file as the B361/B227 precedents
// (the class-named file; every other spaces file stays UNTOUCHED).

/// Slice of `#swipeState.allowed` (:48-49 init —
/// `allowed: { library: false, addSpace: false }`; :183-186 reset —
/// `library: libraryOpen || lazy.ZenLibrary.readySwipeOpenLibrary()`,
/// `addSpace: this.#addSwipe.readySwipeAddSpace()`): WHICH of the
/// ACTIONS the swipe may turn into. HOST-state input — the host
/// computes the flags through its own FFI legs (the B226
/// host-state-slice precedent: tabbox_children / flush-holder).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwipeAllowedActions {
    /// The `library` flag (the `allowed.library` field).
    pub library: bool,
    /// The `addSpace` flag (the `allowed.addSpace` field — the
    /// camelCase original field name maps to the snake_case port).
    pub add_space: bool,
}

/// The two ACTIONS-table values (:24-27 — `LIBRARY: "library"`,
/// `ADD_SPACE: "add-space"`) VERBATIM. PORT-owned literals (the
/// B361 class-statics precedent — itself citing B359
/// MAX_CACHE_ENTRIES / B122 VERBATIM); the literals NEVER drift —
/// probe P1.13 carries an independent copy (no case/hyphen drift).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwipeAction {
    /// The `ACTIONS.LIBRARY` value ("library").
    Library,
    /// The `ACTIONS.ADD_SPACE` value ("add-space").
    AddSpace,
}

impl SwipeAction {
    /// The VERBATIM string the original writes onto
    /// `#swipeState.action`.
    pub fn as_str(self) -> &'static str {
        match self {
            SwipeAction::Library => "library",
            SwipeAction::AddSpace => "add-space",
        }
    }
}

/// Clean-room `#decideAction(translateX)`. Original
/// `src/zen/spaces/ZenSpacesSwipe.mjs:251-267` (Q2803 — size 17):
/// the falsy gate `if (!translateX) { return; }` (JS TRUTHINESS —
/// 0 / -0 / NaN are falsy, NOT a strict `== 0` compare); the
/// `towardsLibrary` ternary over `lazy.ZenLibrary.libraryOnRight`
/// (the AMBIENT lazy read rides a host-supplied input — documented
/// seam); the if/else-if branch pair — the LIBRARY branch
/// (`allowed.library && towardsLibrary` → action LIBRARY +
/// `lazy.ZenLibrary.startSwipe()`) or the ADD_SPACE branch
/// (`allowed.addSpace && !towardsLibrary` → action ADD_SPACE +
/// `this.#addSwipe.startSwipe()` — the `#addSwipe` carrier method
/// is a host-conducted leg). The state WRITE rides the `set_action`
/// leg called BEFORE the start leg — the original's write-then-call
/// order is PRESERVED (the port never reorders side effects); the
/// returned `Option<SwipeAction>` is the branch witness (host may
/// ALSO apply the write — the B361 written-state convention).
/// QUIRKS (recorded, NOT fixed): (1) the falsy gate covers 0 / -0 /
/// NaN (JS truthiness); (2) `towardsLibrary` INVERTS with
/// `libraryOnRight` (true → `< 0`, false → `> 0`); (3) DIRECTION
/// MISMATCH — an allowed action pointing the WRONG way leaves the
/// state UNTOUCHED (no fallback: the addSpace branch demands
/// `!towardsLibrary`); (4) branch order — LIBRARY checked FIRST
/// (if/else-if); (5) the implicit `undefined` return maps to
/// `None`; (6) the `#`-private convention is DROPPED (B171 — the
/// same convention drop as apply_swipe_threshold above, B361).
/// Probe b228_probe.js P1.1-P1.14.
#[must_use]
pub fn decide_action(
    translate_x: f64,
    allowed: &SwipeAllowedActions,
    library_on_right: bool,
    mut set_action: impl FnMut(SwipeAction),
    start_library: impl FnOnce(),
    start_add_space: impl FnOnce(),
) -> Option<SwipeAction> {
    // JS: if (!translateX) { return; } — the FALSY gate: 0 / -0 /
    // NaN are falsy in JS (IEEE: -0.0 == 0.0 is true; NaN fails
    // both arms below only via is_nan).
    if translate_x == 0.0 || translate_x.is_nan() {
        return None;
    }
    // JS: const towardsLibrary = lazy.ZenLibrary.libraryOnRight
    //       ? translateX < 0 : translateX > 0;
    let towards_library = if library_on_right {
        translate_x < 0.0
    } else {
        translate_x > 0.0
    };
    // JS: if (allowed.library && towardsLibrary) {
    //       this.#swipeState.action = ZenSpacesSwipe.ACTIONS.LIBRARY;
    //       lazy.ZenLibrary.startSwipe();
    //     } else if (allowed.addSpace && !towardsLibrary) {
    //       this.#swipeState.action = ZenSpacesSwipe.ACTIONS.ADD_SPACE;
    //       this.#addSwipe.startSwipe();
    //     }
    if allowed.library && towards_library {
        set_action(SwipeAction::Library);
        start_library();
        Some(SwipeAction::Library)
    } else if allowed.add_space && !towards_library {
        set_action(SwipeAction::AddSpace);
        start_add_space();
        Some(SwipeAction::AddSpace)
    } else {
        // No branch matches (direction mismatch or nothing allowed):
        // the original leaves the state UNTOUCHED — no fallback.
        None
    }
}

/// Slice of `#swipeState` that the `isGestureActive` getter reads
/// (:43 init — `isGestureActive: false`; :176 reset — `true`).
/// MINIMAL slice — the other state fields (deltaMultiplier /
/// lastDelta / direction) belong to OTHER ports' domains (the
/// handleSwipeUpdate family).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwipeStateFlag {
    /// The `isGestureActive` flag.
    pub is_gesture_active: bool,
}

/// Clean-room `isGestureActive` getter. Original
/// `src/zen/spaces/ZenSpacesSwipe.mjs:329-331` (Q2807 — size 3):
/// `return this.#swipeState?.isGestureActive;` — the OPTIONAL
/// CHAIN (`?.`) propagates a NULLISH state to `None`, NEVER to
/// `Some(false)` (witnesses P2.3/P2.4). QUIRKS (recorded, NOT
/// fixed): (1) the `?.` is DEFENSIVE — `#swipeState` is ALWAYS
/// initialized (the :42-50 field literal), so the nullish leg is
/// unreachable in practice (recorded, not fixed); (2) the
/// `#`-private GETTER convention is DROPPED (B171 — the same
/// convention drop as above, B361); (3) the port takes the MINIMAL
/// slice (one flag), not the whole state object. Probe
/// b228_probe.js P2.1-P2.5.
#[must_use]
pub fn is_gesture_active(state: Option<&SwipeStateFlag>) -> Option<bool> {
    // JS: return this.#swipeState?.isGestureActive;
    state.map(|s| s.is_gesture_active)
}
