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

/// Clean-room `get boostData()` accessor chain. Original `src/zen/boosts/ZenBoostShareDialog.mjs:62-64`
/// details: FUNCTIONS.md (boost_data).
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

/// Clean-room `addEventListener` registrations of the drag-pan block. Original `src/zen/boosts/ZenBoostShareDialog.mjs:264` (Q0390,Q0391)
/// details: archive/FINDINGS_early_per_function.md.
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

/// Clean-room `distance(a, b)`. Original `src/zen/boosts/ZenBoostShareDialog.mjs:479-481`
/// details: FUNCTIONS.md (distance).
#[must_use]
pub fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Clean-room `buildSmoothPath(points)`. Original `src/zen/boosts/ZenBoostShareDialog.mjs:465-478`: builds an SVG (Q0440)
/// details: archive/FINDINGS_batches_B033.md.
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

/// Clean-room `signatureMouseUp()` (`ZenBoostShareDialog.mjs:416-419`, Q0436)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn signature_mouse_up(state: &mut SignatureState) {
    state.current_signature_path = None;
    state.points.clear();
}
