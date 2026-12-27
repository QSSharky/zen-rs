// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room port of the URL-bar-only getter (`:331-333`, Q1762): the original is a property getter returning the private state
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn is_urlbar_only(urlbar_only: bool) -> bool {
    urlbar_only
}

/// Clean-room port of the view-close hook (`:427-429`, Q1769): the original is a single delegation — the hook calls the private
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn on_view_close(close_unless_navigating: impl Fn()) {
    close_unless_navigating();
}

// --- B178: the xulStore size TRIO (Q1771+Q1772+Q1773 —
//     ZenLittleWindow.sys.mjs; the established home for this
//     file's real ports — the lib.rs struct carries the early-batch
//     scaffolding mocks, kept untouched).

/// The xulStore document URL the little-window size entries live
/// under — the original binds it via the `AppConstants` import
/// (`AppConstants.BROWSER_CHROME_URL`, a Gecko constant — the
/// import binding itself is FFI-side, the B173 precedent); the
/// VALUE is a port-owned literal (probe P-T2 pins it verbatim).
const STORE_URL: &str = "chrome://browser/";
/// The xulStore document id — the module-level literal
/// `LITTLE_WINDOW_STORE_ID = "zen-little-window"` (the DASHED form
/// — probe P-T2: the underscore variant addresses a DIFFERENT
/// store). SHARED by the reader (Q1772) and the writer (Q1773) —
/// the ONE source (the B173 PREF_NAME-sharing precedent).
const STORE_ID: &str = "zen-little-window";

/// The `parseInt(text, 10)` emulation — base-10 PREFIX semantics:
/// leading whitespace stripped, optional sign, longest digit run;
/// NO digits → None (the JS NaN — the reader's fallback path). The
/// prefix behaviour is reproduced ("42abc" → 42 — probe S5; the
/// quirk is recorded, not fixed). DOMAIN note (recorded): the i64
/// parse answers None on overflow → the fallback, while the JS
/// float domain would carry 1e20-class magnitudes — the observed
/// input domain (pixel sizes) never reaches it.
fn parse_int_10(text: &str) -> Option<i64> {
    let trimmed = text.trim_start();
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    let digits = &trimmed[start..i];
    let parsed: i64 = digits.parse().ok()?;
    Some(if negative { -parsed } else { parsed })
}

/// The `Math.round` emulation — half-up (toward +∞): `floor(v +
/// 0.5)` — 42.5→43 AND -2.5→-2 (the ASYMMETRY is the JS contract;
/// probe R2; -0.5 → 0.0 → String "0" matches the JS String(-0)).
fn js_math_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

// --- Q1771: windowSize (ZenLittleWindow.sys.mjs:34) ---

/// Clean-room port: the little-window size getter (`get
/// windowSize()`, `src/zen/little-window/ZenLittleWindow.sys.mjs:34`,
/// Q1771 — the exact own line): the size of the little window that
/// is showing a page — the one the user last left one at, if any.
/// The answer is the pair (width, height) — the object-literal key
/// order is preserved (width FIRST, probe W5). BOTH fields go
/// through the `stored` reader port (the Q1772 unit — SINGLE
/// SOURCE, structural sharing — the B173 precedent) with the
/// port-owned literals: width fallback 1200 / min 400, height
/// fallback 800 / min 300 (`LITTLE_WINDOW_WIDTH`/`_MIN_WIDTH`/
/// `_HEIGHT`/`_MIN_HEIGHT` — probe W1-W4). The nested-closure
/// declaration inside the getter IS the Q1772 queue unit (recorded;
/// the B178 cluster's defining observation).
#[must_use]
pub fn window_size(get_value: impl Fn(&str, &str, &str) -> Option<String>) -> (i64, i64) {
    // JS: return {
    //   width: stored("width", LITTLE_WINDOW_WIDTH, LITTLE_WINDOW_MIN_WIDTH),
    //   height: stored("height", LITTLE_WINDOW_HEIGHT, LITTLE_WINDOW_MIN_HEIGHT),
    // };
    let width = stored(&get_value, "width", 1200, 400);
    let height = stored(&get_value, "height", 800, 300);
    (width, height)
}

// --- Q1772: stored (ZenLittleWindow.sys.mjs:35) ---

/// Clean-room port: the stored-size reader (`stored`,
/// `src/zen/little-window/ZenLittleWindow.sys.mjs:35`, Q1772 —
/// the exact own line; the NESTED-CLOSURE unit the queue scans at
/// :35): `parseInt` (base 10) of the xulStore value, then
/// `Number.isFinite(value) ? Math.max(value, min) : fallback`
/// (probe S1-S6). QUIRK (recorded, not fixed): `Number.isFinite`
/// is ALWAYS true for a `parseInt` result (parseInt yields a
/// finite number or NaN — never ±Infinity), so the gate reduces to
/// parse-success; the port models it that way (parse success →
/// clamp up to min; parse failure → fallback). The xulStore
/// `getValue` hop is the host seam; the document URL + store id
/// are the port-owned literals (shared single source — see above).
/// The closure's captured free variables (URL, store id) are
/// port-owned constants; the PARAMETERS (name, fallback, min) are
/// the call-site's — forwarded verbatim (probe S1-S5).
#[must_use]
pub fn stored(
    get_value: impl FnOnce(&str, &str, &str) -> Option<String>,
    name: &str,
    fallback: i64,
    min: i64,
) -> i64 {
    // JS: const value = parseInt(
    //       Services.xulStore.getValue(AppConstants.BROWSER_CHROME_URL,
    //         LITTLE_WINDOW_STORE_ID, name), 10);
    //     return Number.isFinite(value) ? Math.max(value, min) : fallback;
    let raw = get_value(STORE_URL, STORE_ID, name);
    match raw.as_deref().and_then(parse_int_10) {
        Some(value) => value.max(min),
        None => fallback,
    }
}

// --- Q1773: rememberWindowSize (ZenLittleWindow.sys.mjs:56) ---

/// Clean-room port: the size rememberer (`rememberWindowSize({
/// width, height })`, `src/zen/little-window/ZenLittleWindow.sys.mjs:56`,
/// Q1773 — the exact own line): writes BOTH dimensions to the
/// xulStore — the loop order is width then height (probe R1); each
/// value goes through `String(Math.round(value))` — Math.round is
/// half-up (toward +∞: 42.5→43 AND -2.5→-2 — asymmetric, probe
/// R2), the String() of an integer-valued number carries no
/// decimal point. NO return value (the JS expression evaluates to
/// undefined → `()`). The `setValue` hop is the host seam; the
/// document URL + store id are the SAME port-owned literals as the
/// reader side (single source). The leading destructuring parameter
/// `{ width, height }` is modelled as two positional f64 arguments
/// (the JS number domain — the rounding contract needs the float
/// input; pixel values arrive integral).
pub fn remember_window_size(set_value: &dyn Fn(&str, &str, &str, &str), width: f64, height: f64) {
    // JS: for (const [name, value] of [
    //       ["width", width], ["height", height]]) {
    //       Services.xulStore.setValue(AppConstants.BROWSER_CHROME_URL,
    //         LITTLE_WINDOW_STORE_ID, name, String(Math.round(value)));
    //     }
    for (name, value) in [("width", width), ("height", height)] {
        set_value(STORE_URL, STORE_ID, name, &js_math_round(value).to_string());
    }
}

// --- B185: the little-window chrome getters (Q1783+Q1794 —
//     ZenLittleWindowChrome.mjs; the established home for this
//     file's ports — is_urlbar_only/on_view_close live above).

/// Clean-room port: the base-window getter (`get #baseWindow()`,
/// `src/zen/little-window/ZenLittleWindowChrome.mjs:91-93`,
/// Q1783 — size 3): the XPCOM chain
/// `window.docShell.treeOwner.QueryInterface(Ci.nsIBaseWindow)`
/// is host plumbing with no observable data — modelled as the
/// SINGLE seam call (the startup.rs:205 XPCOM-chain precedent —
/// a throw in the chain is unhandled in the JS getter:
/// recorded, not modelled); the window forwards VERBATIM to
/// the seam; the answer B stays OPAQUE (the member surface —
/// the callers write `.visibility` (:78/:83) — belongs to the
/// host side, the B172/B177 precedent); W is `?Sized` (the
/// B182 lesson — a fat window reference); the `#`-private
/// getter becomes a free function (the migration_version
/// precedent); the seam runs EXACTLY ONCE (probe BW3). Probe
/// b185_probe.js BW1-BW4, P-L, P-T2.
#[must_use]
pub fn base_window<W: ?Sized, B>(window: &W, query_base_window: impl FnOnce(&W) -> B) -> B {
    // JS: return window.docShell.treeOwner.QueryInterface(Ci.nsIBaseWindow);
    query_base_window(window)
}

/// Clean-room port: the user-context-id getter
/// (`get userContextId()`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:336-338`, Q1794 — size 3): the
/// field read — the field `#userContextId` is initialised to
/// 0 (:44) and REPLACED by `window._zenStartupUnsyncedUserContextId`
/// ONLY under a `typeof == "number"` guard (:64-66) — so the
/// field is ALWAYS a JS number; the port types it f64 (the JS
/// number domain — NO narrowing assumption: the guard checks
/// the TYPE, not the range; negative/fractional/NaN/Infinity
/// all pass — probe UC2/UC2b). IDENTITY passthrough (the
/// is_urlbar_only early-batch precedent — the same getter
/// class); the field lifecycle (init + the guard) is host-side
/// state — recorded, not modelled here. Probe b185_probe.js
/// UC1-UC3, P-L, P-T2.
#[must_use]
pub fn user_context_id(user_context_id: f64) -> f64 {
    // JS: return this.#userContextId;
    user_context_id
}

// --- B356: the little-window chrome failure/shorten PAIR
//     (Q1789+Q1817 — ZenLittleWindowChrome.mjs; the
//     established home for this file's ports — the B185
//     precedent).

/// Clean-room port: the download-failure text selector
/// (`#failureText(download)`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:245-255`, Q1789 — size 11): the
/// selection TREE — leg 1 (:246-248): `lazy.isBlocked(download)`
/// → `lazy.blockedText(download)` — the HOST-PRECOMPUTED text
/// (download_string NOT called); leg 2 (:249-251):
/// `download.error?.becauseBlockedByParentalControls` — the
/// `?.`-falsy leg is HOST-EXTRACTED as a bool — →
/// download_string(VERBATIM "downloads-state-blocked-parental-
/// controls" :250); leg 3 (default :252-254): download_string
/// of the canceled TERNARY — VERBATIM "downloads-state-canceled"
/// (:253) vs "downloads-state-failed" (:254). The BRANCH ORDER
/// is the port's (blocked > parental > canceled/default — probe
/// F5/F6); the localized lookup rides the HOST closure
/// (`lazy.downloadString` — the ZenLibraryUtils FFI getter, the
/// module's lazy-import block :11-13); the VERBATIM ids are
/// port-owned. The `#`-private convention is DROPPED (B171).
/// Seam shape: impl FnOnce(&str) -> String — each branch calls
/// the closure AT MOST ONCE (probe F7/F8). Probe b356_probe.js
/// 25/25 (pins F1-F11).
#[must_use]
pub fn failure_text(
    is_blocked: bool,
    blocked_text: String,
    because_parental: bool,
    canceled: bool,
    download_string: impl FnOnce(&str) -> String,
) -> String {
    // JS :246-248 — leg 1: isBlocked → the host-precomputed
    // blockedText (download_string NOT called).
    if is_blocked {
        return blocked_text;
    }
    // JS :249-251 — leg 2: the parental-controls id.
    if because_parental {
        // JS :250 — "downloads-state-blocked-parental-controls".
        return download_string("downloads-state-blocked-parental-controls");
    }
    // JS :252-254 — leg 3 (default): the canceled ternary.
    download_string(if canceled {
        // JS :253 — "downloads-state-canceled".
        "downloads-state-canceled"
    } else {
        // JS :254 — "downloads-state-failed".
        "downloads-state-failed"
    })
}

/// Clean-room port: the space-name shortener (`#shortenSpaceName
/// (aName)`, `src/zen/little-window/ZenLittleWindowChrome.mjs:
/// 732-750`, Q1817 — size 18): the truncation to 16 GRAPHeme
/// units — the SEGMENTATION rides the HOST (the JS
/// `lazy.graphemes.segment(aName)` — the Intl.Segmenter lazy
/// getter :25 — + the try/catch `Array.from(aName)` fallback
/// :735-737, both host-side); the port owns: the
/// `units.length <= 16` PASSTHROUGH (:739-741 — returns the
/// ORIGINAL string, NOT the join of the units — probe S6), the
/// kept arithmetic (`kept = 16 - 1 = 15` :742;
/// `head = Math.ceil(kept / 2) = 8` :743) and the head-join +
/// U+2026 ELLIPSIS + tail-join from `units.length -
/// (kept - head) = len - 7` (:745-749). The ellipsis is the
/// port-owned escape `\u{2026}` (the JS `"\u2026"` literal :747
/// — the SAME code point). The `#`-private convention is
/// DROPPED (B171). Probe b356_probe.js 25/25 (pins S1-S11, W3).
#[must_use]
pub fn shorten_space_name(original: &str, units: &[String]) -> String {
    // JS :739-741 — the passthrough: <= 16 units → the
    // ORIGINAL string (NOT the join — probe S6).
    if units.len() <= 16 {
        return original.to_string();
    }
    // JS :742-743 — kept = 16 - 1; head = Math.ceil(kept / 2).
    let kept: usize = 16 - 1;
    let head: usize = kept.div_ceil(2);
    // JS :745-749 — head-join + ELLIPSIS + tail-join from
    // units.length - (kept - head).
    let tail_start = units.len() - (kept - head);
    let head_joined: String = units[..head].join("");
    let tail_joined: String = units[tail_start..].join("");
    format!("{head_joined}\u{2026}{tail_joined}")
}

// --- B360: the CROSS-MODULE PAIR part 1 (Q1776 —
//     ZenLittleWindow.sys.mjs; the little-window chrome home —
//     B356 precedent: the real port joins chrome.rs; the glob
//     chain chrome -> little_window -> zen -> crate-root is
//     pre-existing and verified).

/// Carrier for the `screen` legs of the placement: the four
/// available-area numbers (the HOST-extracted
/// `availLeft/availWidth/availTop/availHeight` — the port never
/// reads the screen object).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenAvail {
    pub avail_left: f64,
    pub avail_width: f64,
    pub avail_top: f64,
    pub avail_height: f64,
}

/// Carrier for one center position: the two rounded coordinates
/// (the JS `{ left, top }` object — both integers: `Math.round`
/// yields integers; the i64 carrier hides the JS signed zero —
/// QUESTIONS.md record).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CenterPoint {
    pub left: i64,
    pub top: i64,
}

/// Clean-room port: the center placement (`#positionAtCenter`,
/// `src/zen/little-window/ZenLittleWindow.sys.mjs:168-176`,
/// Q1776 — size 9): an absent screen (:169-170 — the JS `!screen`
/// leg) answers None; with a screen each axis rounds (:173-174)
/// the centered coordinate with the JS `Math.round` semantics.
/// QUIRK (pinned by probe b360_probe.js C3, not fixed): JS
/// `Math.round` is `floor(x + 0.5)` for finite x — NOT the Rust
/// `f64::round` half-away-from-zero (the two DIVERGE at -0.5:
/// JS answers -0, Rust `.round()` would answer -1); the port
/// mirrors JS with `(x + 0.5).floor()`, and the i64 carrier hides
/// the signed zero (JSON.stringify(-0) is "0"). The screen rides
/// the HOST seam as `Option<ScreenAvail>` (None = the JS null —
/// an object is always truthy, recorded). The `#`-private
/// convention is DROPPED (B171). Probe b360_probe.js 27/27 (pins
/// C1-C10).
#[must_use]
pub fn position_at_center(
    width: f64,
    height: f64,
    screen: Option<ScreenAvail>,
) -> Option<CenterPoint> {
    // JS :169-170 — if (!screen) { return null; }
    let screen = screen?;
    // JS :173 — left: Math.round(screen.availLeft +
    // (screen.availWidth - width) / 2) — the JS floor(x + 0.5)
    // leg (probe C2/C3/C4).
    let left = (screen.avail_left + (screen.avail_width - width) / 2.0 + 0.5).floor() as i64;
    // JS :174 — top: Math.round(screen.availTop +
    // (screen.availHeight - height) / 2).
    let top = (screen.avail_top + (screen.avail_height - height) / 2.0 + 0.5).floor() as i64;
    Some(CenterPoint { left, top })
}

// --- B239: the urlbar-watching lifecycle QUAD (Q1801+Q1802+Q1804+Q1805 —
//     ZenLittleWindowChrome.mjs; the established home for this
//     file's ports — the B356/B360 precedent; the lib.rs struct
//     scaffolding KEPT UNTOUCHED — the state rides VALUES through
//     the seams). The Q1800 onViewClose DONE port (on_view_close,
//     top of file) carries the close_unless_navigating CLOSURE
//     seam — this batch FULFILS it with the Q1804 body port (the
//     B377 stop_swipe seam pattern, mirrored).

/// Clean-room port: the URL-bar blur handler (`#onUrlbarBlur
/// (aEvent)`, `src/zen/little-window/ZenLittleWindowChrome.mjs:431-438`,
/// Q1801 — size 8, private `#` → plain fn convention — B171): the
/// TWO-leg gate — leg 1 (:433): `!gURLBar.contains(aEvent
/// .relatedTarget)` — the DOM contains-check is HOST-EXTRACTED as
/// a bool (the B356 host-extract precedent); leg 2 (:434):
/// `!Services.prefs.getBoolPref("ui.popup.disable_autohide",
/// false)` — the pref read rides the seam (the pref_facts.rs:23
/// TWO-ARGUMENT shape `impl FnOnce(&str, bool) -> bool`) with the
/// VERBATIM pref id + the VERBATIM default false — both
/// port-owned. The `&&` SHORT-CIRCUIT is preserved: leg 1 true
/// (the blur stayed INSIDE the URL bar) → leg 2 NEVER reads the
/// pref (probe P1.1). Gate passes → `this.#closeUnlessNavigating()`
/// (:436) — the CLOSURE-INJECTION seam (the B368 precedent — the
/// host wires the Q1804 port below, or the Q1800 on_view_close
/// hook). The JS method returns undefined (no field writes — no
/// carrier). Probe b239_probe.js P1.1-P1.6.
pub fn on_urlbar_blur(
    contains_related_target: bool,
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    close_unless_navigating: impl FnOnce(),
) {
    // JS :432-435 — if (!gURLBar.contains(aEvent.relatedTarget) &&
    //     !Services.prefs.getBoolPref("ui.popup.disable_autohide",
    //         false)) {
    // The && SHORT-CIRCUIT: the left operand ALWAYS evaluates; the
    // pref leg runs ONLY when the blur left the URL bar.
    if !contains_related_target && !get_bool_pref("ui.popup.disable_autohide", false) {
        // JS :436 — this.#closeUnlessNavigating();
        close_unless_navigating();
    }
}

/// Clean-room port: the return-to-previous-application leg
/// (`#returnToPreviousApp()`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:440-449`, Q1802 — size 10, private
/// `#` → plain fn convention — B171): the TWO-part gate — part 1
/// (:442): `window._zenReturnsToPreviousApplication` — the
/// window-property FLAG, HOST-EXTRACTED as a bool (the TRUTHINESS
/// of the property value collapses host-side: undefined/absent →
/// false — the B356 host-extract precedent; the property NAME
/// rides the host closures — the port never spells it); part 2
/// (:443): `(this.#isActive || Services.focus.activeWindow ==
/// window)` — BOTH legs HOST-EXTRACTED bools (the `||`
/// short-circuit + the loose `==` window comparison are
/// host-side — the JS evaluates the activeWindow leg ONLY when
/// the flag is truthy AND isActive is false; the eager
/// host-extraction records that evaluation-order divergence).
/// Gate passes → the TWO legs in source order: `delete
/// window._zenReturnsToPreviousApplication` (:445) — the CLEAR
/// seam; then `Services.zen.returnToPreviousApplication()`
/// (:447) — the SERVICE seam. The JS method returns undefined
/// (the writes ride the seams — no carrier). Probe b239_probe.js
/// P2.1-P2.6.
pub fn return_to_previous_app(
    returns_to_previous_flag: bool,
    is_active: bool,
    is_focus_active_window: bool,
    clear_returns_flag: impl FnOnce(),
    return_to_previous_application: impl FnOnce(),
) {
    // JS :441-444 — if (window._zenReturnsToPreviousApplication &&
    //     (this.#isActive || Services.focus.activeWindow == window)) {
    if returns_to_previous_flag && (is_active || is_focus_active_window) {
        // JS :445 — delete window._zenReturnsToPreviousApplication;
        clear_returns_flag();
        // JS :447 — Services.zen.returnToPreviousApplication();
        return_to_previous_application();
    }
}

/// Clean-room port: the guarded window closer (`#
/// closeUnlessNavigating()`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:459-475`, Q1804 — size 17, private
/// `#` → plain fn convention — B171): the THREE-leg guard (:460)
/// — `!this.#urlbarOnly || this.#isNavigating ||
/// this.#isWaitingToShow` → early return (the close runs ONLY in
/// URL-bar-only mode with no navigation in flight and no pending
/// show — probe P3.1-P3.3); then the TWO synchronous legs in
/// source order: `this.#returnToPreviousApp()` (:463) — the
/// CLOSURE-INJECTION seam (the B368 precedent — the host wires
/// the Q1802 port; the Q1800 on_view_close hook at the top of
/// this file carries the SAME closure shape);
/// `this.#baseWindow.visibility = false` (:464) — the VISIBILITY
/// WRITE seam (the B185 base-window member surface — the
/// .visibility member write is host-side); then `setTimeout
/// (() => {...}, 0)` (:465-474) — the DELAY-0 scheduling rides
/// the B205 schedule_close shape: the seam takes the VERBATIM
/// delay (0 — a numeric literal, port-owned) and the CALLBACK
/// BODY is HOST-SIDE timer semantics (the B205/B237 precedent):
/// on fire — the window.closed guard (:466-468), the
/// #isNavigating re-read (:469 — LIVE state at FIRE time; the
/// staleness is unmodellable port-side), the visibility-true
/// leg (:470) or window.close() (:472). The JS method returns
/// undefined (no carrier). Probe b239_probe.js P3.1-P3.8.
pub fn close_unless_navigating(
    urlbar_only: bool,
    is_navigating: bool,
    is_waiting_to_show: bool,
    return_to_previous_app: impl FnOnce(),
    set_base_visibility: impl FnOnce(bool),
    schedule_close_check: impl FnOnce(u64),
) {
    // JS :460-462 — if (!this.#urlbarOnly || this.#isNavigating ||
    //     this.#isWaitingToShow) { return; }
    if !urlbar_only || is_navigating || is_waiting_to_show {
        return;
    }
    // JS :463 — this.#returnToPreviousApp();
    return_to_previous_app();
    // JS :464 — this.#baseWindow.visibility = false;
    set_base_visibility(false);
    // JS :465-474 — setTimeout(() => {...}, 0); — the VERBATIM
    // delay 0; the callback body is HOST-SIDE (the B205
    // precedent — documented above).
    schedule_close_check(0);
}

/// Clean-room port: the URL-bar watcher teardown (`#
/// stopWatchingUrlbar()`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:477-488`, Q1805 — size 12, private
/// `#` → plain fn convention — B171): the guard (:478-480) —
/// `!this.#isWatchingUrlbar` → early return (the state is
/// HOST-EXTRACTED as a bool; the write rides the SET seam — the
/// B238 set_style_property precedent); then the legs in source
/// order: `this.#isWatchingUrlbar = false` (:481) — the set
/// seam; `Services.obs.removeObserver(this,
/// URLBAR_NAVIGATION_TOPIC)` (:482) — the OBSERVER-REMOVAL seam
/// with the VERBATIM topic literal "urlbar-user-start-navigation"
/// (:30 — port-owned; the observer IDENTITY `this` rides the
/// host closure capture — no numeric handle exists in this
/// family, the B238 spaces_lifecycle (handle, topic) shape
/// adapted); then the TWO gURLBar legs (:483-487) — BOTH gated
/// by the HOST-EXTRACTED presence bool (the `window.gURLBar?.`
/// optional chains — the B356 host-extract precedent):
/// `controller.removeListener(this)` (:483 — the listener
/// identity host-captured) and `inputField.removeEventListener(
/// "blur", this.#urlbarBlurListener)` (:484-487 — the VERBATIM
/// event literal "blur", port-owned; the listener host-captured).
/// QUIRK (recorded NOT fixed): the `?.` guards ONLY the gURLBar
/// link — a present-but-memberless gURLBar would throw TypeError
/// in the JS (host-side; the port's presence gate SKIPS — the
/// B133 no-throw-path discipline family). The JS method returns
/// undefined (no carrier). Probe b239_probe.js P4.1-P4.8.
pub fn stop_watching_urlbar(
    is_watching_urlbar: bool,
    set_watching_urlbar: impl FnOnce(bool),
    urlbar_present: bool,
    remove_observer: impl FnOnce(&str),
    remove_controller_listener: impl FnOnce(),
    remove_input_blur_listener: impl FnOnce(&'static str),
) {
    // JS :478-480 — if (!this.#isWatchingUrlbar) { return; }
    if !is_watching_urlbar {
        return;
    }
    // JS :481 — this.#isWatchingUrlbar = false;
    set_watching_urlbar(false);
    // JS :482 — Services.obs.removeObserver(this,
    //     URLBAR_NAVIGATION_TOPIC); — the VERBATIM topic (:30).
    remove_observer("urlbar-user-start-navigation");
    // JS :483-487 — window.gURLBar?.controller.removeListener(this);
    //     window.gURLBar?.inputField.removeEventListener("blur",
    //         this.#urlbarBlurListener);
    if urlbar_present {
        remove_controller_listener();
        // JS :484-487 — the VERBATIM event literal "blur".
        remove_input_blur_listener("blur");
    }
}

// --- B240: the container cluster CORE (Q1820+Q1821+Q1822+Q1823+Q1824 —
//     ZenLittleWindowChrome.mjs; the established home for this
//     file's ports — the B356/B360/B239 precedent; the lib.rs struct
//     scaffolding KEPT UNTOUCHED — the state rides VALUES through
//     the seams). The five rows form the container-pill/popup CORE:
//     the current-context-id getter, the popup filler, the pill
//     painter, the space-writer and the menu-command handler. The
//     host wires the siblings: set_container's seams carry the
//     Q1823/Q1822 siblings (the B368 closure-injection precedent);
//     the Q1821/Q1822 legs consume the Q1820 getter output.
//     buildContainerPill (Q1819, :770 s23) REJECTED from the slice:
//     straight-line XUL-fragment DOM construction (parseXULToFragment
//     + querySelector + prepend) with NO port-side logic — the B239
//     pseudo-image-trio rejection class; the listener-registration
//     rows (Q1791 rememberSize / Q1796 onActivate / Q1797
//     addEventListener) stay for later batches (the registration
//     itself is host-side — temporal listener semantics).

/// The `DEFAULT_CONTAINER_L10N_ID` module literal (:27 — the
/// port-owned VALUE "zen-workspace-default-profile"); SHARED by the
/// popup filler (Q1821, :812) and the pill painter (Q1822, :836) —
/// the ONE source (the B173/B178 STORE_ID-sharing precedent).
const DEFAULT_CONTAINER_L10N_ID: &str = "zen-workspace-default-profile";

/// JS truthiness of a NUMBER: 0 (and -0) and NaN are FALSY;
/// everything else (negatives, fractions, +/-Infinity) is TRUTHY —
/// the `typeof == "number"` guard at :64 admits the WHOLE JS number
/// domain into #userContextId (the B185/Q1794 domain note), so the
/// ternary gate at :818 must model the full domain. (The host-side
/// js_truthy in migration_items.rs answers the serde-Value domain —
/// a DIFFERENT domain; this is the f64-domain sibling.)
fn js_number_truthy(value: f64) -> bool {
    value != 0.0 && !value.is_nan()
}

/// Carrier for the public-identity legs of the pill gate (the B360
/// ScreenAvail precedent — the port NEVER reads the identity
/// OBJECT; the member surface (`identity.icon` :828 /
/// `identity.color` :833) is host-extracted — the B172/B177/B185
/// member-surface family).
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerIdentity {
    pub icon: String,
    pub color: String,
}

/// Carrier for the `createUserContextMenu` OPTIONS object (:803-808
/// — the B360 carrier precedent applied to an options literal; ALL
/// THREE boolean legs are port-owned VERBATIM: true / true / false).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContainerMenuOptions {
    pub is_context_menu: bool,
    pub exclude_user_context_id: f64,
    pub show_default_tab: bool,
    pub show_add_container: bool,
}

/// Clean-room port: the current-user-context-id getter (`get
/// #currentUserContextId()`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:794-800`, Q1820 — size 7, private `#`
/// → plain fn convention — B171): the tab leg (:795) —
/// `window.gBrowser?.selectedTab` — is HOST-EXTRACTED as a presence
/// bool (the B356 host-extract precedent; the `?.` here is COMPLETE
/// coverage — gBrowser absent OR selectedTab undefined BOTH answer
/// falsy with NO TypeError path, unlike the B239 Q1805 memberless
/// quirk); the gate (:796) — `!tab || tab.hasAttribute("zen-empty-tab")`
/// — keeps the `||` SHORT-CIRCUIT port-side (the attribute seam runs
/// ONLY when the tab is present) with the VERBATIM attribute id
/// "zen-empty-tab" port-owned; the early answer (:797) is the FIELD
/// value `this.#userContextId` — f64 domain (the B185/Q1794 note:
/// the field admits the whole JS number domain). The fall-through
/// answer (:799) — `tab.userContextId ?? 0` — the VERBATIM default
/// 0 port-owned; the tab property is HOST-EXTRACTED as Option<f64>
/// (None = null/undefined) — QUIRK (recorded NOT fixed): JS reads
/// it LAZILY at :799 (only when the gate passed); the host extracts
/// it EAGERLY (the B239 eager-divergence class — a pure property
/// read, no side effects). The Q1794 user_context_id port (:201) is
/// the FIELD getter; THIS getter is the tab-aware sibling. Probe
/// b240_probe.js P1.1-P1.7.
#[must_use]
pub fn current_user_context_id(
    current: f64,
    tab_present: bool,
    has_attribute: impl FnOnce(&'static str) -> bool,
    tab_user_context_id: Option<f64>,
) -> f64 {
    // JS :795-798 — const tab = window.gBrowser?.selectedTab;
    //     if (!tab || tab.hasAttribute("zen-empty-tab")) {
    //         return this.#userContextId;
    //     }
    // The || SHORT-CIRCUIT: the attribute seam runs ONLY with a
    // present tab.
    if !tab_present || has_attribute("zen-empty-tab") {
        return current;
    }
    // JS :799 — return tab.userContextId ?? 0;
    tab_user_context_id.unwrap_or(0.0)
}

/// Clean-room port: the container-popup filler (`#fillContainerPopup
/// (aEvent)`, `src/zen/little-window/ZenLittleWindowChrome.mjs:802-814`,
/// Q1821 — size 13, private `#` → plain fn convention — B171): the
/// ambient call (:803-808) — `window.createUserContextMenu(aEvent,
/// {...})` — the browser global is HOST-side (the definition lives
/// in engine/browser — the utilityOverlay.js lineage; the B173
/// FFI-side family); the OPTIONS object mirrors 1:1 through the
/// ContainerMenuOptions carrier (the B360 precedent) with ALL THREE
/// boolean legs port-owned VERBATIM (isContextMenu true :804 /
/// showDefaultTab true :806 / showAddContainer false :807) and the
/// excludeUserContextId leg (:805 — `this.#currentUserContextId`,
/// the Q1820 getter output) riding the parameter. The default-item
/// leg (:809-813) — `aEvent.target.querySelector('[data-usercontextid="0"]')`
/// — is HOST-side (the selector literal rides the host); the
/// presence is HOST-EXTRACTED as a bool — FAITHFUL here: the JS read
/// at :809 is UNCONDITIONAL (no short-circuit laziness to diverge
/// from). Guard passes → the TWO legs in source order:
/// `removeAttribute("data-l10n-id")` (:811 — the VERBATIM attribute
/// id port-owned through the seam) then `label = formatValueSync
/// (DEFAULT_CONTAINER_L10N_ID)` (:812 — the SHARED port-owned
/// literal + the host-side lazy.l10n seam; the member write rides
/// the seam — B185). The JS method returns undefined (no carrier).
/// Probe b240_probe.js P2.1-P2.7.
pub fn fill_container_popup(
    exclude_user_context_id: f64,
    create_context_menu: impl FnOnce(ContainerMenuOptions),
    default_item_present: bool,
    remove_l10n_attribute: impl FnOnce(&'static str),
    get_default_label: impl FnOnce(&'static str) -> String,
    set_default_label: impl FnOnce(String),
) {
    // JS :803-808 — window.createUserContextMenu(aEvent, {
    //     isContextMenu: true,
    //     excludeUserContextId: this.#currentUserContextId,
    //     showDefaultTab: true,
    //     showAddContainer: false,
    // });
    create_context_menu(ContainerMenuOptions {
        is_context_menu: true,
        exclude_user_context_id,
        show_default_tab: true,
        show_add_container: false,
    });
    // JS :809-810 — const defaultItem = aEvent.target
    //     .querySelector('[data-usercontextid="0"]');
    //     if (defaultItem) {
    if default_item_present {
        // JS :811 — defaultItem.removeAttribute("data-l10n-id");
        remove_l10n_attribute("data-l10n-id");
        // JS :812 — defaultItem.label = lazy.l10n.formatValueSync(
        //     DEFAULT_CONTAINER_L10N_ID);
        set_default_label(get_default_label(DEFAULT_CONTAINER_L10N_ID));
    }
}

/// Clean-room port: the container-pill painter (`#updateContainerPill
/// ()`, `src/zen/little-window/ZenLittleWindowChrome.mjs:816-843`,
/// Q1822 — size 28 (>20 — the per-branch witness class), private
/// `#` → plain fn convention — B171): the local pin (:817) —
/// `this.#currentUserContextId` (the Q1820 getter output) — rides
/// the parameter; the identity gate (:818-820) — the TERNARY
/// `userContextId ? getPublicIdentityFromId(userContextId) : null`
/// — is PORT-SIDE (unlike the B239 host-folded flag: the value is
/// ALREADY a port parameter): `js_number_truthy` models the full
/// JS number domain (0/-0/NaN falsy) and the service seam runs ONLY
/// when truthy — the laziness is PRESERVED port-side. The service
/// ANSWER (object-or-null) rides Option<ContainerIdentity> (None =
/// the JS null); the identity MEMBER legs (`identity.icon` :828 /
/// `identity.color` :833) are host-extracted into the carrier at
/// gate time (the B360 precedent — the port never reads the
/// identity object; JS reads the legs inside the taken branch —
/// pure property reads, the timing recorded). The querySelector
/// legs (:821-822 — the icon/label elements) are HOST-side member
/// surface (the B185 family — the closures hold the elements). The
/// branch order is the port's: identity-present → label (:824-825 —
/// get_user_context_label with the PINNED ucid) → icon src (:826-829
/// — the VERBATIM "src" + get_container_icon_url) → hidden false
/// (:830) → color (:831-834 — the VERBATIM
/// "--zen-little-window-container-color" + get_container_color_code);
/// default → label (:836 — the SHARED DEFAULT_CONTAINER_L10N_ID
/// literal + the host-side lazy.l10n) → removeAttribute "src"
/// (:837) → hidden true (:838) → removeProperty (:839-841 — the
/// SAME VERBATIM property id). The 12-argument fan-out — the B090
/// 8-argument observe / init_updater 10-argument `#[allow
/// (clippy::too_many_arguments)]` precedent, extended for s28. The
/// JS method returns undefined (no carrier). Probe b240_probe.js
/// P3.1-P3.9.
#[allow(clippy::too_many_arguments)]
pub fn update_container_pill(
    user_context_id: f64,
    get_identity: impl FnOnce(f64) -> Option<ContainerIdentity>,
    get_user_context_label: impl FnOnce(f64) -> String,
    get_container_icon_url: impl FnOnce(&str) -> String,
    get_container_color_code: impl FnOnce(&str) -> String,
    get_default_label: impl FnOnce(&'static str) -> String,
    set_label: impl FnOnce(String),
    set_icon_attribute: impl FnOnce(&str, &str),
    remove_icon_attribute: impl FnOnce(&str),
    set_icon_hidden: impl FnOnce(bool),
    set_style_property: impl FnOnce(&'static str, String),
    remove_style_property: impl FnOnce(&'static str),
) {
    // JS :818-820 — const identity = userContextId
    //     ? ContextualIdentityService.getPublicIdentityFromId(
    //           userContextId)
    //     : null;
    // The TERNARY gate is PORT-SIDE (the truthiness of the pinned
    // number; the service seam runs ONLY when truthy — the laziness
    // preserved).
    let identity = if js_number_truthy(user_context_id) {
        get_identity(user_context_id)
    } else {
        None
    };
    // JS :823 — if (identity) { ... } else { ... } — the branch
    // selection (the service answer: object → Some / null → None).
    if let Some(identity) = identity {
        // JS :824-825 — label.value = getUserContextLabel(
        //     userContextId);
        set_label(get_user_context_label(user_context_id));
        // JS :826-829 — icon.setAttribute("src",
        //     getContainerIconURL(identity.icon));
        set_icon_attribute("src", &get_container_icon_url(&identity.icon));
        // JS :830 — icon.hidden = false;
        set_icon_hidden(false);
        // JS :831-834 — this.#containerPill.style.setProperty(
        //     "--zen-little-window-container-color",
        //     getContainerColorCode(identity.color));
        set_style_property(
            "--zen-little-window-container-color",
            get_container_color_code(&identity.color),
        );
    } else {
        // JS :836 — label.value = lazy.l10n.formatValueSync(
        //     DEFAULT_CONTAINER_L10N_ID);
        set_label(get_default_label(DEFAULT_CONTAINER_L10N_ID));
        // JS :837 — icon.removeAttribute("src");
        remove_icon_attribute("src");
        // JS :838 — icon.hidden = true;
        set_icon_hidden(true);
        // JS :839-841 — this.#containerPill.style
        //     .removeProperty("--zen-little-window-container-color");
        remove_style_property("--zen-little-window-container-color");
    }
}

/// Clean-room port: the space container-writer (`#applyContainerToSpace
/// ()`, `src/zen/little-window/ZenLittleWindowChrome.mjs:845-850`,
/// Q1823 — size 6, private `#` → plain fn convention — B171): the
/// space lookup (:846) — `gZenWorkspaces.getActiveWorkspaceFromCache()`
/// (the AMBIENT workspace global — host-side; the B173 family) —
/// answers object-or-null; the truthiness folds into the
/// HOST-EXTRACTED presence bool (an object is ALWAYS truthy — the
/// B239/B356 class); the guard passes → the FIELD write (:848) —
/// `space.containerTabId = this.#userContextId` — rides the SET
/// seam (the member write is host-side — B185) with the f64 field
/// value (the B185/Q1794 domain note). QUIRK (recorded NOT fixed):
/// the ambient lookup may throw in the JS (unhandled — the B133
/// no-throw-path family records the host obligation). The JS method
/// returns undefined (no carrier). Probe b240_probe.js P4.1-P4.7.
pub fn apply_container_to_space(
    space_present: bool,
    user_context_id: f64,
    set_container_tab_id: impl FnOnce(f64),
) {
    // JS :846-847 — const space = gZenWorkspaces
    //     .getActiveWorkspaceFromCache();
    //     if (space) {
    if space_present {
        // JS :848 — space.containerTabId = this.#userContextId;
        set_container_tab_id(user_context_id);
    }
}

/// Clean-room port: the container-menu command handler (`#setContainer
/// (aEvent)`, `src/zen/little-window/ZenLittleWindowChrome.mjs:852-871`,
/// Q1824 — size 20 (the floor-7 boundary — <=20), private `#` →
/// plain fn convention — B171): the parse (:853-856) —
/// `parseInt(aEvent.target.getAttribute("data-usercontextid"), 10)`
/// — the VERBATIM attribute id port-owned through the seam, the
/// base-10 radix embodied in the B178 parse_int_10 emulation
/// (PREFIX semantics — "12abc" → 12; the overflow-to-None
/// divergence is the recorded B178 domain note); the NaN guard
/// (:857-859) — `Number.isNaN` → early return (None = the JS NaN).
/// The legs in source order: the FIELD write (:860 —
/// `this.#userContextId = userContextId` — the SET seam, i64→f64
/// cast; the field domain is the B185/Q1794 note) →
/// `this.#applyContainerToSpace()` (:861 — the CLOSURE-INJECTION
/// seam, the B368 precedent — the host wires the Q1823 sibling);
/// the tab block (:863-869) — `const tab = gBrowser.selectedTab`
/// is HOST-EXTRACTED (QUIRK: NO `?.` at :863 — an absent
/// selectedTab THROWS TypeError in the JS at :864; the port
/// receives the host value — the B133 family records the host
/// obligation); the `!=` comparison (:864 — both sides numbers in
/// the observed domain; the port compares f64) — mismatch → the
/// FOUR legs in order: contextTabs = [tab] (:865 — the bool seam,
/// true = the singleton array / false = null — the tab identity is
/// host-side) → reopenInContainer(aEvent) (:866 — the event rides
/// the host) → contextTabs = null (:867) → removeTab (:868 — the
/// VERBATIM animate false through the seam; the options KEY is
/// host-side); match → the block is SKIPPED. The final leg (:870) —
/// `this.#updateContainerPill()` (the B368 seam — the host wires
/// the Q1822 sibling). The 8-argument fan-out — the B090 observe
/// precedent. The JS method returns undefined (no carrier). Probe
/// b240_probe.js P5.1-P5.7.
#[allow(clippy::too_many_arguments)]
pub fn set_container(
    get_attribute: impl FnOnce(&'static str) -> Option<String>,
    tab_user_context_id: f64,
    set_user_context_id: impl FnOnce(f64),
    apply_container_to_space: impl FnOnce(),
    // The DOUBLE call (:865 + :867 — the same assignment seam with
    // two values) needs FnMut — the cancel_idle_cleanup FnMut
    // precedent.
    mut set_context_tabs: impl FnMut(bool),
    reopen_in_container: impl FnOnce(),
    remove_tab: impl FnOnce(bool),
    update_container_pill: impl FnOnce(),
) {
    // JS :853-856 — const userContextId = parseInt(
    //     aEvent.target.getAttribute("data-usercontextid"), 10);
    let raw = get_attribute("data-usercontextid");
    // The B178 parse_int_10 emulation (base-10 PREFIX semantics;
    // None = the JS NaN — the overflow domain note applies).
    let parsed = raw.as_deref().and_then(parse_int_10);
    // JS :857-859 — if (Number.isNaN(userContextId)) { return; }
    let Some(user_context_id) = parsed else {
        return;
    };
    // JS :860 — this.#userContextId = userContextId;
    set_user_context_id(user_context_id as f64);
    // JS :861 — this.#applyContainerToSpace();
    apply_container_to_space();
    // JS :863-864 — const tab = gBrowser.selectedTab;
    //     if (tab.userContextId != userContextId) {
    if tab_user_context_id != user_context_id as f64 {
        // JS :865 — TabContextMenu.contextTabs = [tab];
        set_context_tabs(true);
        // JS :866 — TabContextMenu.reopenInContainer(aEvent);
        reopen_in_container();
        // JS :867 — TabContextMenu.contextTabs = null;
        set_context_tabs(false);
        // JS :868 — gBrowser.removeTab(tab, { animate: false });
        remove_tab(false);
    }
    // JS :870 — this.#updateContainerPill();
    update_container_pill();
}

// --- B241: the open-in-space UI pair (Q1818 + Q1816 —
//     ZenLittleWindowChrome.mjs; the established home for this
//     file's ports — the B356/B360/B239/B240 precedent; the lib.rs
//     scaffolding KEPT UNTOUCHED — the state rides VALUES through
//     the seams, the B235-B240 precedent). The two rows are the
//     getSpaces consumers on the UI side: the open-label updater
//     (title + l10n branch) and the spaces-popup filler (per-space
//     menuitem plans). The sibling call shortenSpaceName (Q1817,
//     DONE — the B356 port at :276) rides the CLOSURE-INJECTION seam
//     (the B368 precedent — the host wires the grapheme segmentation
//     + the port). REJECTED/DEFERRED from the slice at triage:
//     isOwnDownload Q1786 (zero-logic host-fold — the B239 rejection
//     class), openInSpaceInsteadOfFullscreen Q1814 / buildOpenInSpace
//     Q1815 / buildUrlbarCloseButton Q1813 (the listener class B240 +
//     XUL fragments + the deferred #onActivate dependency),
//     fitToUrlbar Q1810 (async .then — B224), the download family
//     Q1785/Q1787/Q1788 (async + heavy DOM + ambient).

/// The `OPEN_IN_SPACE_L10N_ID` module literal (:757 — the port-owned
/// VALUE "zen-little-window-open-in-space"); the active-branch l10n
/// id of the open label (Q1818, :755-759). PAIRED with
/// `OPEN_IN_NEW_WINDOW_L10N_ID` (the else branch) — the l10n-literal
/// pair, the B173/B178/B240 single-source discipline.
const OPEN_IN_SPACE_L10N_ID: &str = "zen-little-window-open-in-space";

/// The `OPEN_IN_NEW_WINDOW_L10N_ID` module literal (:763 — the
/// port-owned VALUE "zen-little-window-open-in-new-window"); the
/// no-active-space fallback l10n id (Q1818, :761-764).
const OPEN_IN_NEW_WINDOW_L10N_ID: &str = "zen-little-window-open-in-new-window";

/// Carrier for the per-space member surface (the B360 ContainerIdentity
/// precedent — the port NEVER reads the space OBJECT; the members are
/// host-extracted — the B172/B177/B185 member-surface family): uuid
/// (:707/:717 — BARE in the original, contract-backed; setAttribute
/// coerces non-strings but the JSDoc domain is string), icon
/// (:708-711/:715 — OPTIONAL through the `?.` — None = null/undefined),
/// name (:711 — bare, contract-backed).
#[derive(Clone, Debug, PartialEq)]
pub struct SpaceLegs {
    pub uuid: String,
    pub icon: Option<String>,
    pub name: String,
}

/// Carrier for the emitted menuitem plan (the B360 ContainerMenuOptions
/// precedent — the port computes ALL the DECISIONS; the DOM mechanics
/// ride the emit seam). The field order mirrors the JS SOURCE order
/// (:707 uuid attribute / :709-712 label attribute / :713-716 iconic
/// class + image attribute / :717-720 radio + checked attributes); the
/// host applies them in that order.
#[derive(Clone, Debug, PartialEq)]
pub struct SpaceItemPlan {
    pub uuid: String,
    pub label: String,
    pub iconic: bool,
    pub image: Option<String>,
    pub radio: bool,
}

/// Clean-room port: the open-label updater (`#updateOpenLabel()`,
/// `src/zen/little-window/ZenLittleWindowChrome.mjs:751-766`, Q1818 —
/// size 16 (<= 20 — the floor-7 test set), private `#` → plain fn
/// convention — B171): the getter (:752) — `lazy.ZenLittleWindow
/// .getSpaces()` (the AMBIENT global — host-side; the B173 family) —
/// the active member surface rides as (presence bool, name Option):
/// the object-truthiness gate (:754) folds into the PRESENCE bool
/// (the JSDoc `active: object|null` — an object is ALWAYS truthy —
/// the B239/B356 class). The title write (:753) —
/// `this.#openLabel.title = active?.name ?? ""` — the `??` catches
/// BOTH the absent active (`?.` → undefined) AND a nullish name; the
/// port folds them into ONE Option (the host obligation: the name is
/// extracted as `active.map(name)` — None when absent — the B185
/// member-write seam). The gate taken → (:755-759)
/// `document.l10n.setAttributes(this.#openLabel,
/// "zen-little-window-open-in-space", { space:
/// this.#shortenSpaceName(active.name) })` — the VERBATIM l10n id
/// port-owned (OPEN_IN_SPACE_L10N_ID); the SIBLING call (:758) rides
/// the closure-injection seam (the B368 precedent — the host wires
/// the B356 shorten_space_name + the grapheme segmentation). QUIRK
/// (recorded NOT fixed): inside the gate the JS passes active.name
/// AS-IS — a nullish name reaches shortenSpaceName as undefined
/// (probe P1.5 pins the JS behavior; the JSDoc contract excludes it —
/// cloned spaces always carry name); the port defaults the seam input
/// to "". The gate NOT taken → (:761-764)
/// `setAttributes(this.#openLabel,
/// "zen-little-window-open-in-new-window")` — the TWO-ARGUMENT call:
/// the seam models the absent third argument as None. The call sites
/// (:113 the activate listener / :120 the promiseInitialized.then)
/// are host-side temporal — the listener class NOT ported. The JS
/// method returns undefined (no carrier). Probe b241_probe.js
/// P1.1-P1.7.
pub fn update_open_label(
    active_present: bool,
    active_name: Option<String>,
    set_title: impl FnOnce(String),
    shorten_name: impl FnOnce(&str) -> String,
    set_l10n_attributes: impl FnOnce(&'static str, Option<String>),
) {
    // JS :753 — this.#openLabel.title = active?.name ?? "";
    // The ?? fold: the absent active AND the nullish name BOTH arrive
    // as None → "" (the port never reads the name when absent — the
    // host extraction contract).
    set_title(active_name.as_deref().unwrap_or("").to_string());
    // JS :754 — if (active) { ... } else { ... } — the
    // object-truthiness gate (the presence bool; the B239/B356 class).
    if active_present {
        // JS :755-759 — the space branch; the sibling call rides the
        // closure-injection seam (the B368 precedent). QUIRK
        // (recorded): a nullish name reaches the JS shortenSpaceName
        // as undefined (probe P1.5); the port defaults the seam input
        // to "" (contract-excluded).
        let name = active_name.as_deref().unwrap_or("");
        set_l10n_attributes(OPEN_IN_SPACE_L10N_ID, Some(shorten_name(name)));
    } else {
        // JS :761-764 — the fallback branch; the TWO-argument
        // setAttributes call — the seam models the absent third
        // argument as None.
        set_l10n_attributes(OPEN_IN_NEW_WINDOW_L10N_ID, None);
    }
}

/// Clean-room port: the spaces-popup filler (`#fillSpacesPopup
/// (aPopup)`, `src/zen/little-window/ZenLittleWindowChrome.mjs:702-723`,
/// Q1816 — size 22 (> 20 — the per-branch witness class), private `#` →
/// plain fn convention — B171): the getter (:703) — the ambient
/// getSpaces (host-side) — the spaces ride the carrier slice, the
/// active uuid rides the Option. The clear (:704) —
/// `aPopup.replaceChildren()` — rides the host-side seam. The per-space
/// loop (:705): the port computes ALL the DECISIONS — (1) isSvg (:708)
/// — `space.icon?.endsWith(".svg")` — the `?.` TRI-STATE
/// (undefined/false/true) collapses into the Rust bool for the two
/// downstream gates (the absent icon answers FALSY); the VERBATIM
/// ".svg" suffix port-owned. (2) label (:709-712) — the TERNARY
/// `space.icon && !isSvg ? `${space.icon}  ${space.name}` :
/// space.name` — the `&&` truthiness (the icon null/undefined/"" ALL
/// falsy → the name leg) AND the VERBATIM DOUBLE SPACE between icon
/// and name. (3) radio (:717-720) — the STRICT `===` against
/// `active?.uuid`: the absent active → undefined vs the
/// contract-backed string uuid → false (probe P2.8). QUIRK (recorded
/// NOT fixed): contract-violating data (a uuid-less space + the absent
/// active) would mark the item radio in the JS (undefined ===
/// undefined) — the port String domain excludes that leg. The DOM
/// mechanics ride the emit seam (the createXULElement "menuitem" :706
/// / the setAttribute legs / the classList.add "menuitem-iconic" :714
/// / the appendChild :721 — ALL host-side, the B185 family): the host
/// applies the SpaceItemPlan in the recorded SOURCE order — create →
/// zen-workspace-id → label → [iconic: class + image] → [radio:
/// type=radio + checked="true"] → append. The emit seam is called once
/// per space → FnMut + mut (the B240 E0382 double-call lesson applied
/// UP-FRONT). The call site (:684 the popupshowing listener) is
/// host-side temporal. The JS method returns undefined (no carrier).
/// Probe b241_probe.js P2.1-P2.10.
pub fn fill_spaces_popup(
    spaces: &[SpaceLegs],
    active_uuid: Option<String>,
    replace_children: impl FnOnce(),
    mut emit_item: impl FnMut(SpaceItemPlan),
) {
    // JS :704 — aPopup.replaceChildren();
    replace_children();
    // JS :705 — for (const space of spaces) {
    for space in spaces {
        // JS :708 — const isSvg = space.icon?.endsWith(".svg");
        // The `?.` tri-state collapses: the absent icon answers FALSY
        // for the downstream gates.
        let icon = space.icon.as_deref();
        let is_svg = icon.is_some_and(|value| value.ends_with(".svg"));
        // JS :709-712 — item.setAttribute("label", space.icon &&
        //     !isSvg ? `${space.icon}  ${space.name}` : space.name);
        // The `&&` truthiness: the "" icon is ALSO falsy → the name
        // leg; the VERBATIM double space.
        let label = match icon {
            Some(value) if !value.is_empty() && !is_svg => {
                format!("{value}  {}", space.name)
            }
            _ => space.name.clone(),
        };
        // JS :713-716 — if (isSvg) { item.classList.add(
        //     "menuitem-iconic"); item.setAttribute("image",
        //     space.icon); }
        let image = if is_svg {
            icon.map(str::to_owned)
        } else {
            None
        };
        // JS :717-720 — if (space.uuid === active?.uuid) {
        //     item.setAttribute("type", "radio");
        //     item.setAttribute("checked", "true"); }
        // The strict ===; the absent active → None vs Some(uuid) →
        // false (the contract-violating undefined leg excluded —
        // recorded in the doc).
        let radio = active_uuid
            .as_deref()
            .is_some_and(|value| value == space.uuid);
        // JS :706-721 — the host applies the plan in the source order
        // (create → uuid → label → [iconic] → [radio] → append).
        emit_item(SpaceItemPlan {
            uuid: space.uuid.clone(),
            label,
            iconic: is_svg,
            image,
            radio,
        });
    }
}

// --- B242: the deactivation lifecycle leg (Q1803 —
//     ZenLittleWindowChrome.mjs:451-457); the established home for
//     this file's ports — the B356/B360/B239/B240/B241 precedent;
//     the lib.rs scaffolding KEPT UNTOUCHED — the state rides
//     VALUES through the seams, the B235-B241 precedent). The
//     lifecycle SIBLING of the B239 ports: return_to_previous_app
//     (:417) READS the _zenReturnsToPreviousApplication flag and
//     #isActive; this leg WRITES #isActive = false and CLEARS the
//     same flag (the B239 CLEAR-seam mechanism, same shape — the
//     property NAME rides the host closures in both ports). The
//     call-site :74 — setTimeout(() => this.#onDeactivated(), 0) —
//     the DELAY-0 scheduling is host-side temporal (the B205/B237
//     precedent — timer class not ported). REJECTED/DEFERRED from
//     the slice at triage: openInSpace Q1795 (:345 s5 — zero-logic
//     ambient delegation lazy.ZenLittleWindow.openInSpace +
//     .catch(console.error) — the B239 rejection class + async),
//     onActivate Q1796 (:359 s16) / rememberSize Q1791 (:275 s19) /
//     buildContainerPill Q1819 (:770 s23 — XUL fragment +
//     onActivate + listeners — the listener-registration class
//     B240), initUrlbarOnly Q1798 (:378 s39) / showWithUrlbarReady
//     Q1806 (:490 s25) / the Settled family Q1807 (:516 s9 async) /
//     limitsApplied Q1809 (:547 s5 Promise — rAF + setTimeout
//     resolve) — async (B224), nameWindow Q1790 (:257 s17 — async +
//     getWindowTitleForBrowser monkey-patch), maybeShowIntro Q1792
//     (:295 s34 — XUL fragment + listeners), observe Q1799 (:418
//     s8) / addEventListener Q1797 (:360 s3 — canonical-name
//     collision, the queue evidence rows).

/// Clean-room port: the deactivation lifecycle leg (`#
/// onDeactivated()`, `src/zen/little-window/
/// ZenLittleWindowChrome.mjs:451-457`, Q1803 — size 7, private
/// `#` → plain fn convention — B171): the UNCONDITIONAL
/// member-write `this.#isActive = false` (:452) runs FIRST — the
/// WRITE seam (the B185 member surface — the MIRROR of the B239
/// set_base_visibility shape; the VALUE false is PORT-OWNED
/// VERBATIM, the member-write itself rides the seam; the write
/// happens even when the gate fails — the order is observable);
/// then the TWO-leg gate (:454) — `active && active != window`:
/// leg 1 `active` = the TRUTHINESS of Services.focus.activeWindow,
/// HOST-EXTRACTED as a bool (nullish → false — the B356
/// host-extract precedent; the ambient read is host-side — B173);
/// leg 2 `active != window` = the LOOSE window-identity
/// comparison, HOST-EXTRACTED as the `== window` bool (the port
/// INVERTS it — the eager host-extraction records the
/// evaluation-order divergence — the B239 precedent). Gate
/// passes → `delete window._zenReturnsToPreviousApplication`
/// (:455) — the CLEAR seam (the B239 mechanism — the SAME flag
/// return_to_previous_app (:445) clears; the property presence is
/// IRRELEVANT port-side — deleting an absent property is a
/// host-side no-op and the port NEVER reads the property; the
/// property NAME rides the host closure — the port never spells
/// it). The JS method returns undefined (no carrier). Call-site
/// :74 — setTimeout(() => this.#onDeactivated(), 0) — the
/// DELAY-0 scheduling is HOST-SIDE temporal (the B205/B237
/// precedent). Canonical-name note: zen::media::on_deactivated
/// (the Q1906 listener-adapter stub — R3, ZERO callers anywhere)
/// shares the name at the zen:: glob level — resolved by the
/// B176/B347/B401 GLOB-SHADOW precedent: zen/mod.rs binds `pub use
/// media::on_deactivated;` explicitly (the baseline export surface
/// UNCHANGED — `zen::on_deactivated` stays media's; the
/// ambiguous-glob warning stays away — the baseline count is
/// pinned); THIS port is reached via its FULL module path
/// `zen::little_window::on_deactivated` (the B242 test binary and
/// the audit attribution use exactly that path — the B218/B170
/// precedent). Probe b242_probe.js P1.1-P1.7.
pub fn on_deactivated(
    active_present: bool,
    active_is_window: bool,
    set_active: impl FnOnce(bool),
    clear_returns_flag: impl FnOnce(),
) {
    // JS :452 — this.#isActive = false;
    set_active(false);
    // JS :453-456 — const active = Services.focus.activeWindow;
    //     if (active && active != window) {
    if active_present && !active_is_window {
        // JS :455 — delete window._zenReturnsToPreviousApplication;
        clear_returns_flag();
    }
}
