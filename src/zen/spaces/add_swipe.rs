// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the ZenSpaceAddSwipe family (B322): the
//! swipe-to-add-space overlay hooks — Q2565/Q2567/Q2568/Q2569/
//! Q2571/Q2572/Q2573/Q2574/Q2575/Q2576/Q2577/Q2583 (TWELVE ports).
//! Original: `src/zen/spaces/ZenSpaceAddSwipe.mjs` (:32-35, :76-78,
//! :80-82, :84-86, :112-117, :122-128, :130-133, :144-153,
//! :162-191, :197-200, :202-210, :292-299). The port lives in its
//! OWN module and is NOT glob-re-exported from spaces/mod.rs — the
//! B215/B167/B179/B317/B320 precedent: the name `library_on_right`
//! collides with the zen::library glob (zen_library.rs:122 — mod.rs
//! `pub use library::*` at the zen level: a two-glob ambiguity would
//! break the EXISTING consumers — the B317 lesson-79 check). The
//! full module path is the reached one:
//! `zen::spaces::add_swipe::*`. NOT ported here (queue flags):
//! Q2566 the `#progress` SETTER (:37, s38, dom+ffi — the style/
//! attribute/haptics writer; the batch ports ride it as a seam),
//! Q2570 readySwipeAddSpace (:94, ffi — Services.prefs), Q2578-
//! Q2582 the DOM legs (:212-290 — querySelectorAll/createElement/
//! createElementNS), Q2575 IS ported (all legs are seams).
//! FUTURE-NOTES (the shared-body watch): Q1369 rubberBand
//! (ZenLibrary.mjs:705) has a VERBATIM-IDENTICAL body to Q2574 —
//! a future batch must NOT re-port it (the DUP gate); its
//! attribution test bin cites ZenLibrary.mjs:705 + imports
//! `add_swipe::rubber_band` (the B321 Q1555 shared-port precedent).
//! Q1349 libraryOnRight (ZenLibrary.mjs:304) shares its body with
//! Q2567 tabsOnRight (the `_prefsRightSide` read) — the same
//! watch applies.

// --- Q2565: easeInOut (ZenSpaceAddSwipe.mjs:32) ---

/// Clean-room port: the easing curve (`#easeInOut(x)` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:32-35`, Q2565 — size 4):
/// the clamp `Math.min(Math.max(x, 0), 1)` THEN the cosine formula
/// `-(Math.cos(Math.PI * x) - 1) / 2`. The clamp branches mirror
/// the JS Math semantics EXACTLY: NaN propagates through BOTH legs
/// (Rust f64 max/min would NOT — the branch shape is deliberate);
/// `-0.0` input answers `+0.0` (Math.max(-0,+0)=+0 — the
/// signed-zero quirk, probe EI4). QUIRKS (probe b322_probe.js
/// 57/57 — Node v24 host-language reimplementation): the x=0 exit
/// is NEGATIVE zero (`-(1-1)/2 = -0/2 = -0` — probe EI1a Object.is
/// witness); x=1 exits exactly 1 (cos(PI)=-1); x=0.5 exits
/// 0.49999999999999994 — NOT exactly 0.5 (cos(PI/2) is inexact —
/// probe EI5a); NaN input exits NaN (EI3). Legs: 1 (the formula —
/// the clamp is inside it) (probe EI1-EI6 witnesses).
#[must_use]
pub fn ease_in_out(x: f64) -> f64 {
    // JS: x = Math.min(Math.max(x, 0), 1);
    // Math.max(x, 0): NaN propagates; -0.0 answers +0.0.
    let maxed = if x.is_nan() {
        f64::NAN
    } else if x > 0.0 {
        x
    } else {
        0.0
    };
    // Math.min(maxed, 1): NaN propagates; everything >= 1 clamps.
    let clamped = if maxed.is_nan() {
        f64::NAN
    } else if maxed >= 1.0 {
        1.0
    } else {
        maxed
    };
    // JS: return -(Math.cos(Math.PI * x) - 1) / 2;
    -((clamped * std::f64::consts::PI).cos() - 1.0) / 2.0
}

// --- Q2567: tabsOnRight (ZenSpaceAddSwipe.mjs:76) ---

/// Clean-room port: the vertical-tabs side getter
/// (`get #tabsOnRight()` — `src/zen/spaces/ZenSpaceAddSwipe.mjs:76-78`,
/// Q2567 — size 3): the bare read `gZenVerticalTabsManager.
/// _prefsRightSide` — the GLOBAL manager field rides as the
/// host-extracted param (the manager_getters.rs precedent).
/// FUTURE-NOTE: Q1349 libraryOnRight (ZenLibrary.mjs:304) shares
/// this VERBATIM body (the `_prefsRightSide` read) — the shared-body
/// watch (the module doc). QUIRKS (probe b322_probe.js 57/57): the
/// getter is a PURE pass-through (TB1). Legs: 1 (probe TB1/GE1
/// witnesses).
#[must_use]
pub fn tabs_on_right(prefs_right_side: bool) -> bool {
    // JS: return gZenVerticalTabsManager._prefsRightSide;
    prefs_right_side
}

// --- Q2568: progress getter (ZenSpaceAddSwipe.mjs:80) ---

/// Clean-room port: the progress getter (`get #progress()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:80-82`, Q2568 — size 3):
/// the bare instance-field read `this.#progressVal` — the field
/// rides as the host-extracted param. The SETTER (`set #progress`,
/// :37) is Q2566 — NOT ported in this batch (dom+ffi flags; the
/// lifecycle ports ride it as a seam). QUIRKS (probe b322_probe.js
/// 57/57): the getter passes the value through UNCHANGED —
/// negative zero stays negative zero (Object.is witness — probe
/// PR1b), NaN stays NaN (PR1c), and there is NO clamp here (the
/// clamp lives in easeInOut — PR1 pins -1.0-style passthrough).
/// Legs: 1 (probe PR1/GE1 witnesses).
#[must_use]
pub fn progress(progress_val: f64) -> f64 {
    // JS: return this.#progressVal;
    progress_val
}

// --- Q2569: libraryOnRight (ZenSpaceAddSwipe.mjs:84) ---

/// Clean-room port: the library-side delegation getter
/// (`get #libraryOnRight()` — `src/zen/spaces/ZenSpaceAddSwipe.mjs:84-86`,
/// Q2569 — size 3): the read `lazy.ZenLibrary.libraryOnRight` —
/// the STATIC-getter delegation chain (Q1339 ZenLibrary.mjs:195 ->
/// `getInstance()?.#libraryOnRight` -> Q1349 ZenLibrary.mjs:304 ->
/// the `_prefsRightSide` read) resolved host-side; the resolved
/// bool rides as the host-extracted param. The canonical name
/// COLLIDES with the zen::library glob port (zen_library.rs:122 —
/// the own-module reason, lesson 79; the audit attributes this row
/// via the test citation + import-path affinity — the B321 Q1555
/// precedent). QUIRKS (probe b322_probe.js 57/57): pure pass-through
/// (LR1). Legs: 1 (probe LR1/GE1 witnesses).
#[must_use]
pub fn library_on_right(library_on_right: bool) -> bool {
    // JS: return lazy.ZenLibrary.libraryOnRight;
    library_on_right
}

// --- Q2571: swipeReset (ZenSpaceAddSwipe.mjs:112) ---

/// Clean-room port: the swipe-reset hook (`swipeReset()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:112-117`, Q2571 — size 6):
/// the GUARDED reset — the getter read `this.#progress` (host-
/// extracted param) gates the pair; a NON-zero progress writes the
/// setter (`this.#progress = 0` — the Q2566 setter seam, value
/// exactly +0) THEN fires the in-family `#afterSwipeAction()` leg
/// via seam (the B320 schedule-update-seam precedent — no direct
/// cross-port call). QUIRKS (probe b322_probe.js 57/57): the guard
/// is a STRICT `!= 0` — negative zero does NOT fire (`-0 != 0` is
/// false — probe SR3a) but NaN DOES fire (`NaN != 0` is true —
/// SR4a); the set value is exactly +0 (SR5a Object.is); the order
/// is set THEN after (SR2a). Legs: 0-2 (probe SR1-SR6 witnesses).
pub fn swipe_reset(
    progress_val: f64,
    set_progress: impl FnOnce(f64),
    after_swipe_action: impl FnOnce(),
) {
    // JS: if (this.#progress != 0) { — the getter read gates.
    if progress_val != 0.0 {
        // JS: this.#progress = 0; — the setter seam (Q2566).
        set_progress(0.0);
        // JS: this.#afterSwipeAction(); — the in-family leg via seam.
        after_swipe_action();
    }
}

// --- Q2572: startSwipe (ZenSpaceAddSwipe.mjs:122) ---

/// Clean-room port: the swipe-start hook (`startSwipe()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:122-128`, Q2572 — size 7):
/// FOUR legs in order — the `#addElement()` DOM leg via seam (Q2581
/// — not ported in this batch) + the setter write `this.#progress
/// = 0` via seam (Q2566 — value exactly +0) + the STATE write
/// `this.#swipeOngoing = true` (the `&mut bool` — the
/// zen_window_sync.rs init precedent) + the `#hideNextSpaceChild()`
/// DOM leg via seam (Q2578). QUIRKS (probe b322_probe.js 57/57):
/// the port has NO dedup — a second call fires ALL legs again
/// (the `#addElement` internal guard is host-side — probe SS2a);
/// the state write is visible after (SS1b). Legs: 4 (probe SS1-SS3
/// witnesses).
pub fn start_swipe(
    add_element: impl FnOnce(),
    set_progress: impl FnOnce(f64),
    swipe_ongoing: &mut bool,
    hide_next_space_child: impl FnOnce(),
) {
    // JS: this.#addElement(); — the DOM leg via seam (Q2581).
    add_element();
    // JS: this.#progress = 0; — the setter seam (Q2566).
    set_progress(0.0);
    // JS: this.#swipeOngoing = true; — the STATE write.
    *swipe_ongoing = true;
    // JS: this.#hideNextSpaceChild(); — the DOM leg via seam (Q2578).
    hide_next_space_child();
}

// --- Q2573: endSwipe (ZenSpaceAddSwipe.mjs:130) ---

/// Clean-room port: the swipe-end hook (`endSwipe()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:130-133`, Q2573 — size 4):
/// TWO legs in order — the setter write `this.#progress = 0` via
/// seam (Q2566 — value exactly +0) + the
/// `gZenWorkspaces.openWorkspaceCreation()` global-manager leg via
/// seam. NO guard (unlike swipeReset — the reset fires
/// unconditionally). QUIRKS (probe b322_probe.js 57/57): the order
/// is set THEN open (ES1a); the set value is exactly +0 (ES2
/// witness chain). Legs: 2 (probe ES1-ES2 witnesses).
pub fn end_swipe(set_progress: impl FnOnce(f64), open_workspace_creation: impl FnOnce()) {
    // JS: this.#progress = 0; — the setter seam (Q2566).
    set_progress(0.0);
    // JS: gZenWorkspaces.openWorkspaceCreation(); — the manager leg.
    open_workspace_creation();
}

// --- Q2574: rubberBand (ZenSpaceAddSwipe.mjs:144) ---

/// Clean-room port: the rubber-band damper (`#rubberBand(offset,
/// dimension, constant = 0.55)` — `src/zen/spaces/ZenSpaceAddSwipe.mjs:144-153`,
/// Q2574 — size 10, JSDoc `:135-143`): the ZERO guard (`offset ===
/// 0 || dimension === 0` -> the literal 0 — negative zero rides the
/// guard: `-0 === 0` is true) THEN the damped formula
/// `dimension * (1 - Math.exp(-(Math.abs(offset) * constant) /
/// dimension)) * Math.sign(offset)`. The JS DEFAULT constant rides
/// as `Option<f64>` (None = the undefined argument -> 0.55 — the
/// B320 insertBefore-Option precedent). QUIRKS (probe b322_probe.js
/// 57/57): the default equals the explicit 0.55 EXACTLY (RB2a);
/// the sign leg is an EXACT negation for negative offsets (RB3a —
/// signum(-1) multiplication); the saturation rb(1e6, 100, 0.55)
/// answers EXACTLY 100 (exp underflow — RB6a); NaN rides through
/// (RB5a/RB5b). Legs: 1-2 (probe RB1-RB7 witnesses).
#[must_use]
pub fn rubber_band(offset: f64, dimension: f64, constant: Option<f64>) -> f64 {
    // JS: constant = 0.55 — the DEFAULT (None = undefined argument).
    let constant = constant.unwrap_or(0.55);
    // JS: if (offset === 0 || dimension === 0) { return 0; }
    //     — the guard (negative zero rides: -0 === 0).
    if offset == 0.0 || dimension == 0.0 {
        return 0.0;
    }
    // JS: return dimension * (1 - Math.exp(-(Math.abs(offset) *
    //     constant) / dimension)) * Math.sign(offset);
    dimension * (1.0 - (-(offset.abs() * constant) / dimension).exp()) * offset.signum()
}

// --- Q2575: swipeProgress (ZenSpaceAddSwipe.mjs:162) ---

/// Clean-room port: the gesture-to-progress computer
/// (`swipeProgress(gestureAmount)` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:162-191`, Q2575 — size 30,
/// JSDoc `:155-161`): the translation sign flip (`!libraryOnRight
/// ? -gestureAmount : gestureAmount` — the side getter Q2569 rides
/// as the host-extracted bool) + the threshold division (the
/// VERBATIM static SUCCESS_THRESHOLD 0.8) + the THREE-branch
/// damping — below zero: `0 + rubberBand(delta, 0.2, 0.08)` (the
/// in-family damper Q2574 via seam — the VERBATIM constants
/// DAMPING_DIMENSION 0.2 / RUBBER_BAND_CONSTANT 0.08); above one:
/// `1 + rubberBand(delta - 1, ...)`; else the raw delta — then the
/// setter write via seam (Q2566). QUIRKS (probe b322_probe.js
/// 57/57): negative zero delta does NOT take the lower branch
/// (`-0 < 0` is false — the else passthrough keeps the -0 — probe
/// SP4a Object.is witness); NaN rides the else branch to the
/// setter (SP5a); the delta=1 boundary is the ELSE branch (not
/// `> 1` — SP6a); the `0 +` prefix is kept VERBATIM (the port-side
/// literal). Legs: 3 (probe SP1-SP7 witnesses).
pub fn swipe_progress(
    gesture_amount: f64,
    library_on_right: bool,
    rubber_band: impl FnOnce(f64, f64, f64) -> f64,
    set_progress: impl FnOnce(f64),
) {
    // JS: const DAMPING_DIMENSION = 0.2; — VERBATIM (port-side).
    // JS: const RUBBER_BAND_CONSTANT = 0.08; — VERBATIM (port-side).
    // JS: const translation = !this.#libraryOnRight ? -gestureAmount
    //     : gestureAmount;
    let translation = if !library_on_right {
        -gesture_amount
    } else {
        gesture_amount
    };
    // JS: const deltaProgress = translation /
    //     ZenSpaceAddSwipe.SUCCESS_THRESHOLD; — the 0.8 VERBATIM.
    let delta_progress = translation / 0.8;
    // JS: if (deltaProgress < 0) { progressDamped = 0 +
    //     this.#rubberBand(deltaProgress, DAMPING_DIMENSION,
    //     RUBBER_BAND_CONSTANT); } else if (deltaProgress > 1) {
    //     progressDamped = 1 + this.#rubberBand(deltaProgress - 1,
    //     ...); } else { progressDamped = deltaProgress; }
    let progress_damped = if delta_progress < 0.0 {
        0.0 + rubber_band(delta_progress, 0.2, 0.08)
    } else if delta_progress > 1.0 {
        1.0 + rubber_band(delta_progress - 1.0, 0.2, 0.08)
    } else {
        delta_progress
    };
    // JS: this.#progress = progressDamped; — the setter seam (Q2566).
    set_progress(progress_damped);
}

// --- Q2576: onSwipeAnimationEnd (ZenSpaceAddSwipe.mjs:197) ---

/// Clean-room port: the cancel-animation-end hook
/// (`onSwipeAnimationEnd()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:197-200`, Q2576 — size 4,
/// JSDoc `:193-196`): TWO legs in order — the setter write
/// `this.#progress = 0` via seam (Q2566 — value exactly +0) + the
/// in-family `#afterSwipeAction()` leg via seam. NO guard (the
/// animation-end fires unconditionally — contrast swipeReset).
/// QUIRKS (probe b322_probe.js 57/57): the order is set THEN after
/// (OE1a); both legs fire EVERY call (OE2a chain). Legs: 2 (probe
/// OE1-OE2 witnesses).
pub fn on_swipe_animation_end(set_progress: impl FnOnce(f64), after_swipe_action: impl FnOnce()) {
    // JS: this.#progress = 0; — the setter seam (Q2566).
    set_progress(0.0);
    // JS: this.#afterSwipeAction(); — the in-family leg via seam.
    after_swipe_action();
}

// --- Q2577: afterSwipeAction (ZenSpaceAddSwipe.mjs:202) ---

/// Clean-room port: the post-swipe cleaner (`#afterSwipeAction()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:202-210`, Q2577 — size 9):
/// the ONGOING guard (`!this.#swipeOngoing` -> the EARLY return —
/// no legs) + the STATE write `this.#swipeOngoing = false` (the
/// `&mut bool` — the write lands BEFORE the legs) + the
/// `#destroyElement()` in-family leg via seam (Q2583) + the
/// `#restoreNextSpaceChild()` DOM leg via seam (Q2580). QUIRKS
/// (probe b322_probe.js 57/57): the guard skips ALL legs (AF1a —
/// zero calls); the state write is observable FROM INSIDE the legs
/// (AF2a — the destroy witness sees ongoing=false); a second call
/// with the state re-true fires again (the port does not persist —
/// AF4a). Legs: 0-3 (probe AF1-AF4 witnesses).
pub fn after_swipe_action(
    swipe_ongoing: &mut bool,
    destroy_element: impl FnOnce(),
    restore_next_space_child: impl FnOnce(),
) {
    // JS: if (!this.#swipeOngoing) { return; } — the guard.
    if !*swipe_ongoing {
        return;
    }
    // JS: this.#swipeOngoing = false; — the write BEFORE the legs.
    *swipe_ongoing = false;
    // JS: this.#destroyElement(); — the in-family leg via seam (Q2583).
    destroy_element();
    // JS: this.#restoreNextSpaceChild(); — the DOM leg via seam (Q2580).
    restore_next_space_child();
}

// --- Q2583: destroyElement (ZenSpaceAddSwipe.mjs:292) ---

/// Clean-room port: the element-destroyer (`#destroyElement()` —
/// `src/zen/spaces/ZenSpaceAddSwipe.mjs:292-299`, Q2583 — size 8):
/// the TWO UNCONDITIONAL remove legs (`this.#element.remove()` +
/// `this.#backgroundGradient.remove()` — NO optional chaining, the
/// handles ride VERBATIM into the seams; the null case is
/// UNREACHABLE via the afterSwipeAction ongoing-guard — startSwipe
/// ran addElement first — the host maps any null onto the 0 handle
/// per the harness convention) THEN the FOUR nullify writes
/// (`#element`/`#progressBadge`/`#progressArc`/`#backgroundGradient`
/// -> null — one seam each — the B320 nullify-seam precedent).
/// QUIRKS (probe b322_probe.js 57/57): the removes PRECEDE the
/// nullifies (DE1a order witness); the 0 handle passes through
/// unguarded (DE2a); each nullify fires EXACTLY once (DE3a).
/// Legs: 6 (probe DE1-DE4 witnesses).
#[allow(clippy::too_many_arguments)]
pub fn destroy_element(
    element: u64,
    background_gradient: u64,
    element_remove: impl FnOnce(u64),
    gradient_remove: impl FnOnce(u64),
    nullify_element: impl FnOnce(),
    nullify_progress_badge: impl FnOnce(),
    nullify_progress_arc: impl FnOnce(),
    nullify_background_gradient: impl FnOnce(),
) {
    // JS: this.#element.remove(); — the UNCONDITIONAL leg.
    element_remove(element);
    // JS: this.#backgroundGradient.remove(); — the UNCONDITIONAL leg.
    gradient_remove(background_gradient);
    // JS: this.#element = null; — the nullify write.
    nullify_element();
    // JS: this.#progressBadge = null;
    nullify_progress_badge();
    // JS: this.#progressArc = null;
    nullify_progress_arc();
    // JS: this.#backgroundGradient = null;
    nullify_background_gradient();
}
