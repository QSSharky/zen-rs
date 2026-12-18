// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed actor-message name used by `sendNotify` (observed constant).
const ZEN_BOOST_NOTIFY_MESSAGE: &str = "ZenBoost:Notify";

/// Fixed notify topic used by `onPickerSelection` (observed constant).
const SELECTOR_PICKER_PICKED_TOPIC: &str = "selector-picker-picked";

/// Fixed actor-message name used by `sendZapBarUpdate` (observed constant,
/// `ZenBoostsChild.sys.mjs:405`).
const ZAP_BAR_UPDATE_MESSAGE: &str = "ZenBoost:ZapBarUpdate";

/// Observed payload object `{ topic, msg }` built by `sendNotify`
/// (`ZenBoostsChild.sys.mjs:437`). Only the two observed fields are
/// carried; no other members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotifyPayload<'a> {
    /// Observed field `topic` (the notify topic string).
    pub topic: &'a str,
    /// Observed field `msg` (optional; JS default `null` → `None`).
    pub msg: Option<&'a str>,
}

/// Clean-room `sendNotify(topic, msg = null)`. Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:436-438` (Q0674)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn send_notify(
    topic: &str,
    msg: Option<&str>,
    send_async_message: impl FnOnce(&str, NotifyPayload),
) {
    send_async_message(ZEN_BOOST_NOTIFY_MESSAGE, NotifyPayload { topic, msg });
}

/// Clean-room `onPickerSelection(cssSelector)`. Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:318-320` (Q0664)
/// details: archive/FINDINGS_batches_B033.md.
pub fn on_picker_selection(
    css_selector: &str,
    send_notify_dispatch: impl FnOnce(&str, Option<&str>),
) {
    send_notify_dispatch(SELECTOR_PICKER_PICKED_TOPIC, Some(css_selector));
}

/// Opaque carrier for one zapped-entry element of `entries`.
///
/// Observation: `sendZapBarUpdate(entries)` doc
/// (`ZenBoostsChild.sys.mjs:399-403`): "Sends the current zap list to the
/// chrome bar", `@param {{selector: string, count: number}[]} entries The
/// zapped selectors`. The observed caller builds each element as
/// `{ selector, count }` (`ZenZapOverlayChild.sys.mjs:171-178`: `count` from
/// `querySelectorAll(selector).length`, `0` on an invalid selector). The
/// delegation (`:404-406`) forwards the array into the `{ entries }` payload
/// without inspecting elements; the element members are NOT observed at this
/// position and are not fabricated — an opaque type marker only (same pattern
/// as `MozBrowser` B008, `ToastShowOptions` B009).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZapBarEntry;

/// Observed payload object `{ entries }` built by `sendZapBarUpdate`
/// (`ZenBoostsChild.sys.mjs:405`, shorthand for `{ entries: entries }`).
/// Only the one observed field is carried; no other members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarUpdatePayload<'a> {
    /// Observed field `entries` (the zapped-selector entries array).
    pub entries: &'a [ZapBarEntry],
}

/// Clean-room `sendZapBarUpdate(entries)`. Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:404-406` (Q0671,Q0672)
/// details: archive/FINDINGS_batches_B033.md.
pub fn send_zap_bar_update(
    entries: &[ZapBarEntry],
    send_to_zap_bar: impl FnOnce(&str, ZapBarUpdatePayload),
) {
    send_to_zap_bar(ZAP_BAR_UPDATE_MESSAGE, ZapBarUpdatePayload { entries });
}

/// Fixed actor-query message name used by `addZapSelector` (observed
/// constant, `ZenBoostsChild.sys.mjs:328`; the same name is also used by
/// the sibling `clearZapSelectors` `:342` and `removeZapSelector` `:357` —
/// separate queue positions — modeled in B301 (clear_zap_selectors /
/// remove_zap_selector below)).
const ZAP_SELECTOR_MESSAGE: &str = "ZenBoost:ZapSelector";

/// Fixed `action` field of the `addZapSelector` payload (observed constant,
/// `ZenBoostsChild.sys.mjs:329`: `action: "add"`).
const ZAP_SELECTOR_ADD_ACTION: &str = "add";

/// Observed default `mode` of `addZapSelector` (JS default parameter
/// `mode = "zap"`, `ZenBoostsChild.sys.mjs:326`; doc `:324`: `"zap" hides
/// the selection, "focus" hides everything else`).
const DEFAULT_ZAP_MODE: &str = "zap";

/// Observed payload object `{ action, selector, domain, mode }` built by
/// `addZapSelector` (`ZenBoostsChild.sys.mjs:328-333`). Only the four
/// observed fields are carried; no other members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapSelectorAddPayload<'a> {
    /// Observed field `action` (the fixed `"add"` action).
    pub action: &'a str,
    /// Observed field `selector` (the selector to add).
    pub selector: &'a str,
    /// Observed field `domain` (from the private `#hostWithoutPort` getter;
    /// JS `undefined` → `None`).
    pub domain: Option<&'a str>,
    /// Observed field `mode` (`"zap"` or `"focus"`; default `"zap"`).
    pub mode: &'a str,
}

/// Clean-room `addZapSelector(selector, mode = "zap")`. Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:326-334` (Q0656,Q0665)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn add_zap_selector(
    selector: &str,
    domain: Option<&str>,
    mode: Option<&str>,
    send_query: impl FnOnce(&str, ZapSelectorAddPayload),
) {
    send_query(
        ZAP_SELECTOR_MESSAGE,
        ZapSelectorAddPayload {
            action: ZAP_SELECTOR_ADD_ACTION,
            selector,
            domain,
            mode: mode.unwrap_or(DEFAULT_ZAP_MODE),
        },
    );
}

/// Clean-room `get hostWithoutPort()` — the port-less host of the current page, used as the `domain` field of the zap/selector messages (Q0656)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn host_without_port(host: Option<&str>) -> Option<&str> {
    host.map(|h| h.split_once(':').map_or(h, |(before, _)| before))
}

// --- B300: the child event/state/message trio (Q0671/Q0663/Q0688) ---

// --- Q0671: isZapModeEnabled (ZenBoostsChild.sys.mjs:242) ---

/// The fixed state value `STATES.ZAP` (observed constant,
/// `ZenBoostsChild.sys.mjs:24` — the STATES table :22-26 is
/// NONE: «none» / ZAP: «zap» / PICKER: «picker»; only ZAP is
/// observed at this position). The field initialisers
/// (#currentState = STATES.NONE :14, #zapMode = «zap» :20) are
/// HOST-SIDE state — the current values ride the arguments.
const ZAP_STATE: &str = "zap";

/// Clean-room `#isZapModeEnabled(mode)` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:242-247`, Q0671 — size 6): the state-and-
/// mode check — `#currentState === STATES.ZAP && (!mode || #zapMode
/// === mode)`. The state reads are HOST-SIDE (current_state /
/// zap_mode ride the arguments); `mode` — the JSDoc-optional param
/// (:239-240 — NO code default): Option<&str>, None = undefined.
/// QUIRKS (probe b300_probe.js U1a-U1j): (1) the && SHORT-CIRCUIT —
/// a state mismatch returns false WITHOUT comparing mode (U1d —
/// mirrored); (2) the `!mode` FALSY mirror — None / Some(«») → the
/// unrestricted branch (U1f/U1g — the B238 truthiness family); (3)
/// === CASE-SENSITIVE (U1i — «ZAP» state / «ZAPS» mode → false);
/// (4) the return is STRICTLY boolean (U1j — the && mirror). The
/// leading-`#` convention is DROPPED (B171).
pub fn is_zap_mode_enabled(current_state: &str, zap_mode: &str, mode: Option<&str>) -> bool {
    // JS: this.#currentState === ZenBoostsChild.STATES.ZAP && ...
    if current_state != ZAP_STATE {
        // The && SHORT-CIRCUIT — the mode NEVER compared.
        return false;
    }
    // JS: (!mode || this.#zapMode === mode) — the falsy mirror:
    // None / «» → the unrestricted branch.
    match mode {
        None => true,
        Some("") => true,
        Some(m) => zap_mode == m,
    }
}

// --- Q0663: handleZapEvent (ZenBoostsChild.sys.mjs:79) ---

/// The OVERLAY_EVENTS list (observed VERBATIM literals,
/// `ZenBoostsChild.sys.mjs:28-35` — 6 members).
const OVERLAY_EVENTS: [&str; 6] = [
    "click",
    "pointerdown",
    "pointermove",
    "pointerup",
    "scroll",
    "resize",
];

/// The PREVENTABLE_EVENTS list (observed VERBATIM literals,
/// `ZenBoostsChild.sys.mjs:39-62` — 22 members).
const PREVENTABLE_EVENTS: [&str; 22] = [
    "click",
    "pointerdown",
    "pointermove",
    "pointerup",
    "mousemove",
    "mousedown",
    "mouseup",
    "mouseenter",
    "mouseover",
    "mouseout",
    "mouseleave",
    "touchstart",
    "touchmove",
    "touchend",
    "dblclick",
    "auxclick",
    "keypress",
    "contextmenu",
    "pointerenter",
    "pointerover",
    "pointerout",
    "pointerleave",
];

/// Opaque carrier for the DOM event object — the ONLY observed
/// member is `type` (:80/:83 — it rides the `event_type` argument);
/// the object itself forwards into the overlay seam by identity
/// (the ZapBarEntry B033 opaque-marker precedent — no members are
/// fabricated).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZapEvent;

/// Clean-room `handleZapEvent(event)` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:79-86`, Q0663 — size 8): the event
/// dispatcher — the ALL_EVENTS_SET.has(event.type) gate → the
/// overlay handleEvent(event, PREVENTABLE_SET.has(event.type)).
/// The set members are the TWO port-side VERBATIM literal arrays
/// (:28-35 + :39-62); ALL_EVENTS_SET = Set([...OVERLAY,
/// ...PREVENTABLE]) (:65-68) — the UNION membership (the 28-4
/// duplicate members dedup by the Set — 24 unique; the dedup is
/// UNOBSERVABLE from has() — the union check mirrors it);
/// PREVENTABLE_SET = Set(PREVENTABLE) (:70). QUIRKS (probe
/// b300_probe.js U2a-U2h): (1) a non-member type → ZERO calls
/// (U2e/U2f); (2) a member in BOTH arrays (click / pointerdown /
/// pointermove / pointerup) → ONE call with true (U2b — the union,
/// not two calls); (3) the overlay-only members (scroll / resize)
/// → the call with false (U2a/U2g); (4) the event object forwards
/// by identity (U2h — the host-side bridging behind the opaque
/// marker).
pub fn handle_zap_event(
    event: &ZapEvent,
    event_type: &str,
    handle_event: impl FnOnce(&ZapEvent, bool),
) {
    // JS: if (ZenBoostsChild.ALL_EVENTS_SET.has(event.type)) { —
    //     the union membership (OVERLAY + PREVENTABLE).
    if OVERLAY_EVENTS.contains(&event_type) || PREVENTABLE_EVENTS.contains(&event_type) {
        // JS: this.#overlay.handleEvent(event,
        //     ZenBoostsChild.PREVENTABLE_SET.has(event.type));
        handle_event(event, PREVENTABLE_EVENTS.contains(&event_type));
    }
}

// --- Q0688: sendToZapBar (ZenBoostsChild.sys.mjs:415) ---

/// Clean-room `#sendToZapBar(name, data)` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:415-421`, Q0688 — size 7): the zap-bar
/// message sender — `try { this.sendAsyncMessage(name, data); }
/// catch { /* Actor already destroyed. */ }`. The GENERIC data
/// carrier <D> (the B296 precedent — the observed call sites build
/// DIFFERENT payloads: { visible: true } at :290, the
/// ZapBarUpdatePayload at :405 — no shape is fabricated here).
/// The seam mirrors the family shape (send_notify Q0690 —
/// FnOnce(&str, payload)). QUIRK (probe b300_probe.js U3a-U3d):
/// the try-CATCH drop path (the destroyed-actor silence) is
/// HOST-SIDE — the Rust seams are TOTAL, the port body = the
/// single call; the name + data ride VERBATIM (any type,
/// U3c/U3d); NO return (U3a/U3b — undefined). The port CLOSES the
/// send_to_zap_bar seam loop held by the DONE send_zap_bar_update
/// (the B299 observe-seam precedent). NOTE: the seam-PARAM name in
/// send_zap_bar_update (:75) shadows this module fn INSIDE that
/// body — the existing port behaviour is UNCHANGED (the local
/// binding wins; B299 fn-vs-param precedent). The leading-`#`
/// convention is DROPPED (B171).
pub fn send_to_zap_bar<D>(name: &str, data: D, send_async_message: impl FnOnce(&str, D)) {
    // JS: try { this.sendAsyncMessage(name, data); } catch {
    //     // Actor already destroyed.
    // }
    send_async_message(name, data);
}

// --- B301: the zap-selector message trio (Q0679/Q0680/Q0669) ---

// --- Q0679: clearZapSelectors (ZenBoostsChild.sys.mjs:340) ---

/// The fixed action of the `clearZapSelectors` payload (observed
/// constant, `ZenBoostsChild.sys.mjs:343`: `action: «clear»`).
const ZAP_SELECTOR_CLEAR_ACTION: &str = "clear";

/// The fixed selector of the `clearZapSelectors` payload (observed
/// constant, `ZenBoostsChild.sys.mjs:344`: `selector: «*»` — the
/// wildcard clear-all).
const ZAP_SELECTOR_CLEAR_SELECTOR: &str = "*";

/// Observed payload object `{ action, selector, domain, mode, selectors }`
/// built by `clearZapSelectors` (`ZenBoostsChild.sys.mjs:342-348`).
/// Only the five observed fields are carried; no other members are
/// fabricated. DIFFERENTIAL vs the add-payload (:328-333 — four
/// fields): the FIVE-field shape + the wildcard selector + the
/// clear-list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapSelectorClearPayload<'a> {
    /// Observed field `action` (the fixed `"clear"` action).
    pub action: &'a str,
    /// Observed field `selector` (the fixed wildcard `"*"`).
    pub selector: &'a str,
    /// Observed field `domain` (from the private `#hostWithoutPort`
    /// getter; JS `undefined` → `None`; rides RAW — NO falsy guard
    /// here, unlike get_zap_selectors — probe U1d/U1e).
    pub domain: Option<&'a str>,
    /// Observed field `mode` (`"zap"` or `"focus"`; required param —
    /// NO default — probe U1f).
    pub mode: &'a str,
    /// Observed field `selectors` (JS default `null` → `None`; the
    /// clear-list array otherwise — `[]` (empty) is DISTINCT from
    /// `null` — probe U1c).
    pub selectors: Option<&'a [&'a str]>,
}

/// Clean-room `clearZapSelectors(mode, selectors = null)`
/// (`src/zen/boosts/actors/ZenBoostsChild.sys.mjs:340-349`, Q0679 —
/// size 10): the wildcard selector-clear sender — the
/// `#hostWithoutPort` read is HOST-SIDE (domain rides RAW — NO
/// guard); the payload `{ action: «clear», selector: «*», domain,
/// mode, selectors }` — the action + the wildcard selector are
/// port-side VERBATIM constants; the message name is the SHARED
/// `ZAP_SELECTOR_MESSAGE` (the B033 add-port noted the siblings —
/// this port + remove_zap_selector CLOSE that loop). QUIRKS (probe
/// b301_probe.js U1a-U1f): (1) the `selectors` default null → None;
/// `[]` rides DISTINCT (U1a/U1c); (2) the domain rides RAW
/// (undefined/«» — no falsy guard — U1d/U1e); (3) mode is REQUIRED
/// (no default — U1f); (4) NO return (undefined).
pub fn clear_zap_selectors(
    mode: &str,
    selectors: Option<&[&str]>,
    domain: Option<&str>,
    send_query: impl FnOnce(&str, ZapSelectorClearPayload),
) {
    // JS: this.sendQuery("ZenBoost:ZapSelector", { action: "clear",
    //     selector: "*", domain, mode, selectors });
    send_query(
        ZAP_SELECTOR_MESSAGE,
        ZapSelectorClearPayload {
            action: ZAP_SELECTOR_CLEAR_ACTION,
            selector: ZAP_SELECTOR_CLEAR_SELECTOR,
            domain,
            mode,
            selectors,
        },
    );
}

// --- Q0680: removeZapSelector (ZenBoostsChild.sys.mjs:355) ---

/// The fixed action of the `removeZapSelector` payload (observed
/// constant, `ZenBoostsChild.sys.mjs:358`: `action: «remove»`).
const ZAP_SELECTOR_REMOVE_ACTION: &str = "remove";

/// Observed payload object `{ action, selector, domain, mode }` built
/// by `removeZapSelector` (`ZenBoostsChild.sys.mjs:357-362`) — the
/// FOUR-field shape (the add-payload differential: the action value
/// «remove»). Only the four observed fields are carried; no other
/// members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapSelectorRemovePayload<'a> {
    /// Observed field `action` (the fixed `"remove"` action).
    pub action: &'a str,
    /// Observed field `selector` (the selector to remove — rides RAW,
    /// «» + specials included — probe U2c/U2e).
    pub selector: &'a str,
    /// Observed field `domain` (from the private `#hostWithoutPort`
    /// getter; JS `undefined` → `None`; rides RAW — NO falsy guard —
    /// probe U2d).
    pub domain: Option<&'a str>,
    /// Observed field `mode` (`"zap"` or `"focus"`; the JS default
    /// `"zap"` → `DEFAULT_ZAP_MODE` — probe U2b).
    pub mode: &'a str,
}

/// Clean-room `removeZapSelector(selector, mode = «zap»)`
/// (`src/zen/boosts/actors/ZenBoostsChild.sys.mjs:355-363`, Q0680 —
/// size 9): the single-selector remove sender — the
/// `#hostWithoutPort` read is HOST-SIDE (domain rides RAW); the
/// payload `{ action: «remove», selector, domain, mode }` — the
/// action is a port-side VERBATIM constant; the message name is the
/// SHARED `ZAP_SELECTOR_MESSAGE` (the B033-loop closer, as above);
/// the mode default «zap» reuses the ported `DEFAULT_ZAP_MODE` (the
/// add-port precedent — `unwrap_or`). QUIRKS (probe
/// b301_probe.js U2a-U2e): (1) the mode default (U2b); (2) the
/// selector rides RAW («» + specials — U2c/U2e); (3) the domain
/// rides RAW (no guard — U2d); (4) NO return (undefined).
pub fn remove_zap_selector(
    selector: &str,
    domain: Option<&str>,
    mode: Option<&str>,
    send_query: impl FnOnce(&str, ZapSelectorRemovePayload),
) {
    // JS: this.sendQuery("ZenBoost:ZapSelector", { action: "remove",
    //     selector, domain, mode }); — the mode default «zap».
    send_query(
        ZAP_SELECTOR_MESSAGE,
        ZapSelectorRemovePayload {
            action: ZAP_SELECTOR_REMOVE_ACTION,
            selector,
            domain,
            mode: mode.unwrap_or(DEFAULT_ZAP_MODE),
        },
    );
}

// --- Q0669: getZapSelectors (ZenBoostsChild.sys.mjs:206) ---

/// Fixed actor-query message name used by `getZapSelectors`
/// (observed constant, `ZenBoostsChild.sys.mjs:212`).
const GET_ZAP_SELECTORS_MESSAGE: &str = "ZenBoost:GetZapSelectors";

/// Clean-room `getZapSelectors()` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:206-213`, Q0669 — size 8): the selectors
/// fetch — the `#hostWithoutPort` read is HOST-SIDE (domain:
/// Option<&str>); the `if (!domain) { return null; }` GUARD is the
/// FALSY mirror (None / «» → the null return — the B238 truthiness
/// family — probe U3b/U3c); the valid path returns the sendQuery
/// result — the JSDoc-documented Promise (:203-204) rides as the
/// OPAQUE u64 handle carrier (the mission handle precedent); the
/// message name + the domain ride VERBATIM (probe U3d/U3f). The
/// seam shape mirrors the family (add_zap_selector Q0678 —
/// (name, arg)); here the second argument is the PLAIN domain
/// string (the payload-object differential — probe U3a). QUIRKS:
/// (1) the falsy guard — ZERO query legs on the null path
/// (U3b/U3c); (2) the handle passthrough (U3e). This is a PUBLIC
/// method (no `#`) — the name rides as-is.
pub fn get_zap_selectors(
    domain: Option<&str>,
    send_query: impl FnOnce(&str, &str) -> u64,
) -> Option<u64> {
    // JS: const domain = this.#hostWithoutPort; if (!domain) {
    //     return null;
    // }
    let d = match domain {
        Some(d) if !d.is_empty() => d,
        // The FALSY mirror — the null return (the query NEVER runs).
        _ => return None,
    };
    // JS: return this.sendQuery("ZenBoost:GetZapSelectors", domain);
    // — the Promise result rides as the opaque handle.
    Some(send_query(GET_ZAP_SELECTORS_MESSAGE, d))
}
