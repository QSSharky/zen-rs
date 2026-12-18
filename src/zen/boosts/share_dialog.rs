// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use crate::zen::spaces::color_compositing::js_round;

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

// --- B253: the ShareDialog trio (Q0443/Q0445/Q0427)
// --- (user-confirmed «Share-трио + receiveBoost»; the Q0564 leg lives in
// --- manager_ops.rs).

/// JS `Math.max`: NaN poisons the result. Rust `f64::max` returns the
/// non-NaN operand instead — the divergence is modeled away here (the
/// `js_min` sibling precedent — `src/zen/welcome/startup.rs:285`).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// JS `Math.min`: NaN poisons the result — the `js_max` sibling
/// (`src/zen/welcome/startup.rs:285` precedent).
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// Clean-room port: the pointer-to-SVG coordinate mapper
/// (`mouseToSignatureCoords(event)` — `src/zen/boosts/ZenBoostShareDialog.mjs:483`,
/// Q0443 — size 12, SYNC): `const svg = this.$(".zbs-signature"); const rect =
/// svg.getBoundingClientRect(); const [, , width, height] = svg.getAttribute
/// ("viewBox").split(" ").map(parseFloat); return { x: (event.clientX - rect
/// .left) * (width / rect.width), y: (event.clientY - rect.top) * (height /
/// rect.height) };` — the `$` query and the rect read are HOST-SIDE (the DOM
/// effects host-seam convention — the add_event_listener doc); the DESTRUCTURING
/// QUIRK is port-side: `[, , width, height]` SKIPS the first TWO viewBox parts
/// (the "minX minY" origin pair — probe M2); the split-on-single-space + index
/// selection + the per-part parse are port-side (the parse itself HOST-SIDE —
/// the spaces.rs:606 parseFloat precedent — the seam receives the raw part
/// strings); a MISSING part (a short viewBox) models JS `parseFloat(undefined)`
/// = NaN (probe M5); the double-space split keeps the EMPTY part → the host
/// parse of "" yields NaN (probe M6); the arithmetic is IEEE f64 (zero rect
/// width → Infinity, probe M7; 0×Infinity → NaN, probe M7b). The signature
/// family sibling: `distance` (:141 DONE) + `signature_mouse_up` (:201 DONE).
#[allow(clippy::too_many_arguments)]
pub fn mouse_to_signature_coords(
    client_x: f64,
    client_y: f64,
    rect_left: f64,
    rect_top: f64,
    rect_width: f64,
    rect_height: f64,
    view_box: &str,
    parse_part: impl Fn(&str) -> f64,
) -> (f64, f64) {
    // JS: const [, , width, height] = svg.getAttribute("viewBox").split(" ")
    //     .map(parseFloat); — the destructuring SKIPS parts 0/1 (probe M2);
    // a missing part → JS parseFloat(undefined) = NaN (probe M5).
    let parts: Vec<&str> = view_box.split(' ').collect();
    let width = parts.get(2).map(|p| parse_part(p)).unwrap_or(f64::NAN);
    let height = parts.get(3).map(|p| parse_part(p)).unwrap_or(f64::NAN);
    // JS: x: (event.clientX - rect.left) * (width / rect.width) — the
    // offset-then-scale arithmetic (probe M1/M3/M4).
    let x = (client_x - rect_left) * (width / rect_width);
    let y = (client_y - rect_top) * (height / rect_height);
    (x, y)
}

/// Clean-room port: the right-pane button handler
/// (`onRightPaneButtonClick(event)` — `src/zen/boosts/ZenBoostShareDialog.mjs:504`,
/// Q0445 — size 15, SYNC): `if (!this.isPaneFlipped) { this.$
/// ("#zbs-screenshot-menu").openPopup(event.currentTarget, "after_end", 0, 4);
/// return; } if (this.hasSignature) { this.resetSignature(); }
/// this.updatePaneButtonStyle();` — the GUARD is the pane-flip state (the
/// member read is CALLER-SIDE); the NOT-flipped path opens the screenshot menu
/// popup and RETURNS EARLY (the updatePaneButtonStyle leg does NOT run on that
/// path — probe P1); the openPopup literals are VERBATIM PORT-SIDE (the
/// placement "after_end" + the offsets 0/4 — probe P4; the anchor =
/// `event.currentTarget` rides as the u64 handle — the observe/subject
/// convention); the flipped path runs the CONDITIONAL resetSignature (the
/// hasSignature member read — the Q0439 queued method = a SEAM, probe P2/P3)
/// then the UNCONDITIONAL updatePaneButtonStyle (the Q0446 queued method = a
/// SEAM).
pub fn on_right_pane_button_click(
    is_pane_flipped: bool,
    has_signature: bool,
    anchor: u64,
    open_popup: impl FnOnce(u64, &str, i32, i32),
    reset_signature: impl FnOnce(),
    update_pane_button_style: impl FnOnce(),
) {
    // JS: if (!this.isPaneFlipped) { ...openPopup(...); return; } — the
    // guard with the EARLY return (probe P1: the style leg never runs).
    if !is_pane_flipped {
        // JS: this.$("#zbs-screenshot-menu").openPopup(event.currentTarget,
        //     "after_end", 0, 4); — the literals VERBATIM port-side
        // (probe P4); the anchor handle flows (probe P5).
        open_popup(anchor, "after_end", 0, 4);
        return;
    }
    // JS: if (this.hasSignature) { this.resetSignature(); } — the
    // CONDITIONAL leg (probe P2/P3).
    if has_signature {
        reset_signature();
    }
    // JS: this.updatePaneButtonStyle(); — the UNCONDITIONAL trailing leg
    // (the flipped path only — probe P1 early-return).
    update_pane_button_style();
}

/// Clean-room port: the screenshot redraw
/// (`drawScreenshot()` — `src/zen/boosts/ZenBoostShareDialog.mjs:194`, Q0427 —
/// size 18, SYNC): `const canvas = this.$(".zbs-screenshot canvas"); const {
/// snapshot, view } = this; if (!canvas || !snapshot) { return; } const cover =
/// Math.max(canvas.width / snapshot.width, canvas.height / snapshot.height);
/// const width = snapshot.width * cover * view.zoom; const height =
/// snapshot.height * cover * view.zoom; view.x = Math.min(0, Math.max(canvas
/// .width - width, view.x)); view.y = ...; const context = canvas.getContext
/// ("2d"); context.clearRect(0, 0, canvas.width, canvas.height);
/// context.drawImage(snapshot, view.x, view.y, width, height);` — the DISJUNCTIVE
/// guard (`!canvas || !snapshot` — either missing → SILENT return — probe
/// D1/D2; the presence flags are the `$` query / member reads, CALLER-SIDE);
/// the cover-scale math is port-side with the JS NaN-POISONING max/min (the
/// `js_max`/`js_min` helpers — Rust `f64::max/min` return the non-NaN operand
/// instead, the divergence modeled away — the startup.rs:285 precedent; probe
/// D9/D10); the view.x/view.y CLAMP is port-side (`Math.min(0, Math.max
/// (canvas.dim - dim, view.dim))` — the offset slides, never past its edges —
/// probe D5/D5b/D6); the MUTATED view translations are RETURNED as the
/// written pair (the B251 written-state convention; `None` = the guard path);
/// the clearRect-before-drawImage ORDER is port-side (probe D8); drawImage
/// receives the WRITTEN (clamped) translations (probe D4/D9); the canvas
/// context legs are HOST SEAMS (the DOM effects convention — the
/// add_event_listener doc).
#[allow(clippy::too_many_arguments)]
pub fn draw_screenshot(
    canvas_present: bool,
    snapshot_present: bool,
    canvas_width: f64,
    canvas_height: f64,
    snapshot_width: f64,
    snapshot_height: f64,
    view_x: f64,
    view_y: f64,
    view_zoom: f64,
    clear_rect: impl FnOnce(f64, f64, f64, f64),
    draw_image: impl FnOnce(f64, f64, f64, f64),
) -> Option<(f64, f64)> {
    // JS: if (!canvas || !snapshot) { return; } — the disjunctive guard
    // (probe D1/D2: silent, NO legs).
    if !canvas_present || !snapshot_present {
        return None;
    }
    // JS: const cover = Math.max(canvas.width / snapshot.width, canvas.height
    //     / snapshot.height); — the NaN-poisoning max (probe D9/D10).
    let cover = js_max(
        canvas_width / snapshot_width,
        canvas_height / snapshot_height,
    );
    // JS: const width = snapshot.width * cover * view.zoom; (height same) —
    // the 0×Infinity = NaN chain matches IEEE (probe D10).
    let width = snapshot_width * cover * view_zoom;
    let height = snapshot_height * cover * view_zoom;
    // JS: view.x = Math.min(0, Math.max(canvas.width - width, view.x)); — the
    // clamp pair per axis (probe D5/D5b/D6).
    let next_x = js_min(0.0, js_max(canvas_width - width, view_x));
    let next_y = js_min(0.0, js_max(canvas_height - height, view_y));
    // JS: context.clearRect(0, 0, canvas.width, canvas.height); — FIRST
    // canvas leg (probe D8 order).
    clear_rect(0.0, 0.0, canvas_width, canvas_height);
    // JS: context.drawImage(snapshot, view.x, view.y, width, height); — the
    // WRITTEN translations flow (probe D4/D9).
    draw_image(next_x, next_y, width, height);
    // The written-state return (the B251 convention): the mutated view
    // translations for the host to apply.
    Some((next_x, next_y))
}

// --- B254: the ReceiveDialog pair (Q0421/Q0420)
// --- (user-confirmed «Easy-квартет»; share_dialog.rs hosts BOTH dialogs —
// --- the B245 precedent, observe Q0418).

/// Clean-room port: the info-button handler
/// (`onBoostInfoButtonPressed(event)` — `src/zen/boosts/ZenBoostReceiveDialog.mjs:146`,
/// Q0421 — size 12, SYNC): `this.$("#zen-boost-receive-info-panel")
/// .openPopup(event.currentTarget, "end_before", 4, 0, false, false, event);`
/// — the SINGLE openPopup leg; the `$` selector is HOST-SIDE (the DOM
/// effects host-seam convention — the B253 on_right_pane_button_click
/// sibling); the openPopup literals are VERBATIM PORT-SIDE — the placement
/// "end_before" (the doc comment: "To the right of the button, flipping to
/// the left when there is no room") + the offsets 4/0 (the ORDER: x=4
/// FIRST, y=0 SECOND — the B253 sibling's 0/4 is the MIRROR, probe I3) +
/// the TWO false flags (probe I4); the anchor = `event.currentTarget` and
/// the trailing `event` object ride as the u64 handles (the observe/
/// subject convention; probe I1/I5).
pub fn on_boost_info_button_pressed(
    anchor: u64,
    event_handle: u64,
    open_popup: impl FnOnce(u64, &str, i32, i32, bool, bool, u64),
) {
    // JS: this.$("#zen-boost-receive-info-panel").openPopup(event.currentTarget,
    //     "end_before", 4, 0, false, false, event); — the literals VERBATIM
    // port-side (probe I2/I3/I4); the handles flow (probe I1/I5).
    open_popup(anchor, "end_before", 4, 0, false, false, event_handle);
}

/// Clean-room port: the dialog Get-button handler
/// (`onGetPressed()` — `src/zen/boosts/ZenBoostReceiveDialog.mjs:123`, Q0420
/// — size 17, SYNC): `const { domain, name: boostName, boostData } =
/// this.shared; const manager = lazy.gZenBoostsManager; const boost =
/// manager.createNewBoost(domain); if (!boost) { return; } boost.boostEntry
/// .boostData = manager.boostDataFromShared(boostData, boostName); manager
/// .saveBoostToStore(boost); manager.makeBoostActiveForDomain(domain, boost
/// .id); this.openerWindow.gZenUIManager?.showToast("zen-boost-received
/// -toast"); this.args.added = true;` — the THREE-state destructured shared
/// members ride as RAW parameters (the B249 load-position precedent; the
/// `lazy.gZenBoostsManager` ambient is HOST-SIDE); the falsy-boost GUARD
/// (`!boost` → EARLY return — the create leg alone — probe G2/G2b) with the
/// create seam host-wiring the Q0537 DONE create_new_boost; the conversion
/// leg (Q0565 queued boostDataFromShared = a SEAM) runs BEFORE the
/// assignment (the object write `boost.boostEntry.boostData = converted` =
/// the assign seam — the ORDER is the port-side witness, probe G7); the
/// save leg host-wires the DONE save_boost_to_store; the active leg (Q0545
/// queued makeBoostActiveForDomain = a SEAM — the host reads `boost.id`
/// from the handle internally); the toast l10n id VERBATIM PORT-SIDE (the
/// `gZenUIManager?.` optional-chain is HOST-SIDE — the B252
/// on_share_boost_pressed precedent); the FINAL leg `this.args.added = true`
/// is the dialog args OUT-PARAM write (the B253 receiveBoost sibling READS
/// it after the await — the lifecycle closes; the seam model).
#[allow(clippy::too_many_arguments)]
pub fn on_get_pressed(
    domain: &str,
    boost_name: &str,
    boost_data: u64,
    create_new_boost: impl FnOnce(&str) -> Option<u64>,
    boost_data_from_shared: impl FnOnce(u64, &str) -> u64,
    assign_boost_data: impl FnOnce(u64, u64),
    save_boost_to_store: impl FnOnce(u64),
    make_boost_active_for_domain: impl FnOnce(&str, u64),
    show_toast: impl FnOnce(&str),
    set_args_added: impl FnOnce(),
) {
    // JS: const boost = manager.createNewBoost(domain); if (!boost) { return; }
    // — the falsy guard with the EARLY return (probe G2/G2b; the Q0537
    // DONE port host-wired).
    let boost = match create_new_boost(domain) {
        Some(boost) => boost,
        None => return,
    };
    // JS: boost.boostEntry.boostData = manager.boostDataFromShared(boostData,
    //     boostName); — the conversion (Q0565 queued = seam) FIRST, then the
    // assignment (the object write = seam — the order witness, probe G5/G7).
    let converted = boost_data_from_shared(boost_data, boost_name);
    assign_boost_data(boost, converted);
    // JS: manager.saveBoostToStore(boost); — the DONE port host-wired.
    save_boost_to_store(boost);
    // JS: manager.makeBoostActiveForDomain(domain, boost.id); — the Q0545
    // queued method = a seam (the host reads boost.id from the handle).
    make_boost_active_for_domain(domain, boost);
    // JS: this.openerWindow.gZenUIManager?.showToast("zen-boost-received-
    //     toast"); — the optional-chain HOST-SIDE; the l10n id VERBATIM
    // port-side (probe G3).
    show_toast("zen-boost-received-toast");
    // JS: this.args.added = true; — the dialog args OUT-PARAM write (the
    // B253 receiveBoost sibling reads it — the lifecycle closes; probe G4).
    set_args_added();
}

// --- B255: the ShareDialog dom trio (Q0444/Q0440/Q0434)
// --- (user-confirmed «Share-трио + requestDraw»; the B253 «Share-трио»
// --- precedent — the SAME module/family, сёстры DONE в этом файле).

/// Clean-room port: the left-pane button handler
/// (`onLeftPaneButtonClick()` — `src/zen/boosts/ZenBoostShareDialog.mjs:498`,
/// Q0444 — size 5, SYNC): `this.isPaneFlipped = !this.isPaneFlipped;
/// this.$(".zbs-pane").setAttribute("flipped", this.isPaneFlipped);
/// this.updatePaneButtonStyle();` — the FLIP toggle is PORT-SIDE logic (the
/// B253 on_right_pane_button_click SIBLING reads the SAME state — the
/// mirror pair: the right button branches on it, the left flips it); the
/// setAttribute VALUE is the NEW state (the assignment precedes the read —
/// the order witness, probe L3); the attribute name «flipped» VERBATIM
/// PORT-SIDE; the `$` selector is HOST-SIDE (the pane handle rides as u64 —
/// the on_boost_info_button_pressed precedent); updatePaneButtonStyle is a
/// SEAM (the Q0446 queued method — the host wires it; probe L4/L5); the
/// WRITTEN-STATE return (the B251 convention): the new flip state for the
/// host to store (the right-button sibling reads it back).
pub fn on_left_pane_button_click(
    is_pane_flipped: bool,
    pane: u64,
    set_attribute: impl FnOnce(u64, &str, bool),
    update_pane_button_style: impl FnOnce(),
) -> bool {
    // JS: this.isPaneFlipped = !this.isPaneFlipped; — the toggle (probe
    // L1/L2).
    let next = !is_pane_flipped;
    // JS: this.$(".zbs-pane").setAttribute("flipped", this.isPaneFlipped);
    // — the NEW state rides (probe L3); the literal VERBATIM port-side.
    set_attribute(pane, "flipped", next);
    // JS: this.updatePaneButtonStyle(); — LAST leg, UNCONDITIONAL (probe
    // L4; the Q0446 queued method = seam).
    update_pane_button_style();
    // The written-state return (the B251 convention): the new flip state.
    next
}

/// Clean-room port: the signature length reader
/// (`getSignatureLength()` — `src/zen/boosts/ZenBoostShareDialog.mjs:457`,
/// Q0440 — size 7, SYNC): `let longest = 0; for (const path of
/// this.doc.querySelectorAll(".zbs-signature path")) { longest = Math.max
/// (longest, path.getTotalLength()); } return Math.round(longest);` — the
/// fold SEED 0 is PORT-SIDE (the negatives are clamped by the seed — probe
/// G3/G3b); the JS NaN-POISONING max is the local `js_max` helper (the
/// draw_screenshot sibling precedent — Rust `f64::max` returns the non-NaN
/// operand instead, the divergence modeled away; probe G4); the
/// «.zbs-signature path» selector is HOST-SIDE (the path COUNT + the
/// per-index length ride as the seam — the for_each element-count precedent,
/// `zap_overlay_ops.rs:48`); `Math.round` mirrors the JS semantics via the
/// crate-wide `js_round` helper (the color_compositing.rs:26 precedent —
/// Rust `f64::round` diverges on ties; probe G5).
pub fn get_signature_length(
    path_count: usize,
    mut get_total_length: impl FnMut(usize) -> f64,
) -> f64 {
    // JS: let longest = 0; — the fold seed (probe G3).
    let mut longest = 0.0;
    // JS: for (const path of this.doc.querySelectorAll(...)) { longest =
    //     Math.max(longest, path.getTotalLength()); } — the fold in NodeList
    // order (probe G6); the NaN-poisoning max (probe G4).
    for i in 0..path_count {
        longest = js_max(longest, get_total_length(i));
    }
    // JS: return Math.round(longest); — the JS rounding semantics (probe G5).
    js_round(longest)
}

/// Clean-room port: the signature initializer
/// (`initSignature()` — `src/zen/boosts/ZenBoostShareDialog.mjs:369`, Q0434
/// — size 10, SYNC): `const svg = this.$(".zbs-signature"); this.doc
/// .addEventListener("mouseup", () => this.signatureMouseUp()); svg
/// .addEventListener("mousedown", event => this.signatureMouseDown(event));
/// svg.addEventListener("mousemove", event => this.signatureMouseMove(event));
/// this.win.requestAnimationFrame(() => { const rect = svg.getBoundingClientRect
/// (); svg.setAttribute("viewBox", `0 0 ${rect.width} ${rect.height}`); });`
/// — the THREE registrations in order (probe I1) with the TWO targets kept
/// apart — mouseup rides on DOC, mousedown/mousemove on SVG (the target
/// witness, probe I2/I6); the THREE event literals VERBATIM PORT-SIDE
/// (probe I3); the mouseup body is the NO-ARG passthrough (the Q0437 DONE
/// port — the host wires it), mousedown/mousemove are the EVENT-HANDLE
/// passthroughs (the Q0436/Q0438 queued methods = seams); the rAF schedule
/// leg precedes the callback body (probe I5 — the folders_ops rAF precedent,
/// `folders_ops.rs:87`: the Box<dyn FnOnce> modelling); the viewBox template
/// «0 0 ${w} ${h}» VERBATIM PORT-SIDE (probe I4). The passthrough
/// wrappers below are the ORIGINAL arrow witnesses (`() => this
/// .signatureMouseUp()` etc.) — clippy's redundant-closure lint is
/// silenced so the witnesses stay (the B252 #[allow] precedent).
#[allow(clippy::too_many_arguments)]
#[allow(clippy::redundant_closure)]
pub fn init_signature(
    svg: u64,
    doc: u64,
    signature_mouse_up: impl FnOnce() + 'static,
    signature_mouse_down: impl FnOnce(u64) + 'static,
    signature_mouse_move: impl FnOnce(u64) + 'static,
    add_doc_mouseup_listener: impl FnOnce(u64, &str, Box<dyn FnOnce() + 'static>),
    mut add_svg_mouse_listener: impl FnMut(u64, &str, Box<dyn FnOnce(u64) + 'static>),
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    get_bounding_client_rect: impl FnOnce(u64) -> (f64, f64) + 'static,
    set_viewbox_attribute: impl FnOnce(u64, &str) + 'static,
) {
    // JS: this.doc.addEventListener("mouseup", () => this.signatureMouseUp
    //     ()); — the mouseup rides on DOC (probe I2), the no-arg body
    // (probe I3; the Q0437 DONE port host-wired).
    add_doc_mouseup_listener(doc, "mouseup", Box::new(move || signature_mouse_up()));
    // JS: svg.addEventListener("mousedown", event => this.signatureMouseDown
    //     (event)); — the SVG target + the event passthrough (probe I6).
    add_svg_mouse_listener(
        svg,
        "mousedown",
        Box::new(move |event| signature_mouse_down(event)),
    );
    // JS: svg.addEventListener("mousemove", event => this.signatureMouseMove
    //     (event)); — the SAME seam, the SECOND literal (probe I3).
    add_svg_mouse_listener(
        svg,
        "mousemove",
        Box::new(move |event| signature_mouse_move(event)),
    );
    // JS: this.win.requestAnimationFrame(() => { ... }); — the schedule leg
    // FIRST (probe I5; the folders_ops Box precedent).
    request_animation_frame(Box::new(move || {
        // JS: const rect = svg.getBoundingClientRect();
        let (width, height) = get_bounding_client_rect(svg);
        // JS: svg.setAttribute("viewBox", `0 0 ${rect.width} ${rect.height}`
        //     ); — the template VERBATIM port-side (probe I4).
        set_viewbox_attribute(svg, &format!("0 0 {width} {height}"));
    }));
}

// --- B257: the lifecycle quartet continues here (Q0432+Q0435 — the
// --- screenshot/share family; Q0574+Q0585 went to selector_ops.rs).

/// Clean-room port: the screenshot-hiding toggle (`setScreenshotHidden
/// (hidden)` — `src/zen/boosts/ZenBoostShareDialog.mjs:292`, Q0432 —
/// size 5, SYNC): `this.hideScreenshot = hidden; this.$(".zbs-card")
/// .toggleAttribute("screenshot-hidden", hidden); this.$("#zbs-hide
/// -screenshot").setAttribute("checked", String(hidden));` — the THREE
/// legs in source order (probe S1): the field write FIRST (probe S5 —
/// the seam carries the host's hideScreenshot write); the toggle
/// attribute — the force flag rides as the BOOL (probe S4 — NOT the
/// stringified form); the checked attribute — the `String(hidden)`
/// COERCION is PORT-SIDE ("true"/"false" strings — the B256 zap-button
/// sibling); the TWO selectors resolve HOST-SIDE (the handles ride as
/// parameters — the on_left_pane_button_click pane precedent); the
/// «screenshot-hidden» + «checked» literals VERBATIM (probe S3/S6).
pub fn set_screenshot_hidden(
    hidden: bool,
    card: u64,
    checkbox: u64,
    set_hide_screenshot: impl FnOnce(bool),
    toggle_attribute: impl FnOnce(u64, &str, bool),
    set_attribute: impl FnOnce(u64, &str, &str),
) {
    // JS: this.hideScreenshot = hidden; — the field write FIRST (probe S5).
    set_hide_screenshot(hidden);
    // JS: this.$(".zbs-card").toggleAttribute("screenshot-hidden",
    //     hidden); — the force flag BOOL (probe S4); the literal VERBATIM.
    toggle_attribute(card, "screenshot-hidden", hidden);
    // JS: this.$("#zbs-hide-screenshot").setAttribute("checked",
    //     String(hidden)); — the coercion PORT-SIDE (probe S2); the
    // literal VERBATIM (probe S6).
    set_attribute(checkbox, "checked", if hidden { "true" } else { "false" });
}

/// Clean-room struct: the serialized-signature carrier — the JS object
/// literal `{ viewBox, paths }` shape (the Q0435 return); the `viewBox`
/// key maps to the snake_case `view_box` field (the JS key rides in the
/// HOST serialization).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SerializedSignature {
    pub view_box: Option<String>,
    pub paths: Vec<String>,
}

/// Clean-room port: the signature serializer (`serializeSignature()` —
/// `src/zen/boosts/ZenBoostShareDialog.mjs:384`, Q0435 — size 13,
/// SYNC): `if (!this.hasSignature) { return null; } const svg = this
/// .$(".zbs-signature"); const paths = [...svg.querySelectorAll("path")]
/// .map(path => path.getAttribute("d")).filter(Boolean); if
/// (!paths.length) { return null; } return { viewBox: svg
/// .getAttribute("viewBox"), paths };` — the TWO guards (probe Z1/Z2:
/// the hasSignature flag FIRST — SILENT, no query legs; the empty-
/// paths SECOND — after the filter); the querySelectorAll +
/// map(getAttribute("d")) chain rides as ONE seam returning the Option
/// carriers (the getAttribute-null shape — probe Z3); the `filter
/// (Boolean)` drops null AND "" PORT-SIDE (the falsy semantics — probe
/// Z3/Z6); the viewBox read runs AFTER the second guard (probe Z5 —
/// the object-literal evaluation order); the svg selector resolves
/// HOST-SIDE (the handle parameter).
pub fn serialize_signature(
    has_signature: bool,
    svg: u64,
    get_path_attributes: impl FnOnce(u64) -> Vec<Option<String>>,
    get_view_box: impl FnOnce(u64) -> Option<String>,
) -> Option<SerializedSignature> {
    // JS: if (!this.hasSignature) { return null; } — the FIRST guard,
    // SILENT (probe Z1).
    if !has_signature {
        return None;
    }
    // JS: const paths = [...svg.querySelectorAll("path")].map(path =>
    //     path.getAttribute("d")).filter(Boolean); — the chain ONE seam;
    // the filter Boolean drops null AND "" (probe Z3).
    let paths: Vec<String> = get_path_attributes(svg)
        .into_iter()
        .flatten()
        .filter(|d| !d.is_empty())
        .collect();
    // JS: if (!paths.length) { return null; } — the SECOND guard
    // (probe Z2/Z6).
    if paths.is_empty() {
        return None;
    }
    // JS: return { viewBox: svg.getAttribute("viewBox"), paths }; — the
    // viewBox read AFTER the guard (probe Z5); the null shape rides
    // (getAttribute returns null — NEVER fabricated).
    let view_box = get_view_box(svg);
    Some(SerializedSignature { view_box, paths })
}
