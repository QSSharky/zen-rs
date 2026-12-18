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

// --- B259: the signature quartet — the drawing family of the Q0437
// --- DONE signatureMouseUp (B253) + the Q0434/Q0435/Q0440 signature
// --- ports (B255/B257); Q0419 drawSignature rides the ReceiveDialog→
// --- share_dialog import-path affinity (the Q0418/Q0420 precedent).

/// Clean-room port: the signature stroke starter (`signatureMouseDown
/// (event)` — `src/zen/boosts/ZenBoostShareDialog.mjs:398`, Q0436 —
/// size 17, SYNC): `if (this.isRemovingSignature) { return; } const svg
/// = this.$(".zbs-signature"); const coords = this.mouseToSignatureCoords
/// (event); this.points = [coords]; const path = this.doc
/// .createElementNS("http://www.w3.org/2000/svg", "path"); path
/// .setAttribute("d", `M${coords.x} ${coords.y}`); path.setAttribute
/// ("fill", "none"); path.setAttribute("stroke-linecap", "round"); path
/// .setAttribute("stroke-linejoin", "round"); svg.appendChild(path);
/// this.currentSignaturePath = path; this.hasSignature = true;
/// this.updatePaneButtonStyle();` — the GUARD is the isRemovingSignature
/// flag (SILENT return, probe S1); the coords leg rides the DONE
/// mouseToSignatureCoords port (the host wires it — the (f64, f64) pair
/// carrier per the DONE distance/build_smooth_path signatures); the
/// points write = the SINGLE-entry array [coords] (probe S6); the SVG
/// namespace URI + «path» tag VERBATIM (probe S3); the «d» template
/// `M${x} ${y}` VERBATIM PORT-SIDE — the number coercion agrees (Rust
/// f64 Display == JS number-to-string for the integer/NaN spreads —
/// probe S2b/S4); the THREE attribute literals VERBATIM (probe S5);
/// the tail: currentSignaturePath write → hasSignature true →
/// updatePaneButtonStyle (the B255 on_left_pane_button_click seam —
/// probe S6b); the null-result THROWS in JS (the host precondition).
/// NAME NOTE: the B255 init_signature carries SAME-NAMED seam parameters
/// (signature_mouse_down/up/move) — the parameter shadow is scoped to
/// those fn bodies (the append_code B254 precedent).
#[allow(clippy::too_many_arguments)]
pub fn signature_mouse_down(
    is_removing_signature: bool,
    svg: u64,
    mouse_to_signature_coords: impl FnOnce() -> (f64, f64),
    set_points: impl FnOnce(&[(f64, f64)]),
    create_element_ns: impl FnOnce(&str, &str) -> u64,
    mut set_attribute: impl FnMut(u64, &str, &str),
    append_child: impl FnOnce(u64, u64),
    set_current_signature_path: impl FnOnce(u64),
    set_has_signature: impl FnOnce(bool),
    update_pane_button_style: impl FnOnce(),
) {
    // JS: if (this.isRemovingSignature) { return; } — the GUARD, SILENT
    // (probe S1).
    if is_removing_signature {
        return;
    }
    // JS: const coords = this.mouseToSignatureCoords(event); — the DONE
    // port (the host wires it; the (f64, f64) pair carrier).
    let coords = mouse_to_signature_coords();
    // JS: this.points = [coords]; — the SINGLE-entry array (probe S6).
    set_points(&[coords]);
    // JS: const path = this.doc.createElementNS("http://www.w3.org/2000/
    //     svg", "path"); — the namespace URI + tag VERBATIM (probe S3).
    let path = create_element_ns("http://www.w3.org/2000/svg", "path");
    // JS: path.setAttribute("d", `M${coords.x} ${coords.y}`); — the
    // template VERBATIM port-side (probe S2b/S4).
    set_attribute(path, "d", &format!("M{} {}", coords.0, coords.1));
    // JS: path.setAttribute("fill", "none"); — VERBATIM (probe S5).
    set_attribute(path, "fill", "none");
    // JS: path.setAttribute("stroke-linecap", "round"); — VERBATIM.
    set_attribute(path, "stroke-linecap", "round");
    // JS: path.setAttribute("stroke-linejoin", "round"); — VERBATIM.
    set_attribute(path, "stroke-linejoin", "round");
    // JS: svg.appendChild(path);
    append_child(svg, path);
    // JS: this.currentSignaturePath = path;
    set_current_signature_path(path);
    // JS: this.hasSignature = true;
    set_has_signature(true);
    // JS: this.updatePaneButtonStyle(); — the B255 seam (probe S6b).
    update_pane_button_style();
}

/// Clean-room port: the signature stroke extender (`signatureMouseMove
/// (event)` — `src/zen/boosts/ZenBoostShareDialog.mjs:421`, Q0438 —
/// size 14, SYNC): `if (!this.currentSignaturePath || this.isRemoving
/// Signature) { return; } const coords = this.mouseToSignatureCoords
/// (event); const last = this.points[this.points.length - 1]; if (!last
/// || this.distance(coords, last) > 2) { this.points.push(coords);
/// this.currentSignaturePath.setAttribute("d", this.buildSmoothPath
/// (this.points)); }` — the DISJUNCTIVE guard (null path OR removing —
/// SILENT, probe V1/V2); the `last` read = the points tail (the
/// (f64, f64) pair carrier — the DONE distance/build_smooth_path
/// signature family); the INNER guard: no last OR distance > 2 — the
/// THRESHOLD 2 literal + the STRICT > (probe V6 boundary: dist == 2 →
/// NO push); the distance leg = the DONE distance port DIRECT (the
/// same-module pure math — hypot); the push + the «d» attribute via
/// the DONE build_smooth_path port DIRECT (the post-push list — the
/// empty-input None branch is UNREACHABLE after the push, the expect
/// documents the JS-throws contract); the points carrier rides as
/// &mut Vec (the B253 signature_mouse_up &mut-carrier precedent).
pub fn signature_mouse_move(
    current_signature_path: Option<u64>,
    is_removing_signature: bool,
    points: &mut Vec<(f64, f64)>,
    mouse_to_signature_coords: impl FnOnce() -> (f64, f64),
    set_attribute: impl FnOnce(u64, &str, &str),
) {
    // JS: if (!this.currentSignaturePath || this.isRemovingSignature) {
    //     return; } — the DISJUNCTIVE guard, SILENT (probe V1/V2).
    if current_signature_path.is_none() || is_removing_signature {
        return;
    }
    // JS: const coords = this.mouseToSignatureCoords(event); — the DONE
    // port (the host wires it).
    let coords = mouse_to_signature_coords();
    // JS: const last = this.points[this.points.length - 1]; — the tail
    // read (copied — the (f64, f64) pair carrier; no lingering borrow).
    let last = points.last().copied();
    // JS: if (!last || this.distance(coords, last) > 2) { — the inner
    // guard: the DONE distance port DIRECT; the threshold 2 + the
    // STRICT > (probe V4/V5/V6).
    let proceed = match last {
        None => true,
        Some(last) => distance(coords, last) > 2.0,
    };
    if proceed {
        // JS: this.points.push(coords);
        points.push(coords);
        // JS: this.currentSignaturePath.setAttribute("d", this
        //     .buildSmoothPath(this.points)); — the DONE build_smooth_path
        // port DIRECT on the POST-push list; the None branch is
        // UNREACHABLE (the push guarantees ≥1 — the JS would THROW on
        // empty; the expect documents the contract).
        let smooth = build_smooth_path(points).expect(
            "build_smooth_path: the points list is non-empty after the push (the JS would THROW on empty input)",
        );
        // The guard passed — the path handle is present (Copy).
        let path =
            current_signature_path.expect("the disjunctive guard passed — the path handle is Some");
        set_attribute(path, "d", &smooth);
    }
}

/// Clean-room port: the signature resetter (`resetSignature()` —
/// `src/zen/boosts/ZenBoostShareDialog.mjs:436`, Q0439 — size 20,
/// SYNC): `if (this.isRemovingSignature) { return; } const svg = this
/// .$(".zbs-signature"); const strokeLength = this.getSignatureLength();
/// svg.style.setProperty("--stroke-length", strokeLength); svg.style
/// .setProperty("--stroke-offset", -strokeLength); svg.classList.add
/// ("zbs-stroke-out"); this.isRemovingSignature = true; this.win
/// .setTimeout(() => { svg.replaceChildren(); this.points = [];
/// this.currentSignaturePath = null; this.hasSignature = false;
/// this.isRemovingSignature = false; svg.classList.remove("zbs-stroke
/// -out"); this.updatePaneButtonStyle(); }, 1000);` — the GUARD
/// (SILENT, probe R1); the strokeLength leg = the Q0440 DONE
/// getSignatureLength port (the host wires it); the TWO CSS property
/// literals VERBATIM («--stroke-length»/«--stroke-offset» — probe R3);
/// the offset = the NEGATION port-side (probe R4); the value coercion:
/// the implicit JS ToString rides PORT-SIDE (the to_string model — the
/// B256 textContent precedent); the class literal «zbs-stroke-out»
/// VERBATIM (probe R5); the removing-flag write BEFORE the setTimeout
/// (probe R6); the setTimeout Box-closure precedent (the B255
/// request_animation_frame/folders_ops — the delay 1000 VERBATIM); the
/// DEFERRED callback: SEVEN legs in source order (replaceChildren →
/// points [] → path null → has false → removing false → classRemove →
/// updateStyle — probe R5).
#[allow(clippy::too_many_arguments)]
pub fn reset_signature(
    is_removing_signature: bool,
    svg: u64,
    get_signature_length: impl FnOnce() -> f64,
    mut set_style_property: impl FnMut(u64, &str, String),
    class_list_add: impl FnOnce(u64, &str),
    set_is_removing_signature: impl FnOnce(bool),
    set_timeout: impl FnOnce(Box<dyn FnOnce() + 'static>, f64),
    replace_children: impl FnOnce(u64) + 'static,
    set_points_empty: impl FnOnce() + 'static,
    set_current_signature_path_null: impl FnOnce() + 'static,
    set_has_signature_false: impl FnOnce() + 'static,
    set_is_removing_signature_reset: impl FnOnce() + 'static,
    class_list_remove: impl FnOnce(u64, &str) + 'static,
    update_pane_button_style: impl FnOnce() + 'static,
) {
    // JS: if (this.isRemovingSignature) { return; } — the GUARD, SILENT
    // (probe R1).
    if is_removing_signature {
        return;
    }
    // JS: const strokeLength = this.getSignatureLength(); — the Q0440
    // DONE port (the host wires it).
    let stroke_length = get_signature_length();
    // JS: svg.style.setProperty("--stroke-length", strokeLength); — the
    // literal VERBATIM; the implicit ToString coercion port-side.
    set_style_property(svg, "--stroke-length", stroke_length.to_string());
    // JS: svg.style.setProperty("--stroke-offset", -strokeLength); —
    // the NEGATION port-side (probe R4).
    set_style_property(svg, "--stroke-offset", (-stroke_length).to_string());
    // JS: svg.classList.add("zbs-stroke-out"); — VERBATIM (probe R5).
    class_list_add(svg, "zbs-stroke-out");
    // JS: this.isRemovingSignature = true; — BEFORE the setTimeout
    // (probe R6).
    set_is_removing_signature(true);
    // JS: this.win.setTimeout(() => { ... }, 1000); — the Box-closure
    // precedent (the B255 rAF/folders_ops); the delay VERBATIM.
    set_timeout(
        Box::new(move || {
            // JS: svg.replaceChildren(); — FIRST deferred leg.
            replace_children(svg);
            // JS: this.points = [];
            set_points_empty();
            // JS: this.currentSignaturePath = null;
            set_current_signature_path_null();
            // JS: this.hasSignature = false;
            set_has_signature_false();
            // JS: this.isRemovingSignature = false;
            set_is_removing_signature_reset();
            // JS: svg.classList.remove("zbs-stroke-out"); — VERBATIM.
            class_list_remove(svg, "zbs-stroke-out");
            // JS: this.updatePaneButtonStyle(); — LAST deferred leg.
            update_pane_button_style();
        }),
        1000.0,
    );
}

/// Clean-room port: the signature redrawer (`drawSignature({ viewBox,
/// paths })` — `src/zen/boosts/ZenBoostReceiveDialog.mjs:103`, Q0419 —
/// size 15, SYNC): `const svg = this.$(".zbs-signature"); svg
/// .setAttribute("viewBox", viewBox); for (const d of paths) { const
/// path = this.doc.createElementNS("http://www.w3.org/2000/svg", "path");
/// path.setAttribute("d", d); path.setAttribute("fill", "none"); path
/// .setAttribute("stroke-linecap", "round"); path.setAttribute("stroke
/// -linejoin", "round"); svg.appendChild(path); }` — the ReceiveDialog
/// port rides the share_dialog import-path affinity (the Q0418/Q0420
/// precedent); the parameter is the Q0435 SerializedSignature CARRIER
/// (the JSDoc type { viewBox, paths } — the serialize→draw producer/
/// consumer pair); the «viewBox» attribute FIRST (probe D1); the NULL
/// viewBox coercion: the DOM ToString of null → the «null» STRING —
/// modeled PORT-SIDE (the unwrap_or quirk — FINDINGS); the per-path
/// SIX-leg block in source order (ns → d → fill → linecap → linejoin →
/// append — probe D2); the SVG namespace URI + «path» VERBATIM (probe
/// D3); the attribute literals VERBATIM (probe D4); the empty paths →
/// the viewBox leg ONLY (probe D6).
pub fn draw_signature(
    signature: &SerializedSignature,
    svg: u64,
    mut create_element_ns: impl FnMut(&str, &str) -> u64,
    mut set_attribute: impl FnMut(u64, &str, &str),
    mut append_child: impl FnMut(u64, u64),
) {
    // JS: svg.setAttribute("viewBox", viewBox); — the null→«null» DOM
    // ToString coercion modeled PORT-SIDE (probe D1/D5).
    set_attribute(
        svg,
        "viewBox",
        signature.view_box.as_deref().unwrap_or("null"),
    );
    // JS: for (const d of paths) {
    for d in &signature.paths {
        // JS: const path = this.doc.createElementNS("http://www.w3.org/
        //     2000/svg", "path"); — VERBATIM (probe D3).
        let path = create_element_ns("http://www.w3.org/2000/svg", "path");
        // JS: path.setAttribute("d", d);
        set_attribute(path, "d", d);
        // JS: path.setAttribute("fill", "none"); — VERBATIM (probe D4).
        set_attribute(path, "fill", "none");
        // JS: path.setAttribute("stroke-linecap", "round"); — VERBATIM.
        set_attribute(path, "stroke-linecap", "round");
        // JS: path.setAttribute("stroke-linejoin", "round"); — VERBATIM.
        set_attribute(path, "stroke-linejoin", "round");
        // JS: svg.appendChild(path);
        append_child(svg, path);
    }
}

// --- B263: the ShareDialog pane-button pair (Q0446 + Q0447 —
// --- user-confirmed «ShareDialog-пара»); the LAMBDA-first-class
// --- convention — describe (:527, the arrow INSIDE
// --- updatePaneButtonStyle :524) rides as its OWN port, not folded.

/// Clean-room port: `describe(button, icon, l10nId)` —
/// `src/zen/boosts/ZenBoostShareDialog.mjs:527` (Q0447 — size 4, SYNC):
/// the arrow function INSIDE updatePaneButtonStyle (Q0446) — the
/// LAMBDA becomes a FIRST-CLASS port (no folding — the pair
/// convention; #11 the first non-skip queue head). The TWO legs in
/// source order: `button.setAttribute("icon", icon)` then
/// `this.doc.l10n.setAttributes(button, l10nId)`; the ATTRIBUTE NAME
/// «icon» VERBATIM PORT-SIDE (it lives INSIDE the lambda — NOT a
/// parameter; the icon VALUE rides as the parameter through the seam);
/// NO truthiness gate (the empty strings flow VERBATIM — probe D5).
/// The Q0446 side rides this port through the FnMut describe seam
/// (the move-semantics witness — the E0382/Q0461 precedent: the host
/// wires the port into the seam; fresh recording closures inside).
/// Pins from probe b263_probe.js D1–D7 (Node v24 host-language
/// reimplementation; NOT original-code runs).
pub fn describe(
    button: u64,
    icon: &str,
    l10n_id: &str,
    set_attribute: impl FnOnce(u64, &str, &str),
    set_l10n_attributes: impl FnOnce(u64, &str),
) {
    // JS: button.setAttribute("icon", icon); — the attribute name
    //   «icon» VERBATIM PORT-SIDE (inside the lambda — probe D2); the
    //   icon VALUE flows through the seam (probe D3).
    set_attribute(button, "icon", icon);
    // JS: this.doc.l10n.setAttributes(button, l10nId); — the l10n id
    //   rides as the PARAMETER through the seam (probe D4).
    set_l10n_attributes(button, l10n_id);
}

/// Clean-room port: `updatePaneButtonStyle()` —
/// `src/zen/boosts/ZenBoostShareDialog.mjs:524` (Q0446 — size 21, SYNC):
/// the pane-button styler — `right.removeAttribute("disabled")` FIRST
/// (leg 0), then the isPaneFlipped BRANCH with the EARLY RETURN
/// (not-flipped: describe ×2 — signature/menu — and RETURN; flipped:
/// describe right-remove, then has_signature ? describe left-check :
/// describe left-back + `right.setAttribute("disabled", "true")` LAST —
/// probe U1/U2/U3/U5/U6). The 5 icon literals + 5 l10n id literals
/// VERBATIM PORT-SIDE (probe U4 — across the runs). The left/right
/// querySelector HOST-SIDE (the init_color_picker B256 precedent —
/// the handles ride as PARAMETERS; the selectors «.zbs-pane-left»/
/// «.zbs-pane-right» host-wiring, documented); is_pane_flipped/
/// has_signature field-reads → bool PARAMETERS. The describe LAMBDA
/// (Q0447) rides as the FnMut(u64, &str, &str) describe seam — the
/// host wires the describe PORT into it (the E0382 move-semantics
/// witness: forwarding the set_attribute/set_l10n_attributes closures
/// ×2 blocks — the Q0461 precedent). CLOSES the
/// update_pane_button_style FnOnce() seam carried by the FIVE
/// B255/B257/B259 ports (the host wiring — the direct call impossible:
/// the signatures differ). Pins from probe b263_probe.js U1–U7 (Node
/// v24 host-language reimplementation; NOT original-code runs).
pub fn update_pane_button_style(
    left: u64,
    right: u64,
    is_pane_flipped: bool,
    has_signature: bool,
    remove_attribute: impl FnOnce(u64, &str),
    set_attribute: impl FnOnce(u64, &str, &str),
    mut describe: impl FnMut(u64, &str, &str),
) {
    // JS: const left = this.$(".zbs-pane-left"); const right =
    //   this.$(".zbs-pane-right"); — the queries HOST-SIDE (the
    //   handles ride as the left/right PARAMETERS).
    // JS: right.removeAttribute("disabled"); — FIRST (leg 0 — probe
    //   U5: the set-write comes LAST or absent).
    remove_attribute(right, "disabled");
    // JS: if (!this.isPaneFlipped) { describe(left, "signature",
    //   "zen-boost-share-pane-sign"); describe(right, "menu",
    //   "zen-boost-share-pane-screenshot-menu"); return; } — the
    //   EARLY RETURN (probe U1/U6: the log ends at the menu l10n leg).
    if !is_pane_flipped {
        describe(left, "signature", "zen-boost-share-pane-sign");
        describe(right, "menu", "zen-boost-share-pane-screenshot-menu");
        return;
    }
    // JS: describe(right, "remove", "zen-boost-share-pane-clear");
    describe(right, "remove", "zen-boost-share-pane-clear");
    // JS: if (this.hasSignature) { describe(left, "check",
    //   "zen-boost-share-pane-done"); } else { describe(left, "back",
    //   "zen-boost-share-pane-back"); right.setAttribute("disabled",
    //   "true"); } — the disabled-write LAST in the else branch
    //   (probe U2: the check branch carries NO disabled-write; probe
    //   U3: the back branch ends with it).
    if has_signature {
        describe(left, "check", "zen-boost-share-pane-done");
    } else {
        describe(left, "back", "zen-boost-share-pane-back");
        set_attribute(right, "disabled", "true");
    }
}

// --- B290: the ReceiveDialog initializer (Q0417 — the wiring hub of
// --- the DONE receive/share family: drawSignature Q0419 + onGetPressed
// --- Q0420 + onBoostInfoButtonPressed Q0421 — all three delegates
// --- ride share_dialog.rs).

/// Clean-room port: the receive-dialog initializer (`init()` —
/// `src/zen/boosts/ZenBoostReceiveDialog.mjs:55`, Q0417 — size 36,
/// SYNC): the cancel-button wiring quad (getButton «cancel» +
/// classList «ghost» + style order «-1» + setProperty
/// margin-inline-end/auto/important) + the TWO listener
/// registrations (dialogaccept + click — the bodies HOST-WIRED: the
/// Q0420/Q0421 DONE delegates — registration-only) + the
/// shared-member text writes + the favicon regex-gated fallback
/// (SAFE_ICON_RE = /^(data:image\/|chrome:\/\/)/ — the ANCHORED
/// PREFIX regex: the prefix-match is the EXACT semantic equivalent —
/// the regex crate stays TOOLS-ONLY, no zen/-port precedent; the
/// typeof-string gate = the Option carrier (None = a non-string);
/// the 128 literal PORT-SIDE) + the l10n setArgs + the author
/// TRUTHY branch (the "" EMPTY string is FALSY — probe H3) + the
/// preview regex-gated branch (SAFE_PREVIEW_RE = /^data:image\// —
/// prefix-match; the «screenshot-hidden» attribute value is the
/// STRING «true» — NOT a bool — the pane-pair precedent) + the
/// signature TRUTHY delegate (Q0419 DONE host-wired — the
/// SerializedSignature + the svg element + the sub-seams are
/// host-side). The RAW shared members (the B249/B253
/// on_get_pressed precedent); the receivers host-captured (the
/// share_dialog convention — the B253 sibling). THREE seams ride FnMut
/// (the MULTI-call-site move semantics — the E0382/Q0461 describe
/// precedent: add_event_listener ×2, set_text_content ×3, set_src ×3).
/// The canonical name
/// `init` is NOT flat re-exported (the zen-level flat `init` rides
/// zen::mods::marketplace — the B245 observe / B155 folders-init /
/// B121-B172 sessionstore precedent chain); the canonical path:
/// zen::boosts::share_dialog::init. Pins from probe b290_probe.js
/// H1-H8 (19/19).
#[allow(clippy::too_many_arguments)]
pub fn init(
    domain: &str,
    boost_name: &str,
    preview: Option<&str>,
    signature: Option<u64>,
    icon: Option<&str>,
    author: &str,
    doc_el: u64,
    info_button_el: u64,
    domain_el: u64,
    name_el: u64,
    favicon_el: u64,
    screenshot_favicon_el: u64,
    info_panel_p_el: u64,
    author_name_el: u64,
    author_el: u64,
    screenshot_image_el: u64,
    card_el: u64,
    get_button: impl FnOnce(&str) -> u64,
    class_list_add: impl FnOnce(u64, &str),
    set_style_order: impl FnOnce(u64, &str),
    set_style_property: impl FnOnce(u64, &str, &str, &str),
    mut add_event_listener: impl FnMut(u64, &str),
    mut set_text_content: impl FnMut(u64, &str),
    mut set_src: impl FnMut(u64, &str),
    l10n_set_args: impl FnOnce(u64, &str),
    set_hidden: impl FnOnce(u64, bool),
    set_attribute: impl FnOnce(u64, &str, &str),
    draw_signature: impl FnOnce(u64),
) {
    // JS: const cancel = this.$("dialog").getButton("cancel"); —
    //     the $("dialog") receiver is HOST-CAPTURED (the
    //     share_dialog convention); the button name literal is
    //     PORT-SIDE.
    let cancel = get_button("cancel");
    // JS: cancel.classList.add("ghost"); — VERBATIM.
    class_list_add(cancel, "ghost");
    // JS: cancel.style.order = "-1"; — VERBATIM.
    set_style_order(cancel, "-1");
    // JS: cancel.style.setProperty("margin-inline-end", "auto",
    //     "important"); — the THREE literals VERBATIM.
    set_style_property(cancel, "margin-inline-end", "auto", "important");
    // JS: this.doc.addEventListener("dialogaccept", () =>
    //     this.onGetPressed()); — the LISTENER BODY is HOST-WIRED
    //     (the Q0420 DONE delegate — the registration-only port).
    add_event_listener(doc_el, "dialogaccept");
    // JS: this.$(".zbs-info-button").addEventListener("click",
    //     event => this.onBoostInfoButtonPressed(event)); — the
    //     LISTENER BODY is HOST-WIRED (the Q0421 DONE delegate —
    //     the event decomposition).
    add_event_listener(info_button_el, "click");
    // JS: const { domain, name: boostName, preview, signature,
    //     icon } = this.shared; — the RAW parameters (the B249/
    //     B253 on_get_pressed precedent).
    // JS: this.$(".zbs-domain").textContent = domain;
    set_text_content(domain_el, domain);
    // JS: this.$(".zbs-name").textContent = boostName;
    set_text_content(name_el, boost_name);
    // JS: const favicon = typeof icon === "string" && SAFE_ICON_RE
    //     .test(icon) ? icon : `page-icon:https://${domain}/#size=128`;
    //     — the ANCHORED PREFIX regex equivalence (the port doc);
    //     the SAME favicon value flows to BOTH elements IN ORDER.
    let favicon = match icon {
        Some(candidate)
            if candidate.starts_with("data:image/") || candidate.starts_with("chrome://") =>
        {
            candidate.to_string()
        }
        _ => format!("page-icon:https://{domain}/#size=128"),
    };
    // JS: this.$(".zbs-favicon").src = favicon;
    //     this.$(".zbs-screenshot-favicon").src = favicon;
    set_src(favicon_el, &favicon);
    set_src(screenshot_favicon_el, &favicon);
    // JS: this.doc.l10n.setArgs(this.$(
    //     "#zen-boost-receive-info-panel p"), { domain }); — the
    //     l10n receiver is HOST-CAPTURED; the single-member args
    //     object flows as the &str.
    l10n_set_args(info_panel_p_el, domain);
    // JS: if (this.author) { this.$(".zbs-author-name").textContent
    //     = this.author; } else { this.$(".zbs-author").hidden =
    //     true; } — the TRUTHY branch (the "" FALSY — probe H3;
    //     the author member is STRUCTURALLY a string — the
    //     constructor :37 fallback chain is host-side).
    if !author.is_empty() {
        set_text_content(author_name_el, author);
    } else {
        set_hidden(author_el, true);
    }
    // JS: if (typeof preview === "string" && SAFE_PREVIEW_RE
    //     .test(preview)) { this.$(".zbs-screenshot-image").src =
    //     preview; } else { this.$(".zbs-card").setAttribute
    //     ("screenshot-hidden", "true"); } — the prefix-match
    //     (the port doc); the «true» STRING VERBATIM (NOT a bool —
    //     the set_attribute &str form — the pane-pair precedent).
    match preview {
        Some(candidate) if candidate.starts_with("data:image/") => {
            set_src(screenshot_image_el, candidate);
        }
        _ => set_attribute(card_el, "screenshot-hidden", "true"),
    }
    // JS: if (signature) { this.drawSignature(signature); } — the
    //     TRUTHY guard (the Option None = the JS null/undefined —
    //     the objects are always truthy when present); the Q0419
    //     DONE delegate is HOST-WIRED.
    if let Some(sig) = signature {
        draw_signature(sig);
    }
}
