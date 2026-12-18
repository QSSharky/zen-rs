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
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DragPointerEvent {
    /// The `"mousedown"` registration on the canvas (`:264-271`, Q0430)
    /// carrying the event's button state (`event.button`, `:265`) and the
    /// pointer position (`event.clientX`/`event.clientY`, `:269`).
    MouseDown {
        button: u16,
        client_x: f64,
        client_y: f64,
    },
    /// The `"mousemove"` registration on the document (`:272-280`, Q0431)
    /// carrying the pointer position (`event.clientX`/`event.clientY`,
    /// `:276-278`); the drag-presence guard (`:273-275`) reads the
    /// closure state, not the event.
    MouseMove { client_x: f64, client_y: f64 },
}

/// Pure data carrier of the observed pan-block closure state: the `drag`
/// anchor (`let drag = null`, `:263`; the anchor object `{ x, y }` is
/// assigned `:269` and re-assigned `:278`; reset `null` only at mouseup
/// `:281-284`, a separate queue position) and the view translations
/// `view.x`/`view.y` (panned `:276-277`). `view.zoom` and the canvas
/// geometry are separate positions — not fabricated here.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanState {
    /// Observed `view.x` translation (`:276`).
    pub view_x: f64,
    /// Observed `view.y` translation (`:277`).
    pub view_y: f64,
    /// Observed `drag` anchor: `None` = `null` (`:263`), `Some((x, y))` =
    /// the anchor object (`:269`, `:278`).
    pub drag: Option<(f64, f64)>,
}

/// Disposition of one registered handler invocation for the pan block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragDispatchDisposition {
    /// The handler's guard returns early: `event.button !== 0` (`:265-267`)
    /// or `!drag` (`:273-275`).
    Ignored,
    /// The guard passes and the handler proceeds: mousedown —
    /// `preventDefault()` + drag anchor + `dragging` attribute (`:268-270`);
    /// mousemove — view pan + `drawScreenshot()` (`:276-279`). The DOM
    /// effects are host seams; the state transitions are modeled.
    Proceed,
}

/// Clean-room `addEventListener` registrations of the drag-pan block in
/// `initScreenshotFraming`: `"mousedown"` (`:264-271`, Q0430) and
/// `"mousemove"` (`:272-280`, Q0431). Mousedown: primary button only —
/// sets the drag anchor (`:268-270`). Mousemove: with an anchor, pans the
/// view by the pointer delta times `scale()` (the `:224` canvas ratio) and
/// re-anchors (`:276-278`). The `preventDefault`/attribute/redraw effects
/// are host seams; mouseup `:281-284` is a separate position.
#[must_use]
pub fn add_event_listener(
    state: &mut PanState,
    event: DragPointerEvent,
    scale: f64,
) -> DragDispatchDisposition {
    match event {
        DragPointerEvent::MouseDown {
            button,
            client_x,
            client_y,
        } => {
            if button != 0 {
                return DragDispatchDisposition::Ignored;
            }
            state.drag = Some((client_x, client_y));
            DragDispatchDisposition::Proceed
        }
        DragPointerEvent::MouseMove { client_x, client_y } => {
            let anchor = match state.drag {
                Some(anchor) => anchor,
                None => return DragDispatchDisposition::Ignored,
            };
            state.view_x += (client_x - anchor.0) * scale;
            state.view_y += (client_y - anchor.1) * scale;
            state.drag = Some((client_x, client_y));
            DragDispatchDisposition::Proceed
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

// --- B245: the boost-dialog kill observer (Q0418 + Q0424, identical
// --- bodies in the two dialog classes; the clamp Q0558/Q1245/Q1268/
// --- Q1374 multi-attribution precedent).

/// Clean-room port: the boost-dialog kill observer (`observe (subject,
/// topic)`, `src/zen/boosts/ZenBoostReceiveDialog.mjs:92-96` (Q0418) and
/// `src/zen/boosts/ZenBoostShareDialog.mjs:121-125` (Q0424) — the two
/// dialogs carry the IDENTICAL body and the IDENTICAL KILL_TOPIC literal
/// (ReceiveDialog:11, ShareDialog:17): `if (topic === KILL_TOPIC) {
/// this.win.close(); }`. The topic «zen-boosts-kill-share» is port-owned
/// VERBATIM (FAMILY DIFFERENTIAL vs the Q0455 kill topic «zen-boosts-
/// kill-editor» and the Q0550 update topic «zen-boosts-update» — the
/// three one-liners never share a topic, probe b245_probe.js O4).
/// `subject` is a DEAD PARAMETER — the JS body never reads it (QUIRK —
/// kept as `_subject`, JS-signature fidelity; B226 dead-param precedent,
/// routing_callbacks.rs:113; the call site passes the literal NULL —
/// ReceiveDialog:39; probe O5). `win.close()` is a host seam. NAME
/// COLLISION (recorded — the manager_ops::observe Q0524 precedent): the
/// canonical name `observe` is ALREADY carried by zen::boosts::manager_ops
/// (and zen::mods flat-exports its own) — this port is NOT flat-re-exported;
/// the canonical path is zen::boosts::share_dialog::observe (the test
/// binaries and the audit attribution use exactly that path). Probe
/// b245_probe.js O1–O5.
pub fn observe(_subject: u64, topic: &str, win_close: impl FnOnce()) {
    // JS: if (topic === KILL_TOPIC) { this.win.close(); } — the STRICT
    // equality (probe O3: a case-differing topic does NOT match); the
    // dead `_subject` parameter is the B226 signature-fidelity carry.
    if topic == "zen-boosts-kill-share" {
        win_close();
    }
}
