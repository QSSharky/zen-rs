// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure data carrier of the observed `boost` argument shape
/// (`ZenBoostShareDialog.mjs:32` doc comment: "The boost: { id, domain,
/// boostEntry }"). Field names observed in the doc comment; field types
/// recorded as inference (id/domain string-like, boostEntry object-like);
/// no other fields fabricated. Distinct from the pre-existing `lib::Boost`
/// ({ id, name, data, style }) — different observed shape, different position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareDialogBoost {
    /// Observed field `id` (`:32`).
    pub id: String,
    /// Observed field `domain` (`:32`).
    pub domain: String,
    /// Observed field `boostEntry` (`:32`, `:63`).
    pub boost_entry: ShareBoostEntry,
}

/// Pure data carrier of the observed `boostEntry` level.
/// Observed members: `boostData` read at `ZenBoostShareDialog.mjs:63`,
/// assigned at `ZenBoostReceiveDialog.mjs:130` and
/// `ZenBoostsEditor.mjs:1479`; other members UNKNOWN (not fabricated).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareBoostEntry {
    /// Observed member `boostData`.
    pub boost_data: ShareBoostData,
}

/// Pure data carrier of the observed `boostData` object.
/// Observed members: `boostName` read at `ZenBoostShareDialog.mjs:101`,
/// `:317`, spread-copied with an override at `:323`
/// (`boostData: { ...this.boostData, boostName }`); the remaining member
/// set is UNKNOWN (not fabricated).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareBoostData {
    /// Observed member `boostName`.
    pub boost_name: String,
}

/// Clean-room `get boostData()` accessor chain.
///
/// Original `src/zen/boosts/ZenBoostShareDialog.mjs:62-64`:
/// `get boostData() { return this.boost.boostEntry.boostData; }` — projects
/// the innermost `boostData` object two reads below `this.boost`. Observed:
/// no `?.` guards — a JavaScript `TypeError` is thrown when an intermediate
/// level is `undefined`. Modeled faithfully: the carrier types guarantee the
/// chain levels exist (absence is not representable; the JS runtime error
/// path corresponds to a compile-time guarantee, recorded — no fabricated
/// absence semantics). Leaf members beyond `boostName` are UNKNOWN (carriers
/// keep only observed members). No DOM, no FFI, no panic (infallible field
/// reads).
#[must_use]
pub fn boost_data(boost: &ShareDialogBoost) -> &ShareBoostData {
    &boost.boost_entry.boost_data
}

/// Pointer-event input of the observed drag-pan registration family in
/// `ZenBoostShareDialog` (the zoom/pan block, `:263-281`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPointerEvent {
    /// The `"mousedown"` registration on the canvas (`:264`) carrying the
    /// event's button state (`event.button`).
    MouseDown { button: u16 },
    /// The `"mousemove"` registration on the document (`:272`) carrying the
    /// drag-state presence (`drag` object vs `null`, `:263`, `:274`).
    MouseMove { dragging: bool },
}

/// Disposition of one registered handler invocation for the pan block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragDispatchDisposition {
    /// The handler's guard returns early: `event.button !== 0` (`:265-267`)
    /// or `!drag` (`:273-275`).
    Ignored,
    /// The guard passes and the handler proceeds: mousedown —
    /// `preventDefault()` + drag anchor + `dragging` attribute (`:268-270`);
    /// mousemove — view pan + `drawScreenshot()` (`:276-279`). The proceeds
    /// side effects (DOM attributes, canvas redraw) are not modeled.
    Proceed,
}

/// Clean-room `addEventListener` registrations of the drag-pan block.
///
/// Original `src/zen/boosts/ZenBoostShareDialog.mjs:264` (`canvas.
/// addEventListener("mousedown", ...)`) and `:272` (`this.doc.
/// addEventListener("mousemove", ...)`). The queue's canonical name
/// `addEventListener` covers 27 original positions (verified table-row
/// count; including two ambient `.d.ts` declarations, Q0390/Q0391 — scope
/// decision pending); this unit models exactly the two easy positions of the
/// pan block, whose observable contract is the handler guards (the anonymous
/// arrow bodies are the only behavior anchored at these registration
/// positions). Registration shape observed: target + event-type string +
/// handler, no options object, no capture flag. Inference recorded:
/// `MouseEvent.button === 0` is the primary button (documented DOM
/// semantics; the original only compares to `0`). No DOM, no listener
/// registry, no event loop, no FFI, no panic (enum-only domain).
#[must_use]
pub fn add_event_listener(event: DragPointerEvent) -> DragDispatchDisposition {
    match event {
        DragPointerEvent::MouseDown { button } => {
            if button != 0 {
                DragDispatchDisposition::Ignored
            } else {
                DragDispatchDisposition::Proceed
            }
        }
        DragPointerEvent::MouseMove { dragging } => {
            if dragging {
                DragDispatchDisposition::Proceed
            } else {
                DragDispatchDisposition::Ignored
            }
        }
    }
}

/// Clean-room `distance(a, b)`.
///
/// Original `src/zen/boosts/ZenBoostShareDialog.mjs:479-481`:
/// `distance(a, b) { return Math.hypot(a.x - b.x, a.y - b.y); }` — Euclidean
/// distance between two signature-drawing points (`.x`/`.y` fields; point
/// type UNKNOWN, modeled as `(f64, f64)`). `f64::hypot` was probed locally
/// (no original run): infinity dominates NaN, then NaN propagates, finite
/// arithmetic follows IEEE (max-magnitude difference yields `inf`, no panic).
/// The JavaScript `Math.hypot` spec prescribes the same special cases
/// (Infinity if any argument is infinite, NaN otherwise when any argument is
/// NaN) — recorded as inference from language semantics, equivalence over
/// finite inputs asserted by tests. No DOM, no FFI, no panic on any input.
#[must_use]
pub fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Clean-room `buildSmoothPath(points)`.
///
/// Original `src/zen/boosts/ZenBoostShareDialog.mjs:465-478`: builds an SVG
/// `d` attribute from signature points — `M{x0} {y0}` start, then for each
/// intermediate point a quadratic Bézier `Q{xi} {yi} {midX} {midY}` (the
/// midpoint between consecutive points), closing with `L{lastX} {lastY}`.
/// Point shape observed as `.x`/`.y` fields (`:466-477`); modeled as
/// `(f64, f64)` tuples consistent with the existing `distance` unit in this
/// file (point type recorded as modeled, `:479-481` precedent).
///
/// Empty-input boundary (observed, no guard): the `points.length < 2`
/// branch dereferences `points[0]` directly — an empty array throws
/// `TypeError` in JavaScript (no `?.` guard observed). Modeled as the
/// `Option::None` error channel (panic-free encoding of the uncaught
/// throw; recorded as an encoding choice — the original has no recovery
/// path). A length-1 input returns the bare `M{x} {y}` start (observed
/// early-return branch).
///
/// Number-formatting boundary (recorded, inference): JS template literals
/// use `Number::toString` (exponential notation for very large/small
/// magnitudes, `"0"` for `-0`, `"Infinity"`); Rust `{}` on `f64` uses
/// shortest round-trip decimal without exponentials and `"-0"`/`"inf"`.
/// The observed coordinate domain is finite pixel-scale signature values
/// (`:489-492` `mouseToSignatureCoords`) where both agree; divergence
/// outside that domain is recorded, not fabricated.
///
/// No DOM, no canvas, no FFI, no panic on any input. Queue note:
/// canonical name `buildSmoothPath` covers 1 original position (Q0440).
#[must_use]
pub fn build_smooth_path(points: &[(f64, f64)]) -> Option<String> {
    let Some(&(x0, y0)) = points.first() else {
        // Empty input: the original dereferences points[0] → TypeError.
        // Error channel (None), not a fabricated recovery path.
        return None;
    };
    let mut parts: Vec<String> = Vec::new();
    parts.push(format!("M{x0} {y0}"));
    let rest: Vec<(f64, f64)> = points.iter().copied().skip(1).collect();
    for window in rest.windows(2) {
        // windows(2) yields exactly two-element slices; the if-let keeps
        // the pattern refutable-safe without indexing panics.
        if let [pi, pj] = window {
            let mid_x = (pi.0 + pj.0) / 2.0;
            let mid_y = (pi.1 + pj.1) / 2.0;
            parts.push(format!(" Q{} {} {} {}", pi.0, pi.1, mid_x, mid_y));
        }
    }
    if let Some(&(last_x, last_y)) = rest.last() {
        parts.push(format!(" L{last_x} {last_y}"));
    }
    Some(parts.concat())
}

/// Opaque carrier of the observed `currentSignaturePath` value
/// (`ZenBoostShareDialog.mjs:411` assigns an SVG path element created by
/// `:409-410`; `:422-423` tests it for truthiness). The DOM element shape
/// is not observed at these positions — opaque carrier (B026
/// `ArcAnimationElement` precedent); nothing fabricated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignaturePath;

/// Opaque carrier of one observed `points` entry. Observed usage: last
/// entry read at `:426` (`this.points[this.points.length - 1]`) and fed to
/// `distance(coords, last) > 2` (`:427`); the coordinate shape is not
/// observed at the reset position — opaque carrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignaturePoint;

/// Pure carrier of the observed signature-canvas state fields (the
/// `this.*` fields this file's other units already model as pure data):
/// `currentSignaturePath` (assigned `:411`, tested `:422`, reset `:417`)
/// and `points` (appended `:427`, read `:426`, reset `:418`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignatureState {
    /// Observed field `currentSignaturePath` (`:411`, `:417`, `:422`).
    pub current_signature_path: Option<SignaturePath>,
    /// Observed field `points` (`:418`, `:426-427`).
    pub points: Vec<SignaturePoint>,
}

/// Clean-room `signatureMouseUp()` (`ZenBoostShareDialog.mjs:416-419`,
/// Q0436).
///
/// Original body: `this.currentSignaturePath = null; this.points = [];` —
/// two field resets, no return, no guard. Observed call site `:371`
/// (`mouseup` listener, called as `this.signatureMouseUp()`).
///
/// Recorded divergence (unobservable at the call site): JS `= []` replaces
/// the array reference; Rust `clear()` empties in place — the observable
/// contract (field `None`, points empty afterwards) is identical; old-array
/// reference identity does not exist in the Rust model. No DOM, no FFI,
/// no panic.
pub fn signature_mouse_up(state: &mut SignatureState) {
    state.current_signature_path = None;
    state.points.clear();
}
