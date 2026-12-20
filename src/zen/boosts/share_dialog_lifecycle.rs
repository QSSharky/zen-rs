// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B402: the ShareDialog lifecycle cluster — SIX queue positions of
// --- `src/zen/boosts/ZenBoostShareDialog.mjs` (Q0423 init + Q0425
// --- initIcon + Q0426 initCapturedSite + Q0428 initScreenshotFraming +
// --- Q0429 scale + Q0433 onSharePressed). The module is SEPARATE from
// --- share_dialog.rs because the canonical name `init` (Q0423) COLLIDES
// --- with the pre-existing `share_dialog::init` (Q0417 — two `pub fn
// --- init` in one module would be E0428); the B245/B290/B295 collision
// --- chain applies: the canonical name is CARRIED by this module, NOT
// --- flat re-exported (the zen-level flat `init` rides zen::mods::
// --- marketplace); the canonical path is
// --- zen::boosts::share_dialog_lifecycle::init. The other FIVE names
// --- (init_icon/init_captured_site/init_screenshot_framing/scale/
// --- on_share_pressed) are repo-wide UNIQUE (fn + type space checked at
// --- design time) and ride the boosts-level flat re-export.
// --- Probe: /tmp/opencode/b402_probe.mjs (140/140 ALL PASS — Node
// --- v24 host-language reimplementation with recording stubs).

use super::share_dialog::ShareBoostData;

// --- The VERBATIM constants (original `:13-20` + the class statics
// --- `:213-214` + the WheelEvent DOM_DELTA_PIXEL value).

/// VERBATIM `ICON_SIZE` (original `:13` — `const ICON_SIZE = 128;`):
/// the Places favicon size requested AND the `#size=` template member
/// of the initIcon fallback (probe I2a).
const ICON_SIZE: i64 = 128;

/// VERBATIM `SHARE_DOCUMENT_VERSION` (original `:15` —
/// `const SHARE_DOCUMENT_VERSION = "1";`): the findOrCreateShare
/// document version member (probe P5e).
const SHARE_DOCUMENT_VERSION: &str = "1";

/// VERBATIM `DISPLAY_NAME_PREF` (original `:16` —
/// `const DISPLAY_NAME_PREF = "zen.share.display-name";`): the
/// author-name pref — READ in init (:102-105, probe H3c) and WRITTEN in
/// onSharePressed (:347, probe P9a). The port NAMES the pref itself
/// (the zen_session_manager write_last_build_id precedent — the tests
/// pin it).
const DISPLAY_NAME_PREF: &str = "zen.share.display-name";

/// VERBATIM `SUCCESS_MIN_PULSE_MS` (original `:18` —
/// `const SUCCESS_MIN_PULSE_MS = 900;`): the minimum heart-pulse delay
/// the success timeout chain waits (probe P9d/P11).
const SUCCESS_MIN_PULSE_MS: f64 = 900.0;

/// VERBATIM `SUCCESS_CLOSE_MS` (original `:19` —
/// `const SUCCESS_CLOSE_MS = 2200;`): the inner close delay of the
/// success timeout chain (probe P10b).
const SUCCESS_CLOSE_MS: f64 = 2200.0;

/// VERBATIM `MAX_SCREENSHOT_ZOOM` (original `:213` —
/// `static MAX_SCREENSHOT_ZOOM = 4;`): the zoom CEILING of the framing
/// wheel handler (probe F7a).
const MAX_SCREENSHOT_ZOOM: f64 = 4.0;

/// VERBATIM `WHEEL_ZOOM_STEP` (original `:214` —
/// `static WHEEL_ZOOM_STEP = 1.1;`): the mouse-wheel zoom factor step
/// (probe F3).
const WHEEL_ZOOM_STEP: f64 = 1.1;

/// VERBATIM `WheelEvent.DOM_DELTA_PIXEL` (the DOM_DELTA_PIXEL enum
/// value 0): the deltaMode comparison of the framing wheel handler
/// (original `:229` — `event.deltaMode !== WheelEvent.DOM_DELTA_PIXEL`).
const DOM_DELTA_PIXEL: i32 = 0;

/// JS `Math.max`: NaN poisons the result — the `js_max` sibling
/// (`src/zen/boosts/share_dialog.rs:247` precedent — the SIX-module
/// private-helper duplication chain: share_dialog/editor_ops/
/// selector_ops/welcome-spaces-tabs-toolbar).
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// JS `Math.min`: NaN poisons the result — the `js_min` sibling
/// (`src/zen/boosts/share_dialog.rs:257` precedent).
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

// --- B402 — Q0429: the canvas ratio closure (defined FIRST: the Q0428
// --- framing port CALLS it directly — the same-module helper).

/// Clean-room port: the canvas ratio closure (`const scale = () =>
/// canvas.width / canvas.clientWidth` — `src/zen/boosts/ZenBoostShare
/// Dialog.mjs:224`, Q0429 — size -1, the NESTED closure inside
/// initScreenshotFraming): the canvas-to-CSS pixel ratio. The closure
/// reads the LIVE canvas dimensions on EVERY call (the call sites: the
/// slide branch `:232-233`, the pointer anchor `:253-254`, the drag-pan
/// `:276-277` — the latter TWO ride the DONE Q0430/Q0431 pan port); the
/// port models the SNAPSHOT ratio — the host passes the dimensions as
/// they are at the call site (probe S5/S6: the live re-read is a host
/// timing detail, the arithmetic is PORT-SIDE). QUIRK (recorded, not
/// mirrored-away): the division is the JS NUMBER division — clientWidth
/// 0 with a non-zero width yields ±Infinity, 0/0 yields NaN (probe
/// S2/S3); the f64 division is IEEE-identical. Pins from probe
/// b402_probe.mjs S1-S6.
#[must_use]
pub fn scale(canvas_width: f64, client_width: f64) -> f64 {
    // JS: canvas.width / canvas.clientWidth — the operands VERBATIM.
    canvas_width / client_width
}

// --- B402 — Q0423: the ShareDialog initializer.

/// Clean-room port: the share-dialog initializer (`init()` —
/// `src/zen/boosts/ZenBoostShareDialog.mjs:71`, Q0423 — size 49, SYNC):
/// the cancel-button wiring triple (getButton «cancel» + classList
/// «ghost» + style order «-1» + setProperty margin-inline-end/auto/
/// important — the B290 ReceiveDialog quad MINUS the l10n/preview legs) +
/// the FIVE listener registrations (dialogaccept / pane-left click /
/// pane-right click / info-button click / hide-screenshot command — the
/// bodies HOST-WIRED: the Q0433 onSharePressed same-batch delegate +
/// the DONE Q0422-adjacent delegates — registration-only, the B290
/// precedent) + the TWO input value writes (`.value` — NOT textContent:
/// the set_value seam) + the display-name pref READ (the VERBATIM pref
/// key + empty default PORT-SIDE — the zen_session_manager precedent) +
/// the heart-img decode (the `?.decode?.().catch(() => {})` chain — the
/// element rides as the Option carrier, the optional chain + the noop
/// catch HOST-WIRED) + the FOUR call legs IN ORDER (initIcon →
/// initSignature → updatePaneButtonStyle → requestAnimationFrame(
/// initCapturedSite) — the rAF callback is the Box-closure over the
/// same-batch Q0426 seam) + the PrivateBrowsingUtils gate (the
/// isWindowPrivate seam over the openerWindow handle → the DONE
/// setScreenshotHidden(true) seam). The canonical name `init` is NOT
/// flat re-exported (the zen-level flat `init` rides zen::mods::
/// marketplace — the B245/B290/B155 precedent chain); the canonical
/// path: zen::boosts::share_dialog_lifecycle::init. Pins from probe
/// b402_probe.mjs H1-H11.
#[allow(clippy::too_many_arguments)]
pub fn init(
    boost_name: &str,
    doc_el: u64,
    pane_left_el: u64,
    pane_right_el: u64,
    info_button_el: u64,
    hide_screenshot_el: u64,
    name_el: u64,
    author_name_el: u64,
    heart_img_el: Option<u64>,
    opener_win_el: u64,
    get_button: impl FnOnce(&str) -> u64,
    class_list_add: impl FnOnce(u64, &str),
    set_style_order: impl FnOnce(u64, &str),
    set_style_property: impl FnOnce(u64, &str, &str, &str),
    mut add_event_listener: impl FnMut(u64, &str),
    mut set_value: impl FnMut(u64, &str),
    get_string_pref: impl FnOnce(&str, &str) -> String,
    decode_image: impl FnOnce(u64),
    init_icon: impl FnOnce(),
    init_signature: impl FnOnce(),
    update_pane_button_style: impl FnOnce(),
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    init_captured_site: impl FnOnce() + 'static,
    is_window_private: impl FnOnce(u64) -> bool,
    set_screenshot_hidden: impl FnOnce(bool),
) {
    // JS: const cancel = this.$("dialog").getButton("cancel"); — the
    //     $("dialog") receiver is HOST-CAPTURED (the share_dialog
    //     convention — the B290 sibling); the button name literal is
    //     PORT-SIDE.
    let cancel = get_button("cancel");
    // JS: cancel.classList.add("ghost"); — VERBATIM (probe H1a).
    class_list_add(cancel, "ghost");
    // JS: cancel.style.order = "-1"; — VERBATIM (probe H1b).
    set_style_order(cancel, "-1");
    // JS: cancel.style.setProperty("margin-inline-end", "auto",
    //     "important"); — the THREE literals VERBATIM (probe H1c).
    set_style_property(cancel, "margin-inline-end", "auto", "important");
    // JS: this.doc.addEventListener("dialogaccept", event => {
    //     event.preventDefault(); this.onSharePressed(); }); — the
    //     LISTENER BODY is HOST-WIRED (the Q0433 same-batch delegate —
    //     the registration-only port; probe H2a/H10).
    add_event_listener(doc_el, "dialogaccept");
    // JS: this.$(".zbs-pane-left").addEventListener("click", () =>
    //     this.onLeftPaneButtonClick()); — the DONE Q0422-adjacent
    //     delegate (HOST-WIRED — probe H2b).
    add_event_listener(pane_left_el, "click");
    // JS: this.$(".zbs-pane-right").addEventListener("click", event =>
    //     this.onRightPaneButtonClick(event)); — the DONE delegate
    //     (HOST-WIRED — probe H2c).
    add_event_listener(pane_right_el, "click");
    // JS: this.$(".zbs-info-button").addEventListener("click", event =>
    //     this.$("#zen-boost-share-info-panel").openPopup(
    //     event.currentTarget, "end_before", 4, 0, false, false, event));
    //     — the LISTENER BODY is HOST-WIRED (the openPopup literals +
    //     the anchor decomposition ride the host wiring — probe H2d).
    add_event_listener(info_button_el, "click");
    // JS: this.$("#zbs-hide-screenshot").addEventListener("command",
    //     () => this.setScreenshotHidden(!this.hideScreenshot)); — the
    //     LISTENER BODY is HOST-WIRED (the DONE Q0432 delegate + the
    //     hideScreenshot negation — probe H2e/H11).
    add_event_listener(hide_screenshot_el, "command");
    // JS: this.$(".zbs-name").value = this.boostData.boostName; — the
    //     `.value` write (NOT textContent — the set_value seam; probe
    //     H3a).
    set_value(name_el, boost_name);
    // JS: this.$(".zbs-author-name").value = Services.prefs
    //     .getStringPref(DISPLAY_NAME_PREF, ""); — the pref key + the
    //     empty default VERBATIM PORT-SIDE (the zen_session_manager
    //     write_last_build_id precedent — probe H3b/H3c).
    let display_name = get_string_pref(DISPLAY_NAME_PREF, "");
    set_value(author_name_el, &display_name);
    // JS: this.$(".zbs-success-heart img")?.decode?.().catch(() => {});
    //     — the TRIPLE optional chain: the element rides as the Option
    //     carrier (None = the nullish fetch → SILENT — probe H7); the
    //     decode-missing short-circuit + the noop catch are HOST-WIRED
    //     (probe H4/H8). The comment (:106): "Decode the heart up front
    //     so the first fade-in does not stall on it."
    if let Some(heart_img) = heart_img_el {
        decode_image(heart_img);
    }
    // JS: this.initIcon(); — the Q0425 same-batch delegate (HOST-WIRED —
    //     the B290 seam convention; probe H5 FIRST leg).
    init_icon();
    // JS: this.initSignature(); — the Q0434 DONE delegate (HOST-WIRED —
    //     probe H5 SECOND leg).
    init_signature();
    // JS: this.updatePaneButtonStyle(); — the DONE delegate
    //     (HOST-WIRED — probe H5 THIRD leg).
    update_pane_button_style();
    // JS: this.win.requestAnimationFrame(() => this.initCapturedSite());
    //     — the rAF callback is the Box over the Q0426 same-batch seam
    //     (the B255/reset_signature deferred-closure precedent — probe
    //     H5 FOURTH leg + H9: the callback fires the captured-site seam
    //     when the host runs it). The JS arrow is a pure zero-arg
    //     delegation — the Box wraps the seam ITSELF (clippy
    //     redundant_closure accepted: `move || seam()` carries no
    //     capture or logic beyond the seam).
    request_animation_frame(Box::new(init_captured_site));
    // JS: if (lazy.PrivateBrowsingUtils.isWindowPrivate(this.openerWindow)) {
    //     this.setScreenshotHidden(true); } — the lazy receiver is
    //     HOST-CAPTURED; the openerWindow handle rides as the parameter;
    //     the DONE Q0432 delegate is HOST-WIRED (probe H6: private →
    //     hidden(true); non-private → NO call).
    if is_window_private(opener_win_el) {
        set_screenshot_hidden(true);
    }
}

// --- B402 — Q0425: the favicon resolver.

/// Clean-room port: the page-icon resolver (`async initIcon()` —
/// `src/zen/boosts/ZenBoostShareDialog.mjs:131`, Q0425 — size 25,
/// ASYNC): the fallback template `page-icon:${pageUri?.spec ??
/// `https://${boost.domain}/`}#size=${ICON_SIZE}` — the `??` is NULLISH
/// (an EMPTY spec SURVIVES — probe I2-quirk: «page-icon:#size=128»),
/// the ICON_SIZE 128 VERBATIM PORT-SIDE; the `if (pageUri)` GATE
/// (:137): the nullish URI SKIPS the await ENTIRELY (probe I1b); the
/// await `PlacesUtils.favicons.getFaviconForPage(pageUri, ICON_SIZE)`
/// is HOST-SIDE (the B205 async precedent — the seam delivers the
/// RESOLVED value; Err = the caught value STRINGIFIED — the
/// welcome_ops seam contract); `favicon?.dataURI` → the iconDataUrl
/// WRITE (the B251 written-state return) + the src swap; the catch →
/// the TWO-arg console.error seam («ZenBoostShare: could not read the
/// page icon:», the caught value — probe I4) + the legs CONTINUE with
/// the fallback src; the `!this.win.closed` GATE (:151): closed → NO
/// .src writes (probe I5). Pins from probe b402_probe.mjs I1-I6.
#[allow(clippy::too_many_arguments)]
pub fn init_icon(
    page_uri_spec: Option<&str>,
    domain: &str,
    favicon_seam: impl FnOnce(i64) -> Result<Option<String>, String>,
    win_closed: bool,
    favicon_el: u64,
    screenshot_favicon_el: u64,
    mut set_src: impl FnMut(u64, &str),
    log_error: impl FnOnce(&str, String),
) -> Option<String> {
    // JS: const pageUri = this.browser?.currentURI; — the Option carrier
    //     (None = the nullish browser/currentURI chain).
    // JS: const fallback = `page-icon:${pageUri?.spec ??
    //     `https://${this.boost.domain}/`}#size=${ICON_SIZE}`; — the
    //     nested template VERBATIM; the ?? NULLISH semantics (the
    //     empty-string spec SURVIVES — probe I2-quirk).
    let nested_fallback = format!("https://{domain}/");
    let spec = page_uri_spec.unwrap_or(&nested_fallback);
    let fallback = format!("page-icon:{spec}#size={ICON_SIZE}");
    // JS: let src = fallback;
    let mut src = fallback;
    // The iconDataUrl WRITE — the B251 written-state return (None =
    // unwritten — the host keeps the member nullish).
    let mut icon_data_url: Option<String> = None;
    // JS: if (pageUri) { — the GATE: the nullish URI skips the await
    //     ENTIRELY (probe I1b: fetched count 0).
    if page_uri_spec.is_some() {
        // JS: try { const favicon = await lazy.PlacesUtils.favicons
        //     .getFaviconForPage(pageUri, ICON_SIZE); — the await is
        //     HOST-SIDE (the B205 precedent); the ICON_SIZE argument is
        //     PORT-SIDE (probe I2a).
        match favicon_seam(ICON_SIZE) {
            // JS: if (favicon?.dataURI) { this.iconDataUrl =
            //     favicon.dataURI.spec; src = this.iconDataUrl; } — the
            //     optional chain: Ok(None) = the nullish favicon OR the
            //     nullish dataURI (probe I3/I6 — no write, src stays the
            //     fallback); Ok(Some(spec)) = the WRITE pair IN ORDER
            //     (iconDataUrl FIRST, then src — probe I2).
            Ok(favicon_spec) => {
                if let Some(spec) = favicon_spec {
                    icon_data_url = Some(spec.clone());
                    src = spec;
                }
            }
            // JS: catch (ex) { console.error("ZenBoostShare: could not
            //     read the page icon:", ex); } — the TWO-arg seam; the
            //     caught value travels AS DATA, never rethrown (the
            //     welcome_ops contract — probe I4: the legs CONTINUE
            //     with the fallback src).
            Err(ex) => log_error("ZenBoostShare: could not read the page icon:", ex),
        }
    }
    // JS: if (!this.win.closed) { this.$(".zbs-favicon").src = src;
    //     this.$(".zbs-screenshot-favicon").src = src; } — the GUARD
    //     (probe I5: closed → NO writes) + the TWO writes IN ORDER (the
    //     SAME src value — probe I1d).
    if !win_closed {
        set_src(favicon_el, &src);
        set_src(screenshot_favicon_el, &src);
    }
    // The written-state return (the B251 convention).
    icon_data_url
}

// --- B402 — Q0426: the captured-site initializer.

/// Clean-room port: the page-capture initializer (`async
/// initCapturedSite()` — `src/zen/boosts/ZenBoostShareDialog.mjs:161`,
/// Q0426 — size 27, ASYNC): the disjunctive canvas/windowGlobal guard
/// (`!canvas || !windowGlobal` → SILENT early return — the B249
/// precedent — probe C1/C2); the `devicePixelRatio || 1` scale — the JS
/// || semantics PORT-SIDE (0/NaN/nullish → 1 — probe C3-quirks); the
/// canvas dimension writes `clientWidth/Height * scale`; the await
/// `windowGlobal.drawSnapshot(null, scale, "rgb(255,255,255)")` — the
/// await HOST-SIDE (the B205 precedent), the null FIRST arg rides as
/// the explicit None carrier, the background literal VERBATIM; the
/// catch → the TWO-arg console.error seam + RETURN (probe C5: NO
/// unload/hasScreenshot/view legs); the success legs IN ORDER: the
/// snapshot WRITE (the B251 written-state return) → the unload listener
/// registration (the `snapshot?.close()` body + the `{ once: true }`
/// flag HOST-WIRED — probe C4i) → hasScreenshot true → the view triple
/// {zoom:1, x:0, y:0} VERBATIM → the DONE Q0427 drawScreenshot → the
/// Q0428 initScreenshotFraming(canvas) (the same-batch delegate — the
/// B290 HOST-WIRED seam convention). Pins from probe b402_probe.mjs
/// C1-C5.
#[allow(clippy::too_many_arguments)]
pub fn init_captured_site(
    canvas_el: Option<u64>,
    window_global: Option<u64>,
    device_pixel_ratio: Option<f64>,
    canvas_client_width: f64,
    canvas_client_height: f64,
    win_el: u64,
    set_canvas_width: impl FnOnce(u64, f64),
    set_canvas_height: impl FnOnce(u64, f64),
    draw_snapshot: impl FnOnce(u64, Option<u64>, f64, &str) -> Result<u64, String>,
    log_error: impl FnOnce(&str, String),
    add_event_listener: impl FnOnce(u64, &str),
    set_has_screenshot: impl FnOnce(bool),
    set_view: impl FnOnce(f64, f64, f64),
    draw_screenshot: impl FnOnce(),
    init_screenshot_framing: impl FnOnce(u64),
) -> Option<u64> {
    // JS: const canvas = this.$(".zbs-screenshot canvas");
    //     const windowGlobal = this.browser?.browsingContext
    //     ?.currentWindowGlobal;
    //     if (!canvas || !windowGlobal) { return; } — the DISJUNCTIVE
    //     guard, SILENT (the B249 precedent — probe C1/C2: zero legs).
    let (canvas, window_global) = match (canvas_el, window_global) {
        (Some(canvas), Some(window_global)) => (canvas, window_global),
        _ => return None,
    };
    // JS: const scale = this.openerWindow.devicePixelRatio || 1; — the
    //     JS || falsy semantics PORT-SIDE: 0/NaN/nullish → 1 (probe
    //     C3-quirks: dpr 0 AND dpr undefined both yield scale 1).
    let scale = match device_pixel_ratio {
        Some(dpr) if dpr != 0.0 && !dpr.is_nan() => dpr,
        _ => 1.0,
    };
    // JS: canvas.width = canvas.clientWidth * scale;
    //     canvas.height = canvas.clientHeight * scale; — the dimension
    //     writes IN ORDER (probe C3a/C3b).
    set_canvas_width(canvas, canvas_client_width * scale);
    set_canvas_height(canvas, canvas_client_height * scale);
    // JS: this.snapshot = await windowGlobal.drawSnapshot(null, scale,
    //     "rgb(255,255,255)"); — the await HOST-SIDE (the B205
    //     precedent); the null FIRST arg rides as the explicit None
    //     carrier; the background literal VERBATIM (probe C3c); the
    //     catch → console.error + RETURN (probe C5).
    let snapshot = match draw_snapshot(window_global, None, scale, "rgb(255,255,255)") {
        Ok(snapshot) => snapshot,
        Err(ex) => {
            log_error("ZenBoostShare: could not capture the page:", ex);
            return None;
        }
    };
    // JS: this.win.addEventListener("unload", () => this.snapshot?.close(),
    //     { once: true }); — the REGISTRATION-only port (the optional
    //     close body + the once-flag HOST-WIRED — probe C4b/C4c/C4i).
    add_event_listener(win_el, "unload");
    // JS: this.hasScreenshot = true;
    set_has_screenshot(true);
    // JS: this.view = { zoom: 1, x: 0, y: 0 }; — the triple VERBATIM
    //     (probe C4e).
    set_view(1.0, 0.0, 0.0);
    // JS: this.drawScreenshot(); — the Q0427 DONE delegate (HOST-WIRED —
    //     probe C4f).
    draw_screenshot();
    // JS: this.initScreenshotFraming(canvas); — the Q0428 same-batch
    //     delegate (HOST-WIRED — the B290 seam convention; probe C4g/C4h:
    //     the canvas handle flows).
    init_screenshot_framing(canvas);
    // The written-state return (the B251 convention): the snapshot
    // handle (None = the early-return paths above).
    Some(snapshot)
}

// --- B402 — Q0428 + Q0429: the screenshot framing (the wheel zoom /
// --- trackpad slide transitions + the mouseup drag reset).

/// The input event of the framing port: the registered `"wheel"`
/// handler (`:225-261`) or the registered `"mouseup"` handler
/// (`:281-284`). The `"mousedown"`/`"mousemove"` registrations ride the
/// DONE Q0430/Q0431 pan port (`share_dialog::add_event_listener` — the
/// PanState carrier); they are NOT re-modeled here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FramingEvent {
    /// The `"wheel"` registration (`:225`) carrying the pinch keys
    /// (`event.ctrlKey`/`event.metaKey` — `:228`), the delta mode
    /// (`event.deltaMode` — `:229`), the deltas (`event.deltaX`/
    /// `event.deltaY` — `:232-242`) and the pointer position
    /// (`event.clientX`/`event.clientY` — `:253-254`).
    Wheel {
        ctrl_key: bool,
        meta_key: bool,
        delta_mode: i32,
        delta_x: f64,
        delta_y: f64,
        client_x: f64,
        client_y: f64,
    },
    /// The `"mouseup"` registration (`:281`) — the handler reads NO
    /// event data (the closure state only).
    MouseUp,
}

/// The disposition of one registered framing-handler invocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FramingDisposition {
    /// The trackpad-slide branch (`:230-236`): the view translates by
    /// the scaled deltas + `drawScreenshot()` (the redraw is a HOST
    /// effect on the disposition — the add_event_listener precedent).
    Slide,
    /// The zoom branch ran (`:237-260`): the pointer-anchored zoom +
    /// `drawScreenshot()` (HOST effect).
    Zoomed,
    /// The `zoom === view.zoom` equality guard (`:249-251`): SILENT
    /// return — NO redraw, the view UNTOUCHED (probe F8).
    Unchanged,
    /// The mouseup handler (`:281-284`): the `drag` anchor resets to
    /// null + `canvas.removeAttribute("dragging")` — BOTH legs are HOST
    /// effects on the disposition (the add_event_listener mousedown
    /// precedent — the «dragging» literal rides the host wiring; the
    /// view is UNTOUCHED).
    DragCleared,
}

/// The written-state outcome of one framing-handler invocation (the
/// B251 convention): the disposition + the mutated view triple (the
/// host applies the view writes; the MouseUp/Unchanged paths carry the
/// input view UNCHANGED).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FramingOutcome {
    pub disposition: FramingDisposition,
    pub view_zoom: f64,
    pub view_x: f64,
    pub view_y: f64,
}

/// Clean-room port: the screenshot-framing initializer
/// (`initScreenshotFraming(canvas)` — `src/zen/boosts/ZenBoostShare
/// Dialog.mjs:223`, Q0428 — size 63, SYNC): the method registers FOUR
/// listeners — the `"wheel"` zoom/slide handler (`:225-261`), the
/// `"mousedown"`/`"mousemove"` drag-pan pair (`:264-280` — the DONE
/// Q0430/Q0431 port, NOT re-modeled) and the `"mouseup"` drag reset
/// (`:281-284`) — around the `scale` ratio closure (`:224` — the Q0429
/// port, CALLED DIRECTLY: the same-module helper). The port models the
/// TWO remaining handler BODIES as pure transitions (the
/// add_event_listener/draw_screenshot precedent — the raw view params
/// per the B249 convention): the WHEEL handler — `preventDefault`
/// first (HOST effect); the pinch key gate (`ctrlKey || metaKey`) vs
/// the mouse-wheel gate (`deltaMode !== DOM_DELTA_PIXEL`); the
/// trackpad-slide branch (the scaled delta translations + redraw); the
/// pinch factor `Math.exp(-deltaY * 0.01)` vs the mouse-wheel step
/// (`deltaY < 0 ? WHEEL_ZOOM_STEP : 1/WHEEL_ZOOM_STEP` — deltaY 0 takes
/// the 1/step leg — probe F3-quirk); the factor clamp [0.8, 1.25] +
/// the zoom clamp [1, MAX_SCREENSHOT_ZOOM] (the js_max/js_min NaN
/// poisoning); the `zoom === view.zoom` equality guard (SILENT — the
/// NaN === NaN false semantics preserved: f64 `==` — probe F7-quirk/F8);
/// the pointer-anchored zoom (the rect-relative px/py × scale, the
/// ratio `zoom / view.zoom`, the `px - (px - view.x) * ratio` anchor
/// pair). The MOUSEUP handler — the DragCleared disposition. The
/// `drag` anchor state rides the DONE PanState carrier (host-held).
/// Pins from probe b402_probe.mjs F1-F12.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn init_screenshot_framing(
    event: FramingEvent,
    view_zoom: f64,
    view_x: f64,
    view_y: f64,
    canvas_width: f64,
    client_width: f64,
    rect_left: f64,
    rect_top: f64,
) -> FramingOutcome {
    match event {
        // JS: this.doc.addEventListener("mouseup", () => { drag = null;
        //     canvas.removeAttribute("dragging"); }); (:281-284) — the
        //     TWO legs are HOST effects on the disposition; the view is
        //     UNTOUCHED (probe F10).
        FramingEvent::MouseUp => FramingOutcome {
            disposition: FramingDisposition::DragCleared,
            view_zoom,
            view_x,
            view_y,
        },
        FramingEvent::Wheel {
            ctrl_key,
            meta_key,
            delta_mode,
            delta_x,
            delta_y,
            client_x,
            client_y,
        } => {
            // JS: event.preventDefault(); (:226) — the FIRST leg, ALWAYS
            //     (HOST effect on the wheel dispatch — probe F2e).
            // JS: const { view } = this; (:227) — the raw view params.
            // JS: const isPinch = event.ctrlKey || event.metaKey; (:228)
            let is_pinch = ctrl_key || meta_key;
            // JS: const isMouseWheel = event.deltaMode !==
            //     WheelEvent.DOM_DELTA_PIXEL; (:229) — the VERBATIM enum
            //     value 0 (probe F2-quirk: deltaMode 1 + no keys → the
            //     MOUSE-WHEEL zoom branch, NOT the slide).
            let is_mouse_wheel = delta_mode != DOM_DELTA_PIXEL;
            // JS: if (!isPinch && !isMouseWheel) { // Trackpad scroll:
            //     slide, in canvas pixels. view.x -= event.deltaX *
            //     scale(); view.y -= event.deltaY * scale();
            //     this.drawScreenshot(); return; } (:230-236) — the
            //     slide branch: the SCALED delta translations (the JS
            //     calls scale() per axis; the pure closure yields the
            //     same value once — probe F2a-F2e).
            if !is_pinch && !is_mouse_wheel {
                let scale_ratio = scale(canvas_width, client_width);
                return FramingOutcome {
                    disposition: FramingDisposition::Slide,
                    view_zoom,
                    view_x: view_x - delta_x * scale_ratio,
                    view_y: view_y - delta_y * scale_ratio,
                };
            }
            // JS: let factor; if (isPinch) { factor = Math.exp(-event
            //     .deltaY * 0.01); } else { const step =
            //     nsZenBoostShareDialog.WHEEL_ZOOM_STEP; factor =
            //     event.deltaY < 0 ? step : 1 / step; } (:237-243) — the
            //     pinch exponential vs the mouse-wheel step; deltaY 0 is
            //     NOT < 0 → the 1/step leg (probe F3-quirk).
            let factor = if is_pinch {
                (-delta_y * 0.01).exp()
            } else if delta_y < 0.0 {
                WHEEL_ZOOM_STEP
            } else {
                1.0 / WHEEL_ZOOM_STEP
            };
            // JS: factor = Math.min(1.25, Math.max(0.8, factor)); (:244)
            //     — the factor clamp pair (the js_min/js_max NaN
            //     poisoning — probe F6a/F6b).
            let factor = js_min(1.25, js_max(0.8, factor));
            // JS: const zoom = Math.min(nsZenBoostShareDialog
            //     .MAX_SCREENSHOT_ZOOM, Math.max(1, view.zoom * factor));
            //     (:245-248) — the zoom clamp pair (probe F7a: the
            //     MAX 4 ceiling; F7b: the MIN 1 FLOOR — a factor < 1 at
            //     zoom 1 clamps BACK to 1 → the equality guard fires).
            let zoom = js_min(MAX_SCREENSHOT_ZOOM, js_max(1.0, view_zoom * factor));
            // JS: if (zoom === view.zoom) { return; } (:249-251) — the
            //     STRICT equality guard, SILENT (probe F8: NO redraw,
            //     view untouched; the NaN === NaN false semantics — f64
            //     `==` preserves them).
            if zoom == view_zoom {
                return FramingOutcome {
                    disposition: FramingDisposition::Unchanged,
                    view_zoom,
                    view_x,
                    view_y,
                };
            }
            // JS: const rect = canvas.getBoundingClientRect();
            //     const px = (event.clientX - rect.left) * scale();
            //     const py = (event.clientY - rect.top) * scale();
            //     (:252-254) — the rect-relative pointer position in
            //     canvas pixels (probe F9).
            let scale_ratio = scale(canvas_width, client_width);
            let px = (client_x - rect_left) * scale_ratio;
            let py = (client_y - rect_top) * scale_ratio;
            // JS: // Keep the page point under the pointer where it is.
            //     const ratio = zoom / view.zoom;
            //     view.x = px - (px - view.x) * ratio;
            //     view.y = py - (py - view.y) * ratio;
            //     view.zoom = zoom; this.drawScreenshot(); (:255-260) —
            //     the pointer-anchored zoom (the view_zoom 0 → Infinity
            //     ratio — the JS number semantics, f64-identical).
            let zoom_ratio = zoom / view_zoom;
            FramingOutcome {
                disposition: FramingDisposition::Zoomed,
                view_zoom: zoom,
                view_x: px - (px - view_x) * zoom_ratio,
                view_y: py - (py - view_y) * zoom_ratio,
            }
        }
    }
}

// --- B402 — Q0433: the share action.

/// Pure data carrier of the findOrCreateShare document argument
/// (`{ version: SHARE_DOCUMENT_VERSION, shared }` —
/// `ZenBoostShareDialog.mjs:344`). The version member is the VERBATIM
/// «1» constant; the shared payload is the object built `:319-340`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShareRequest {
    /// Observed member `version` (`:344` — SHARE_DOCUMENT_VERSION).
    pub version: &'static str,
    /// Observed member `shared` (the payload below).
    pub shared: SharedBoostPayload,
}

/// Pure data carrier of the observed `shared` object
/// (`ZenBoostShareDialog.mjs:319-340`). The conditional members
/// (author/icon/signature/preview) ride as the Option carriers
/// (None = the member ABSENT — the JS conditional assignment `:325-340`
/// never writes the key — probe P4a/P6b/P7b/P8b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedBoostPayload {
    /// Observed member `type` (`:320` — «boost» VERBATIM).
    pub kind: &'static str,
    /// Observed member `name` (`:321` — the computed boostName).
    pub name: String,
    /// Observed member `domain` (`:322`).
    pub domain: String,
    /// Observed member `boostData` (`:323` — the spread `{ ...boostData,
    /// boostName }`: the boostName OVERRIDE is PORT-SIDE; the base's
    /// remaining (unobserved) member set is HOST-merged — the
    /// ShareBoostData carrier precedent).
    pub boost_data: ShareBoostData,
    /// Conditional member `author` (`:325-327` — TRUTHY only).
    pub author: Option<String>,
    /// Conditional member `icon` (`:328-330` — TRUTHY only).
    pub icon: Option<String>,
    /// Conditional member `signature` (`:331-334` — TRUTHY only).
    pub signature: Option<u64>,
    /// Conditional member `preview` (`:335-340` — hasScreenshot &&
    /// !hideScreenshot only).
    pub preview: Option<String>,
}

/// Clean-room port: the share-button handler (`async onSharePressed()`
/// — `src/zen/boosts/ZenBoostShareDialog.mjs:302`, Q0433 — size 64,
/// ASYNC): the isSharing GUARD (SILENT early return — probe P1); the
/// sync legs IN ORDER (accept-button disable + the TWO blurs + the
/// «showing» attribute + the isSharing true write); the boostName
/// `trim() || boostData.boostName` fallback (the JS falsy semantics —
/// the whitespace-only value is FALSY → the fallback — probe P3; the
/// JS-vs-Rust trim() whitespace-set divergence RECORDED, not fixed);
/// the author trim; the shared payload build (the type/domain/
/// spread-with-override + the FOUR conditional members — the
/// serializeSignature DONE delegate seam + the toDataURL «image/jpeg»/
/// 0.85 literals VERBATIM); the await `findOrCreateShare({version,
/// shared}, {name: author || undefined})` HOST-SIDE (the B205
/// precedent; the `author || undefined` falsy → the None option —
/// probe P4b); the SUCCESS legs (the display-name pref WRITE — the
/// VERBATIM pref key + the author value; the clipboard copyString over
/// the share handle; the remaining pulse `SUCCESS_MIN_PULSE_MS -
/// elapsed` — the elapsed host-measured across the TWO Date.now()
/// calls :315/:351 — the outer timeout delay `Math.max(0, remaining)`
/// via js_max; the deferred callback: the «done» attribute + the
/// inner close timeout SUCCESS_CLOSE_MS); the CATCH legs (the
/// «showing» attribute removal + the gZenShareManager?.showCreateError
/// optional chain HOST-WIRED + the accept re-enable + the isSharing
/// false write — probe P12). The TWO-MOVE necessity (recorded): the JS
/// uses ONE `this.win.setTimeout` function — called `:352` (port-side)
/// AND `:355` (INSIDE the deferred closure); a single impl seam cannot
/// be BOTH called AND captured-by-move — the host wires BOTH
/// `set_timeout`/`set_timeout_close` seams to `this.win.setTimeout`.
/// Pins from probe b402_probe.mjs P1-P13.
#[allow(clippy::too_many_arguments)]
pub fn on_share_pressed(
    is_sharing: bool,
    name_input_el: u64,
    author_input_el: u64,
    animation_el: u64,
    canvas_el: u64,
    opener_win_el: u64,
    boost_domain: &str,
    boost_data_name: &str,
    name_input_value: &str,
    author_input_value: &str,
    icon_data_url: Option<&str>,
    has_screenshot: bool,
    hide_screenshot: bool,
    elapsed_ms: f64,
    mut get_button: impl FnMut(&str) -> u64,
    mut set_button_disabled: impl FnMut(u64, bool),
    mut blur: impl FnMut(u64),
    mut set_attribute: impl FnMut(u64, &str, &str) + 'static,
    remove_attribute: impl FnOnce(u64, &str),
    set_string_pref: impl FnOnce(&str, &str),
    clipboard_copy: impl FnOnce(u64),
    serialize_signature: impl FnOnce() -> Option<u64>,
    to_data_url: impl FnOnce(u64, &str, f64) -> String,
    find_or_create_share: impl FnOnce(&ShareRequest, Option<&str>) -> Result<u64, String>,
    mut set_is_sharing: impl FnMut(bool),
    set_timeout: impl FnOnce(Box<dyn FnOnce() + 'static>, f64),
    set_timeout_close: impl FnOnce(Box<dyn FnOnce() + 'static>, f64) + 'static,
    win_close: impl FnOnce() + 'static,
    show_create_error: impl FnOnce(u64, String),
) {
    // JS: if (this.isSharing) { return; } — the GUARD, SILENT (probe
    //     P1: zero legs).
    if is_sharing {
        return;
    }
    // JS: this.isSharing = true; (:306)
    set_is_sharing(true);
    // JS: const dialog = this.$("dialog"); const nameInput = this
    //     .$(".zbs-name"); const authorInput = this.$(".zbs-author-name");
    //     const animation = this.$(".zbs-success"); (:307-310) — the
    //     element handles ride as parameters (the $("...") receivers are
    //     HOST-CAPTURED — the B290 convention).
    // JS: dialog.getButton("accept").disabled = true; (:311) — the
    //     button name literal PORT-SIDE.
    let accept = get_button("accept");
    set_button_disabled(accept, true);
    // JS: nameInput.blur(); authorInput.blur(); (:312-313) — the TWO
    //     blurs IN ORDER (probe P2c).
    blur(name_input_el);
    blur(author_input_el);
    // JS: animation.setAttribute("showing", "true"); (:314) — the
    //     «true» STRING VERBATIM (probe P2d).
    set_attribute(animation_el, "showing", "true");
    // JS: const started = Date.now(); (:315) — the elapsed host-measured
    //     (the TWO Date.now() calls :315/:351 straddle the await — the
    //     elapsed_ms parameter).
    // JS: const boostName = nameInput.value.trim() || this.boostData
    //     .boostName; (:317) — the trim + the JS falsy fallback (the
    //     whitespace-only value → the fallback — probe P3b).
    let trimmed_name = name_input_value.trim();
    let boost_name = if trimmed_name.is_empty() {
        boost_data_name
    } else {
        trimmed_name
    };
    // JS: const author = authorInput.value.trim(); (:318)
    let author = author_input_value.trim();
    // JS: const shared = { type: "boost", name: boostName, domain:
    //     this.boost.domain, boostData: { ...this.boostData, boostName } };
    //     (:319-324) — the spread override PORT-SIDE (the base's
    //     unobserved members HOST-merged).
    // JS: if (author) { shared.author = author; } (:325-327) — the
    //     TRUTHY gate (the "" EMPTY string is FALSY → the key ABSENT —
    //     probe P4a).
    // JS: if (this.iconDataUrl) { shared.icon = this.iconDataUrl; }
    //     (:328-330) — the TRUTHY gate (probe P6).
    // JS: const signature = this.serializeSignature(); if (signature) {
    //     shared.signature = signature; } (:331-334) — the DONE Q0437
    //     delegate seam (HOST-WIRED) + the TRUTHY gate (probe P7).
    // JS: if (this.hasScreenshot && !this.hideScreenshot) { shared
    //     .preview = this.$(".zbs-screenshot canvas").toDataURL(
    //     "image/jpeg", 0.85); } (:335-340) — the CONJUNCTIVE gate +
    //     the TWO literals VERBATIM (probe P8).
    let shared = SharedBoostPayload {
        kind: "boost",
        name: boost_name.to_string(),
        domain: boost_domain.to_string(),
        boost_data: ShareBoostData {
            boost_name: boost_name.to_string(),
        },
        author: if author.is_empty() {
            None
        } else {
            Some(author.to_string())
        },
        icon: icon_data_url.map(str::to_string),
        signature: serialize_signature(),
        preview: if has_screenshot && !hide_screenshot {
            Some(to_data_url(canvas_el, "image/jpeg", 0.85))
        } else {
            None
        },
    };
    // JS: try { const share = await lazy.ZenShareClient
    //     .findOrCreateShare({ version: SHARE_DOCUMENT_VERSION, shared },
    //     { name: author || undefined }); (:342-346) — the await is
    //     HOST-SIDE (the B205 precedent — the seam delivers the
    //     RESOLVED handle; Err = the caught value STRINGIFIED); the
    //     `author || undefined` falsy → the None option (probe P4b).
    let request = ShareRequest {
        version: SHARE_DOCUMENT_VERSION,
        shared,
    };
    let name_option = if author.is_empty() {
        None
    } else {
        Some(author)
    };
    match find_or_create_share(&request, name_option) {
        Ok(share) => {
            // JS: Services.prefs.setStringPref(DISPLAY_NAME_PREF, author);
            //     (:347) — the VERBATIM pref key PORT-SIDE (probe P9a).
            set_string_pref(DISPLAY_NAME_PREF, author);
            // JS: Cc["@mozilla.org/widget/clipboardhelper;1"].getService
            //     (Ci.nsIClipboardHelper).copyString(share.link);
            //     (:348-350) — the Cc/Ci receivers are HOST-SIDE; the
            //     share handle flows to the seam (the host extracts
            //     share.link — probe P9b).
            clipboard_copy(share);
            // JS: const remaining = SUCCESS_MIN_PULSE_MS - (Date.now()
            //     - started); (:351) — the elapsed host-measured.
            let remaining = SUCCESS_MIN_PULSE_MS - elapsed_ms;
            // JS: this.win.setTimeout(() => { animation.setAttribute
            //     ("done", "true"); this.win.setTimeout(() =>
            //     this.win.close(), SUCCESS_CLOSE_MS); },
            //     Math.max(0, remaining)); (:352-358) — the TWO-MOVE
            //     necessity (the port doc): set_timeout (port-side) +
            //     set_timeout_close (captured by the deferred closure)
            //     — BOTH host-wired to this.win.setTimeout. The delay
            //     `Math.max(0, remaining)` via js_max (probe P9d: 900;
            //     P11: elapsed > 900 → 0).
            set_timeout(
                Box::new(move || {
                    // JS: animation.setAttribute("done", "true"); (:354)
                    //     — the deferred FIRST leg (probe P10a).
                    set_attribute(animation_el, "done", "true");
                    // JS: this.win.setTimeout(() => this.win.close(),
                    //     SUCCESS_CLOSE_MS); (:355) — the deferred
                    //     SECOND leg; the delay VERBATIM (probe P10b).
                    //     The JS arrow is a pure zero-arg delegation —
                    //     the Box wraps win_close ITSELF (clippy
                    //     redundant_closure accepted).
                    set_timeout_close(Box::new(win_close), SUCCESS_CLOSE_MS);
                }),
                js_max(0.0, remaining),
            );
        }
        Err(e) => {
            // JS: animation.removeAttribute("showing"); (:360) — probe
            //     P12b.
            remove_attribute(animation_el, "showing");
            // JS: this.openerWindow.gZenShareManager?.showCreateError(e);
            //     (:361) — the OPTIONAL chain is HOST-SIDE (the nullish
            //     manager → NO call — probe P13a); the caught value
            //     travels AS DATA (probe P13c).
            show_create_error(opener_win_el, e);
            // JS: dialog.getButton("accept").disabled = false; (:362) —
            //     the accept re-enable (probe P12c).
            let accept = get_button("accept");
            set_button_disabled(accept, false);
            // JS: this.isSharing = false; (:363) — probe P12d.
            set_is_sharing(false);
        }
    }
}
