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

/// Clean-room `addZapSelector(selector, mode = "zap")`. Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:326-334` (Q0678,Q0665)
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

// --- B302: the child lifecycle cluster (Q0662/Q0664/Q0665/Q0686/Q0689) ---

// --- Q0662: didDestroy (ZenBoostsChild.sys.mjs:72) ---

/// Clean-room `didDestroy()` (`src/zen/boosts/actors/ZenBoostsChild.
/// sys.mjs:72-77`, Q0662 — size 6): the actor-destruction handler —
/// the conditional zap-mode disable + the UNCONDITIONAL listener
/// removal. The state read is HOST-SIDE (current_state rides the
/// argument); the STATES.ZAP literal is the ported `ZAP_STATE`
/// (B300). The two intra-class calls are BARE dispatch seams (the
/// B297 notify-seam precedent; the host wires them to the sibling
/// ports of this batch). QUIRKS (probe b302_probe.js U1a-U1e):
/// (1) the disable fires ONLY on the strict === ZAP match («ZAP» /
/// none / picker → remove-only — U1b/U1c/U1d); (2) the removal is
/// UNCONDITIONAL — exactly one leg in every state (U1e); (3) the
/// order: disable BEFORE remove (U1a); (4) NO return (undefined).
/// The leading-camel public name rides as-is (B171: no `#` here).
pub fn did_destroy(
    current_state: &str,
    disable_zap_mode_dispatch: impl FnOnce(),
    remove_event_listeners_dispatch: impl FnOnce(),
) {
    // JS: if (this.#currentState === ZenBoostsChild.STATES.ZAP) {
    if current_state == ZAP_STATE {
        // JS: this.disableZapMode();
        disable_zap_mode_dispatch();
    }
    // JS: this.#removeEventListeners(); — UNCONDITIONAL.
    remove_event_listeners_dispatch();
}

// --- Q0664: addEventListeners (ZenBoostsChild.sys.mjs:92) ---

/// Clean-room `#addEventListeners()` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:92-104`, Q0664 — size 13): the listener
/// installer — the TWO loops over the ported VERBATIM arrays
/// (OVERLAY_EVENTS [6] + PREVENTABLE_EVENTS [22] — B300), the
/// capture literal `true` at both call sites (:97/:101). The
/// `_handleZapEvent`/`_disableZapMode` bindings (:93-94) are
/// HOST-SIDE (method identities — the host wires them); the
/// `document` rides host-side behind the seam. QUIRKS (probe
/// b302_probe.js U2a-U2e): (1) the FULL 28-leg sweep — both loops
/// UNCONDITIONAL (no guard — the remove-side differential, U3b);
/// (2) the block order: overlay-block THEN preventable-block
/// (U2b/U2c); (3) the capture is ALWAYS true (U2d); (4) the
/// written-state `#preventableEventsAdded = true` (:103) rides the
/// RETURN (B251/B287 precedent — U2e). The leading-`#` convention
/// is DROPPED (B171).
pub fn add_event_listeners(mut add_event_listener: impl FnMut(&str, bool)) -> bool {
    // JS: the bindings :93-94 are HOST-SIDE (not modelled).
    // JS: for (let event of ZenBoostsChild.OVERLAY_EVENTS) { ... }
    for event in OVERLAY_EVENTS {
        // JS: this.document.addEventListener(event, this._handleZapEvent, true);
        add_event_listener(event, true);
    }
    // JS: for (let event of ZenBoostsChild.PREVENTABLE_EVENTS) { ... }
    for event in PREVENTABLE_EVENTS {
        add_event_listener(event, true);
    }
    // JS: this.#preventableEventsAdded = true; — the written state.
    true
}

// --- Q0665: removeEventListeners (ZenBoostsChild.sys.mjs:109) ---

/// Clean-room `#removeEventListeners()` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:109-120`, Q0665 — size 12): the listener
/// remover — the overlay loop UNCONDITIONAL + the preventable loop
/// gated by the `#preventableEventsAdded` flag (host-side read →
/// argument). QUIRKS (probe b302_probe.js U3a-U3e): (1) the flag
/// gates ONLY the SECOND loop — the overlay loop always runs
/// (U3d — the 6-leg floor); (2) the flag true → the FULL 28-leg
/// sweep in the overlay-then-preventable block order (U3a); (3)
/// the capture literal true at both sites (:111/:116 — U3e); (4)
/// the written-state `#preventableEventsAdded = false` (:119) rides
/// the RETURN — INDEPENDENT of the input flag (U3c — the write is
/// unconditional). The `_handleZapEvent` handler identity is
/// HOST-SIDE (the undefined-handler no-op when the installer never
/// ran is a host concern — the port never sees the handler). The
/// leading-`#` convention is DROPPED (B171).
pub fn remove_event_listeners(
    preventable_events_added: bool,
    mut remove_event_listener: impl FnMut(&str, bool),
) -> bool {
    // JS: for (let event of ZenBoostsChild.OVERLAY_EVENTS) { ... }
    //     — UNCONDITIONAL (the flag does NOT gate this loop).
    for event in OVERLAY_EVENTS {
        // JS: this.document.removeEventListener(event, this._handleZapEvent, true);
        remove_event_listener(event, true);
    }
    // JS: if (this.#preventableEventsAdded) { — the flag gates ONLY
    //     the second loop.
    if preventable_events_added {
        // JS: for (let event of ZenBoostsChild.PREVENTABLE_EVENTS) { ... }
        for event in PREVENTABLE_EVENTS {
            remove_event_listener(event, true);
        }
    }
    // JS: this.#preventableEventsAdded = false; — the written state
    //     (unconditional — the return mirrors it).
    false
}

// --- Q0686: disableZapMode (ZenBoostsChild.sys.mjs:385) ---

/// The fixed state value `STATES.NONE` (observed constant,
/// `ZenBoostsChild.sys.mjs:23` — the guard compare :386/:424 and
/// the write target :389/:427; the STATES table :22-26 is
/// NONE: «none» / ZAP: «zap» / PICKER: «picker»).
const NONE_STATE: &str = "none";

/// Fixed message name of the zap-bar state message (observed
/// constant, `ZenBoostsChild.sys.mjs:395` — the sibling
/// `{ visible: true }` call site :290 in the NOT-ported
/// startZappingOverlay — cited in the B300 send_to_zap_bar doc).
const ZAP_BAR_STATE_MESSAGE: &str = "ZenBoost:ZapBarState";

/// The fixed notify topic of the zap-state update (observed
/// constant, `ZenBoostsChild.sys.mjs:396`).
const ZAP_STATE_UPDATE_TOPIC: &str = "zap-state-update";

/// Observed payload object `{ visible }` sent to the zap bar
/// (`ZenBoostsChild.sys.mjs:395` — `visible: false`; the sibling
/// observation `visible: true` at :290 — the B300 doc). Only the
/// one observed field is carried; no other members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarStatePayload {
    /// Observed field `visible` (the visibility flag — `false` at
    /// the disable call site).
    pub visible: bool,
}

/// Clean-room `disableZapMode()` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:385-397`, Q0686 — size 13): the zap-mode
/// shutdown — the NONE-guard + the state write + the optional-chain
/// tear-down + the listener removal + the zap-bar hidden message +
/// the notify. QUIRKS (probe b302_probe.js U4a-U4f): (1) the guard
/// is `=== STATES.NONE` ONLY — ANY other state (zap / picker /
/// «NONE» / garbage) takes the FULL disable path (U4d/U4e — the
/// state-machine differential); (2) the guard path writes NOTHING
/// and runs ZERO legs, returning None (U4a); (3) the
/// `#overlay?.tearDown()` OPTIONAL-CHAIN — the None leg skips the
/// call (U4c); the `#overlay = null` write (:392) is HOST-SIDE
/// (the Some return signals the guard pass for the host wiring);
/// (4) the written-state `#currentState = STATES.NONE` (:389)
/// rides the RETURN Some(«none») (B251/B287 — U4b); (5) the
/// payload is EXACTLY `{ visible: false }` (U4f); (6) the notify
/// msg default null rides explicitly (the family seam shape — the
/// on_picker_selection precedent); (7) the order: tear-down,
/// removal, zap-bar, notify (U4b). The leading-camel public name
/// rides as-is (B171).
pub fn disable_zap_mode(
    current_state: &str,
    tear_down: Option<impl FnOnce()>,
    remove_event_listeners_dispatch: impl FnOnce(),
    send_to_zap_bar_dispatch: impl FnOnce(&str, ZapBarStatePayload),
    send_notify_dispatch: impl FnOnce(&str, Option<&str>),
) -> Option<&'static str> {
    // JS: if (this.#currentState === ZenBoostsChild.STATES.NONE) {
    //         return;
    //     }
    if current_state == NONE_STATE {
        // The guard — NOTHING written, ZERO legs.
        return None;
    }
    // JS: this.#currentState = ZenBoostsChild.STATES.NONE; — the
    //     written state rides the RETURN (Some at the tail).
    // JS: this.#overlay?.tearDown(); — the OPTIONAL-CHAIN mirror:
    //     the None leg skips the call.
    if let Some(td) = tear_down {
        td();
    }
    // JS: this.#overlay = null; — HOST-SIDE object write (the Some
    //     return signals the guard pass for the host wiring).
    // JS: this.#removeEventListeners();
    remove_event_listeners_dispatch();
    // JS: this.#sendToZapBar("ZenBoost:ZapBarState", { visible: false });
    send_to_zap_bar_dispatch(ZAP_BAR_STATE_MESSAGE, ZapBarStatePayload { visible: false });
    // JS: this.sendNotify("zap-state-update"); — the msg default
    //     null rides explicitly (the family seam shape).
    send_notify_dispatch(ZAP_STATE_UPDATE_TOPIC, None);
    // The written state (B251/B287 precedent).
    Some(NONE_STATE)
}

// --- Q0689: disablePickerMode (ZenBoostsChild.sys.mjs:423) ---

/// The fixed notify topic of the selector-picker state update
/// (observed constant, `ZenBoostsChild.sys.mjs:433`).
const SELECTOR_PICKER_STATE_UPDATE_TOPIC: &str = "selector-picker-state-update";

/// The fixed notify msg of the picker disable (observed constant,
/// `ZenBoostsChild.sys.mjs:433`: `"ondisable"`).
const ONDISABLE_MSG: &str = "ondisable";

/// Clean-room `disablePickerMode()` (`src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:423-434`, Q0689 — size 12): the
/// picker-mode shutdown — the SAME NONE-guard + state write +
/// optional-chain tear-down + listener removal shape as
/// disable_zap_mode, BUT WITHOUT the zap-bar message; the notify
/// carries the «ondisable» msg (the explicit-argument differential
/// vs the zap-side null-default). QUIRKS (probe b302_probe.js
/// U5a-U5f): (1) the guard is `=== STATES.NONE` ONLY — ANY other
/// state (zap included!) takes the FULL path (U5c — the state-
/// machine differential); (2) the guard path writes NOTHING, runs
/// ZERO legs, returns None (U5a); (3) the `?.` tear-down skip on
/// the None leg (U5d); (4) the written-state return Some(«none»)
/// (U5b); (5) NO zap-bar leg (the U5b-chain differential vs
/// disable_zap_mode); (6) the topic + the «ondisable» msg ride
/// VERBATIM (U5e/U5f); (7) the order: tear-down, removal, notify.
/// The leading-camel public name rides as-is (B171).
pub fn disable_picker_mode(
    current_state: &str,
    tear_down: Option<impl FnOnce()>,
    remove_event_listeners_dispatch: impl FnOnce(),
    send_notify_dispatch: impl FnOnce(&str, Option<&str>),
) -> Option<&'static str> {
    // JS: if (this.#currentState === ZenBoostsChild.STATES.NONE) {
    //         return;
    //     }
    if current_state == NONE_STATE {
        // The guard — NOTHING written, ZERO legs.
        return None;
    }
    // JS: this.#currentState = ZenBoostsChild.STATES.NONE; — the
    //     written state rides the RETURN. JS: this.#overlay?.tearDown();
    if let Some(td) = tear_down {
        td();
    }
    // JS: this.#overlay = null; — HOST-SIDE. JS: this.#removeEventListeners();
    remove_event_listeners_dispatch();
    // JS: this.sendNotify("selector-picker-state-update", "ondisable");
    send_notify_dispatch(SELECTOR_PICKER_STATE_UPDATE_TOPIC, Some(ONDISABLE_MSG));
    // The written state (B251/B287 precedent).
    Some(NONE_STATE)
}

// --- B303: the child-cluster tail (Q0667/Q0682/Q0684/Q0685) ---

// --- Q0667: handleZapBarMessage (ZenBoostsChild.sys.mjs:178) ---

/// Fixed message name of the zap-bar hover (observed constant,
/// `ZenBoostsChild.sys.mjs:183` — the receiveMessage case label
/// :163 carries the SAME name).
const ZAP_BAR_HOVER_MESSAGE: &str = "ZenBoost:ZapBarHover";

/// Fixed message name of the zap-bar unhover (observed constant,
/// `ZenBoostsChild.sys.mjs:186` — the case label :164).
const ZAP_BAR_UNHOVER_MESSAGE: &str = "ZenBoost:ZapBarUnhover";

/// Fixed message name of the zap-bar un-zap (observed constant,
/// `ZenBoostsChild.sys.mjs:189` — the case label :165).
const ZAP_BAR_UNZAP_MESSAGE: &str = "ZenBoost:ZapBarUnzap";

/// Clean-room `#handleZapBarMessage(message)`
/// (`src/zen/boosts/actors/ZenBoostsChild.sys.mjs:178-193`, Q0667 —
/// size 16): the chrome zap-bar interaction router — the DOUBLE
/// guard (`#currentState !== STATES.ZAP || !#overlay` → the early
/// return) + the switch over the three message names dispatching
/// into the overlay methods. The state + the overlay presence are
/// HOST-SIDE reads (arguments); `message.name` + `message.data.
/// selector` are the observed reads (arguments — the host
/// extracts); the three overlay methods are the seams. QUIRKS
/// (probe b303_probe.js U1a-U1h): (1) the guard is a DISJUNCTION —
/// a state mismatch OR a missing overlay both zero the legs
/// (U1d/U1e/U1f); (2) the switch has NO default — an unknown name
/// is a NO-OP (U1g); (3) Hover + Unzap carry the selector;
/// Unhover carries NOTHING (U1a/U1b/U1c); (4) exactly ONE leg per
/// valid call (U1h); (5) NO return (undefined). The leading-`#`
/// convention is DROPPED (B171).
pub fn handle_zap_bar_message(
    current_state: &str,
    overlay_present: bool,
    message_name: &str,
    selector: &str,
    preview_zap: impl FnOnce(&str),
    end_zap_preview: impl FnOnce(),
    unzap: impl FnOnce(&str),
) {
    // JS: if (this.#currentState !== ZenBoostsChild.STATES.ZAP ||
    //         !this.#overlay) { return; }
    if current_state != ZAP_STATE || !overlay_present {
        return;
    }
    // JS: switch (message.name) { ... } — NO default arm: the
    //     unknown name falls through to the end (no-op).
    match message_name {
        // JS: case "ZenBoost:ZapBarHover": this.#overlay.previewZap(...)
        ZAP_BAR_HOVER_MESSAGE => preview_zap(selector),
        // JS: case "ZenBoost:ZapBarUnhover": this.#overlay.endZapPreview();
        ZAP_BAR_UNHOVER_MESSAGE => end_zap_preview(),
        // JS: case "ZenBoost:ZapBarUnzap": this.#overlay.unzap(...)
        ZAP_BAR_UNZAP_MESSAGE => unzap(selector),
        _ => {}
    }
}

// --- Q0682: forEach-строка tempShowZappedElement (ZenBoostsChild.sys.mjs:366) ---

/// The observed `zen-zap-unhide` attribute name (VERBATIM literal,
/// `ZenBoostsChild.sys.mjs:367` — set; :378 — remove; :378 —
/// remove: the SHARED constant across the three B303 sweeps).
const ZEN_ZAP_UNHIDE_ATTRIBUTE: &str = "zen-zap-unhide";

/// Clean-room the `forEach` statement of `tempShowZappedElement`
/// (`src/zen/boosts/actors/ZenBoostsChild.sys.mjs:366-368`, Q0682 —
/// size 3): `this.document.querySelectorAll(selector).forEach(
/// element => { element.setAttribute("zen-zap-unhide", "true"); });`
/// — the Q2727 forEach-STATEMENT precedent (the loop lives INSIDE
/// the port; the query + the per-element leg are the seams; the
/// elements ride as u64 handles — the manager_getters convention;
/// the document is HOST-SIDE). The async host method
/// (tempShowZappedElement :365) is NOT part of this port (the
/// async-class standing refusal). QUIRKS (probe b303_probe.js
/// U2a-U2c): (1) the legs ride in LIST order, one per element
/// (U2a); (2) the EMPTY list → ZERO legs (the query still fires
/// once — U2b); (3) the selector rides VERBATIM into the query
/// seam (U2c); (4) the attribute literals are VERBATIM
/// («zen-zap-unhide», «true» — :367).
pub fn sweep_set_unhide_attribute(
    selector: &str,
    query_selector_all: impl FnOnce(&str) -> Vec<u64>,
    set_attribute: impl Fn(u64, &str, &str),
) {
    // JS: this.document.querySelectorAll(selector).forEach(element => {
    //         element.setAttribute("zen-zap-unhide", "true");
    //     });
    for element in query_selector_all(selector) {
        set_attribute(element, ZEN_ZAP_UNHIDE_ATTRIBUTE, "true");
    }
}

// --- Q0684: forEach-строка tempHideZappedElement — внешний
// (ZenBoostsChild.sys.mjs:376) ---

/// Clean-room the OUTER `forEach` statement of `tempHideZappedElement`
/// (`src/zen/boosts/actors/ZenBoostsChild.sys.mjs:376-380`, Q0684 —
/// size 5): `this.#zappedElementsTempShown.forEach(selector => {
/// this.document.querySelectorAll(selector).forEach(element => {
/// element.removeAttribute("zen-zap-unhide"); }); });` — the
/// NESTED double loop (the outer list is the HOST-SIDE state — it
/// rides the argument slice; the inner statement is Q0685's own
/// row, ported separately — the Q2727/Q2728 lambda-row split). The
/// async host method (:375) is NOT part of this port. QUIRKS
/// (probe b303_probe.js U3a-U3c): (1) the legs ride in the NESTED
/// order — per selector, then per element (U3a); (2) the EMPTY
/// list → ZERO legs AND ZERO queries (U3b); (3) the remove
/// literal is ONE argument («zen-zap-unhide» — removeAttribute
/// takes NO value — the set-side differential, U3c); (4) the
/// per-selector query fires once per list member (U3a). NOTE:
/// the body shape is NEAR to sweep_remove_unhide_per_selector
/// (Q0685) by construction — the two JS rows overlap textually
/// (the inner statement lives inside the outer arrow); both rows
/// are queued and both ports are faithful (recorded).
pub fn sweep_remove_unhide_attributes(
    zapped_elements_temp_shown: &[&str],
    query_selector_all: impl Fn(&str) -> Vec<u64>,
    remove_attribute: impl Fn(u64, &str),
) {
    // JS: this.#zappedElementsTempShown.forEach(selector => { ... });
    for selector in zapped_elements_temp_shown {
        // JS: this.document.querySelectorAll(selector).forEach(element => {
        //         element.removeAttribute("zen-zap-unhide");
        //     });
        for element in query_selector_all(selector) {
            remove_attribute(element, ZEN_ZAP_UNHIDE_ATTRIBUTE);
        }
    }
}

// --- Q0685: forEach-строка tempHideZappedElement — внутренний
// (ZenBoostsChild.sys.mjs:377) ---

/// Clean-room the INNER `forEach` statement of `tempHideZappedElement`
/// (`src/zen/boosts/actors/ZenBoostsChild.sys.mjs:377-379`, Q0685 —
/// size 3): `this.document.querySelectorAll(selector).forEach(
/// element => { element.removeAttribute("zen-zap-unhide"); });` —
/// the single-selector sweep (the Q2727 forEach-STATEMENT
/// precedent — the loop inside the port; the u64 element handles;
/// the document HOST-SIDE). QUIRKS (probe b303_probe.js U4a-U4d):
/// (1) the legs ride in LIST order (U4a); (2) the EMPTY list →
/// ZERO legs, the query still fires ONCE (U4b); (3) the selector
/// (including «») rides VERBATIM (U4c); (4) the query fires
/// EXACTLY ONCE (U4d); (5) the remove literal is ONE argument
/// (the set-side differential — :378).
pub fn sweep_remove_unhide_per_selector(
    selector: &str,
    query_selector_all: impl FnOnce(&str) -> Vec<u64>,
    remove_attribute: impl Fn(u64, &str),
) {
    // JS: this.document.querySelectorAll(selector).forEach(element => {
    //         element.removeAttribute("zen-zap-unhide");
    //     });
    for element in query_selector_all(selector) {
        remove_attribute(element, ZEN_ZAP_UNHIDE_ATTRIBUTE);
    }
}

// --- Q0670: toggleZapMode (ZenBoostsChild.sys.mjs:215) ---

/// The observed mode literal `"focus"` (VERBATIM —
/// `ZenBoostsChild.sys.mjs:145` the caller ternary
/// `message.data?.mode === "focus" ? "focus" : "zap"`, :226 the
/// toggle compare, :229 the `clearZapSelectors("focus", ...)` call,
/// :261 the hasZapEntries compare; the `#zapMode` field comment
/// :19 — the mode is `"zap"` or `"focus"`).
const MODE_FOCUS: &str = "focus";

/// The observed mode literal `"zap"` (VERBATIM —
/// `ZenBoostsChild.sys.mjs:258` the hasZapEntries compare; the
/// `#zapMode` default :20 — `"zap"`; the STATES.ZAP value :24
/// coincides, but THIS observation is the MODE compare, not a
/// state compare).
const MODE_ZAP: &str = "zap";

/// The fixed notify topic of the zap-list update (observed
/// constant, `ZenBoostsChild.sys.mjs:230` — the sibling
/// `zap-state-update` topic rides the existing
/// `ZAP_STATE_UPDATE_TOPIC` const).
const ZAP_LIST_UPDATE_TOPIC: &str = "zap-list-update";

/// Clean-room `#toggleZapMode(mode)` — the `#` prefix DROPS
/// (B171). Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:
/// 215-236` (Q0670 — size 22): the zap-mode toggle state machine.
/// ASYNC-ERASURE: the single `await this.#matchingFocusSelectors()`
/// (:227) rides HOST-SIDE — the seam returns the resolved list.
/// The state facts `#currentState` (:216/:222 compares) +
/// `#zapMode` (:217 compare) ride as ARGUMENTS (the seams WRITE
/// them host-side — the did_destroy Q0662 facts-in precedent).
/// The observed caller (:145) pins the mode via the ternary — the
/// None leg is UNREACHABLE from the observed caller (QUIRK —
/// mirrored anyway: the mode rides AS-IS into the overlay seam;
/// the `mode = "zap"` default lives INSIDE startZappingOverlay
/// Q0675, NOT here). The overlay call is NOT awaited
/// (fire-and-forget — the host owns the await; QUIRK). QUIRKS
/// (probe b406_probe.js T1-T10): (1) the sameMode compare (:217)
/// happens BEFORE the disable call (:218) — the disable runs EVEN
/// on the sameMode leg (T1/T8); (2) the PICKER state (:222
/// else-if) — early exit, ZERO legs (T6); (3) the clear-path
/// (:228-232) SKIPS the overlay start (T3/T7); (4) the NO-ARG
/// matching call — the Q0673 `selectors = null` default +
/// `?? refetch` leg live SEAM-SIDE (T3 pin: the refetch feeds
/// the list); (5) NO return (undefined on every leg). The 8-arg
/// fan-out rides `#[allow(clippy::too_many_arguments)]` (the
/// tracker_ops.rs:91 house precedent — the did_destroy/
/// disable_zap_mode seam family).
#[allow(clippy::too_many_arguments)]
pub fn toggle_zap_mode(
    mode: Option<&str>,
    current_state: &str,
    zap_mode: &str,
    disable_zap_mode_dispatch: impl FnOnce(),
    matching_focus_selectors: impl FnOnce() -> Vec<String>,
    clear_zap_selectors_dispatch: impl FnOnce(Vec<String>),
    send_notify_dispatch: impl Fn(&str),
    start_zapping_overlay: impl FnOnce(Option<&str>),
) {
    // JS: if (this.#currentState === ZenBoostsChild.STATES.ZAP) {
    if current_state == ZAP_STATE {
        // JS: const sameMode = this.#zapMode === mode;
        // — the compare BEFORE the disable (QUIRK 1 — T1/T8).
        let same_mode = mode == Some(zap_mode);
        // JS: this.disableZapMode();
        // — the Q0686 DONE sibling rides as the OPAQUE dispatch
        //   seam (the did_destroy Q0662 precedent — its own
        //   fan-out stays host-side).
        disable_zap_mode_dispatch();
        // JS: if (sameMode) { return; }
        if same_mode {
            return;
        }
    // JS: } else if (this.#currentState !== ZenBoostsChild.STATES.NONE) {
    } else if current_state != NONE_STATE {
        // JS: return; — the PICKER state (QUIRK 2 — T6): ZERO legs.
        return;
    }
    // JS: if (mode === "focus") {
    if mode == Some(MODE_FOCUS) {
        // JS: const matching = await this.#matchingFocusSelectors();
        // — the NO-ARG call (QUIRK 4): the Q0673 default + refetch
        //   leg live seam-side; the await is HOST-side.
        let matching = matching_focus_selectors();
        // JS: if (matching.length) {
        if !matching.is_empty() {
            // JS: this.clearZapSelectors("focus", matching);
            // — the "focus" literal is the port-side VERBATIM const
            //   (call site :229); the Q0679 DONE sibling rides as
            //   the opaque dispatch seam.
            clear_zap_selectors_dispatch(matching);
            // JS: this.sendNotify("zap-list-update");
            // — the Q0690 DONE sibling rides as the MULTI-CALLABLE
            //   seam (0-or-2 calls — both topics or neither; the
            //   sweep_remove_unhide_attributes Fn precedent).
            send_notify_dispatch(ZAP_LIST_UPDATE_TOPIC);
            // JS: this.sendNotify("zap-state-update");
            send_notify_dispatch(ZAP_STATE_UPDATE_TOPIC);
            // JS: return; — the clear-path SKIPS the overlay
            //   (QUIRK 3 — T3/T7).
            return;
        }
    }
    // JS: this.#startZappingOverlay(mode);
    // — the mode rides AS-IS (the None passthrough T9 — the
    //   `mode = "zap"` default is INSIDE startZappingOverlay
    //   Q0675, NOT ported yet — the seam/host owns it); the
    //   promise is NOT awaited (fire-and-forget — QUIRK).
    start_zapping_overlay(mode);
}

// --- Q0672: hasZapEntries (ZenBoostsChild.sys.mjs:254) ---

/// Host-extracted facts for the awaited `getZapSelectors()` result
/// (the promise resolves HOST-SIDE — async erasure; the Q0669 DONE
/// port returns the opaque u64 handle, the host resolves +
/// extracts). The port reads ONE observed field (`zapSelectors` —
/// :256); the whole object rides VERBATIM into the
/// `#matchingFocusSelectors` seam (:257), whose NOT-ported body
/// (Q0673) reads `focusSelectors`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapSelectorsFacts<'a> {
    /// Observed field `zapSelectors` — the array; its length drives
    /// the `!!selectors?.zapSelectors.length` truthiness (`zapAny` —
    /// :256; `!!0` = false, `!!n>0` = true). QUIRK: the optional
    /// chain is on `selectors` ONLY — a non-null `selectors` with a
    /// MISSING `zapSelectors` field THROWS TypeError (:256 — probe
    /// H8); the host supplies well-formed facts (the add-port
    /// payload :328-333 always carries the array) — the throw is
    /// host-side, NOT mirrored.
    pub zap_selectors: &'a [&'a str],
}

/// Clean-room `#hasZapEntries(mode)` — the `#` prefix DROPS
/// (B171). Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:
/// 254-265` (Q0672 — size 12): the zap/focus entries presence
/// check (the JSDoc :250-253 — «Focus entries only count when they
/// match on this page»). ASYNC-ERASURE: BOTH awaits
/// (`getZapSelectors` :255, `matchingFocusSelectors` :257) ride
/// HOST-SIDE — the seams return the resolved values. The observed
/// caller (:157) passes `message.data?.mode` — undefined rides
/// None (the fallback leg). The mode compares are STRICT string
/// equality. QUIRKS (probe b406_probe.js H1-H10): (1) the mode
/// GATE selects the leg — the OTHER fact is IGNORED on the gated
/// legs (H2/H10: no fallback); (2) the null selectors ride through
/// to the seam — the Q0673 `?? refetch` leg (re-fetch) lives
/// seam-side (H5/H6); (3) the `zapSelectors`-missing throw is
/// host-side (the carrier doc).
pub fn has_zap_entries(
    mode: Option<&str>,
    selectors: Option<&ZapSelectorsFacts>,
    matching_focus_selectors: impl FnOnce(Option<&ZapSelectorsFacts>) -> Vec<String>,
) -> bool {
    // JS: const selectors = await this.getZapSelectors();
    // — the awaited result rides as the HOST-extracted facts (the
    //   null/undefined result — the Q0669 falsy-guard leg — rides
    //   None).
    // JS: const zapAny = !!selectors?.zapSelectors.length;
    let zap_any = selectors.is_some_and(|s| !s.zap_selectors.is_empty());
    // JS: const focusAny = !!(await this.#matchingFocusSelectors(selectors)).length;
    // — the await is HOST-side; the selectors object rides VERBATIM
    //   into the seam (H7 pin); the Q0673 `?? refetch` leg lives
    //   seam-side (H5/H6 pins).
    let focus_any = !matching_focus_selectors(selectors).is_empty();
    // JS: if (mode === "zap") { return zapAny; }
    if mode == Some(MODE_ZAP) {
        return zap_any;
    }
    // JS: if (mode === "focus") { return focusAny; }
    // — the GATE selects the leg (QUIRK 1 — H2/H10).
    if mode == Some(MODE_FOCUS) {
        return focus_any;
    }
    // JS: return zapAny || focusAny;
    // — the FALLBACK leg (None/other mode — H3/H4).
    zap_any || focus_any
}

// --- B407: the child-cluster async-class tail (Q0673/Q0675/Q0676/
// --- Q0681/Q0683) — the cluster CLOSED except the rejected rows
// --- (Q0666/Q0674 collisions) + the SKIP-registered forEach lines
// --- (Q0682/Q0684/Q0685 — B303 attribution).

// --- Q0673: matchingFocusSelectors (ZenBoostsChild.sys.mjs:271) ---

/// Clean-room `#matchingFocusSelectors(selectors = null)` — the `#`
/// prefix DROPS (B171). Original `src/zen/boosts/actors/
/// ZenBoostsChild.sys.mjs:271-280` (Q0673 — size 10): the focus
/// selector matcher — filters the `focusSelectors` list down to the
/// selectors matching on THIS page (the JSDoc :269 «The focus
/// selectors with a match on this page» — the B406 has_zap_entries
/// focus-leg witness). ASYNC-ERASURE: the single await (`getZap
/// Selectors` :272) rides HOST-SIDE (the B205/B257 host-resolved-seam
/// convention — the `?? refetch` leg + the `data?.focusSelectors ??
/// []` extraction are host-side; the port observes the RESOLVED
/// focus list). The per-selector `document.querySelector` match leg
/// is the seam (the B303 sweep query_selector_all precedent — the
/// document is HOST-SIDE). QUIRKS (probe b407_probe.js M1-M8):
/// (1) the `?? []` COLLAPSE — a null data (refetch null — M4) AND a
/// missing/empty `focusSelectors` (M5/M8) both yield the EMPTY
/// result with ZERO query legs; (2) the try/catch CONVERGENCE — a
/// thrown invalid selector (M3) becomes false, observationally
/// IDENTICAL to the null-query leg (`!!null` = false): the seam is
/// TOTAL, the throw is HOST-side (the B406 ZapSelectorsFacts
/// carrier-doc precedent); (3) the order PRESERVES — the filter keeps
/// the list order (M1); (4) NO return legs beyond the filtered list
/// (the async keyword is decorative — no internal await).
pub fn matching_focus_selectors(
    focus_selectors: Option<&[&str]>,
    query_selector_match: impl Fn(&str) -> bool,
) -> Vec<String> {
    // JS: const data = selectors ?? (await this.getZapSelectors());
    // — the await + the `?? refetch` leg ride HOST-SIDE; the port
    //   observes the resolved focus list (None = null data / missing
    //   field — the B406 has_zap_entries host-extraction precedent).
    // JS: return (data?.focusSelectors ?? []).filter(selector => {
    let focus: &[&str] = match focus_selectors {
        Some(list) => list,
        // — the `?? []` collapse is PORT-side (QUIRK 1 — M4/M5/M8).
        None => &[],
    };
    // JS: try { return !!this.document.querySelector(selector); }
    //     catch { return false; }
    // — the match seam (QUIRK 2: the throw convergence is HOST-side;
    //   the document query is HOST-side — the sweep precedent).
    focus
        .iter()
        .filter(|selector| query_selector_match(selector))
        .map(|selector| (*selector).to_string())
        .collect()
}

// --- Q0675: startZappingOverlay (ZenBoostsChild.sys.mjs:282) ---

/// Clean-room `#startZappingOverlay(mode = "zap")` — the `#` prefix
/// DROPS (B171). Original `src/zen/boosts/actors/ZenBoostsChild.sys.
/// mjs:282-297` (Q0675 — size 16): the zap-overlay starter — the ZAP
/// state guard + the state/mode writes + the conditional zap-bar
/// message + the overlay construction + the listener registration +
/// the notify. ASYNC-ERASURE: NO await inside the body (the async
/// keyword is decorative — the resolved promise; the B205/B257
/// convention). The `lazy.ZapOverlay` component construction +
/// `initialize()` ride HOST-SIDE (the actor-world construction — the
/// B406 start_zapping_overlay SEAM predecessor: the mode rode AS-IS;
/// now the seam materializes as the opaque dispatch). QUIRKS (probe
/// b407_probe.js Z1-Z10): (1) the guard is `=== STATES.ZAP` ONLY —
/// the «picker» state TAKES the full path (Z3 — the state-machine
/// quirk, the disable_picker U5c analogue mirrored); (2) the guard
/// leg — ZERO legs, NO writes, returns None (Z1); (3) the mode
/// default «zap» RESOLVES BEFORE the :289 gate — the None leg FIRES
/// the zap-bar leg (Z4 — the DEFAULT_ZAP_MODE B301 precedent); (4)
/// the gate is STRICT `===` — «ZAP»/«»/«focus2» SKIP the zap-bar leg
/// (Z5-Z7); (5) the `#zapMode = mode` write (:287) is HOST-SIDE —
/// the resolved mode rides VERBATIM into the construction dispatch
/// (the disable_zap_mode `#overlay = null` HOST-side precedent);
/// (6) the JS returns NO value (undefined) — the written-state
/// signal Some(«zap»)/None (the B251/B287 family convention — the
/// disable_zap_mode precedent).
pub fn start_zapping_overlay(
    current_state: &str,
    mode: Option<&str>,
    send_to_zap_bar_dispatch: impl FnOnce(&str, ZapBarStatePayload),
    start_overlay_dispatch: impl FnOnce(&str),
    add_event_listeners_dispatch: impl FnOnce(),
    send_notify_dispatch: impl FnOnce(&str),
) -> Option<&'static str> {
    // JS: mode = "zap" — the default PARAMETER (resolved before the
    //     body — QUIRK 3: the None leg hits the :289 gate AS «zap» —
    //     the B301 DEFAULT_ZAP_MODE precedent).
    let mode = mode.unwrap_or(DEFAULT_ZAP_MODE);
    // JS: if (this.#currentState === ZenBoostsChild.STATES.ZAP) {
    //         return;
    //     }
    if current_state == ZAP_STATE {
        // The guard — ZERO legs, NO writes (QUIRK 1/2 — Z1/Z3).
        return None;
    }
    // JS: this.#currentState = ZenBoostsChild.STATES.ZAP; — the
    //     written state rides the RETURN (QUIRK 6). JS:
    //     this.#zapMode = mode; — HOST-side write (QUIRK 5); the
    //     resolved mode rides VERBATIM into the construction dispatch.
    // JS: if (mode === "zap") {
    //         this.#sendToZapBar("ZenBoost:ZapBarState", { visible: true });
    //     } — the Q0688 DONE send_to_zap_bar sibling rides as the
    //     opaque dispatch (the disable_zap_mode :628 precedent).
    if mode == MODE_ZAP {
        send_to_zap_bar_dispatch(ZAP_BAR_STATE_MESSAGE, ZapBarStatePayload { visible: true });
    }
    // JS: this.#overlay = new lazy.ZapOverlay(this.document, this, mode);
    //     this.#overlay.initialize(); — HOST-side construction (the
    //     B406 seam predecessor — the resolved mode rides AS-IS).
    start_overlay_dispatch(mode);
    // JS: this.#addEventListeners(); — the Q0664 DONE sibling rides
    //     as the opaque dispatch (the B406 toggle disable/clear
    //     precedent — its own loops stay DONE-side).
    add_event_listeners_dispatch();
    // JS: this.sendNotify("zap-state-update"); — the Q0690 DONE
    //     sibling rides as the opaque dispatch (the single-ARG shape
    //     — the B406 toggle send_notify_dispatch precedent).
    send_notify_dispatch(ZAP_STATE_UPDATE_TOPIC);
    // The written state (B251/B287 precedent).
    Some(ZAP_STATE)
}

// --- Q0676: startPickingOverlay (ZenBoostsChild.sys.mjs:299) ---

/// The fixed notify msg of the picker start (observed constant,
/// `ZenBoostsChild.sys.mjs:315`: `"onenable"` — the ONDISABLE_MSG
/// :644 twin pair).
const ONENABLE_MSG: &str = "onenable";

/// The picker state literal of the child state machine (observed
/// constant, `ZenBoostsChild.sys.mjs:25` STATES.PICKER — the
/// ZAP_STATE :147 / NONE_STATE :560 triplet).
const PICKER_STATE: &str = "picker";

/// Clean-room `#startPickingOverlay()` — the `#` prefix DROPS (B171).
/// Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:299-316`
/// (Q0676 — size 18): the selector-picker overlay starter — the
/// PICKER guard + the state write + the SelectorComponent
/// construction + the listener registration + the notify. The TWIN
/// of start_zapping_overlay MINUS the mode/zap-bar legs (the B302
/// add/remove_event_listeners twin-pair precedent). ASYNC-ERASURE:
/// NO await inside the body. The `lazy.SelectorComponent`
/// construction + the `onPickerSelection.bind(this)` +
/// `initialize()` ride HOST-SIDE (the Q0677 DONE on_picker_selection
/// sibling — the host wires the binding). QUIRKS (probe
/// b407_probe.js P1-P8): (1) the guard is `=== STATES.PICKER` ONLY —
/// «zap»/«none» TAKE the full path (P2/P3); (2) the guard leg —
/// ZERO legs, NO writes (P1/P8); (3) the `#zapMode` is NOT written
/// (the Q0675 differential — P6); (4) the notify carries the
/// EXPLICIT «onenable» msg (the disable_picker «ondisable» pair —
/// the B302 U5f family); (5) the component ids `[]` — «No
/// additional IDs needed» (:308 comment) — HOST-side; (6) the JS
/// returns NO value — the written-state signal Some(«picker»)/None
/// (the family convention — QUIRK 6 of start_zapping_overlay).
pub fn start_picking_overlay(
    current_state: &str,
    start_picker_dispatch: impl FnOnce(),
    add_event_listeners_dispatch: impl FnOnce(),
    send_notify_dispatch: impl FnOnce(&str, Option<&str>),
) -> Option<&'static str> {
    // JS: if (this.#currentState === ZenBoostsChild.STATES.PICKER) {
    //         return;
    //     }
    if current_state == PICKER_STATE {
        // The guard — ZERO legs, NO writes (QUIRK 1/2 — P1/P8).
        return None;
    }
    // JS: this.#currentState = ZenBoostsChild.STATES.PICKER; — the
    //     written state rides the RETURN. JS: this.#overlay =
    //     new lazy.SelectorComponent(this.document, this, [],
    //     this.onPickerSelection.bind(this)); this.#overlay
    //     .initialize(); — HOST-side construction (the bind + the
    //     ids [] are HOST-side — QUIRK 5).
    start_picker_dispatch();
    // JS: this.#addEventListeners(); — the Q0664 DONE sibling (the
    //     Q0675 leg identical).
    add_event_listeners_dispatch();
    // JS: this.sendNotify("selector-picker-state-update", "onenable");
    // — the two-ARG shape (the disable_picker_mode :683 precedent).
    send_notify_dispatch(SELECTOR_PICKER_STATE_UPDATE_TOPIC, Some(ONENABLE_MSG));
    // The written state (B251/B287 precedent).
    Some(PICKER_STATE)
}

// --- Q0681: tempShowZappedElement (ZenBoostsChild.sys.mjs:365) ---

/// Clean-room `tempShowZappedElement(selector)` (original
/// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:365-373`, Q0681 —
/// size 9): the temporary reveal — the unhide-attribute sweep + the
/// dedup list push. The sweep leg (:366-368 — the forEach line
/// attributed to the Q0682 SKIP row) is the B303 DONE sibling
/// `sweep_set_unhide_attribute` riding as the OPAQUE dispatch seam
/// (the B406 toggle DONE-sibling precedent — its query/set legs stay
/// HOST-SIDE). The `#zappedElementsTempShown` list rides as the
/// MUTABLE state carrier (the share_dialog.rs:111 `state: &mut`
/// precedent — «the state transitions are modeled»; the B303 sweep
/// received the list READ-ONLY — the write differential).
/// ASYNC-ERASURE: NO await inside the body. QUIRKS (probe
/// b407_probe.js S1-S8): (1) the sweep leg is UNCONDITIONAL — it
/// runs EVEN when the push is gated (the includes-gate guards the
/// PUSH only, :370 — S3); (2) the dedup — a repeated selector adds
/// NO duplicate entry (S3/S8); (3) the order: sweep BEFORE the push
/// gate (S4); (4) zero elements — ONE query, ZERO sets, the push
/// STILL runs (S6); (5) the selector rides VERBATIM including «»
/// (S5); (6) the JS returns NO value (undefined — S7).
pub fn temp_show_zapped_element(
    selector: &str,
    zapped_elements_temp_shown: &mut Vec<String>,
    set_unhide_dispatch: impl FnOnce(&str),
) {
    // JS: this.document.querySelectorAll(selector).forEach(element => {
    //         element.setAttribute("zen-zap-unhide", "true");
    //     }); — the Q0682-attributed DONE sweep sibling (QUIRK 1:
    //     UNGATED — S3).
    set_unhide_dispatch(selector);
    // JS: if (!this.#zappedElementsTempShown.includes(selector)) {
    //         this.#zappedElementsTempShown.push(selector);
    //     } — the state transition modeled port-side (QUIRK 2).
    if !zapped_elements_temp_shown.iter().any(|s| s == selector) {
        zapped_elements_temp_shown.push(selector.to_string());
    }
}

// --- Q0683: tempHideZappedElement (ZenBoostsChild.sys.mjs:375) ---

/// Clean-room `tempHideZappedElement()` (original
/// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:375-383`, Q0683 —
/// size 9): the temporary hide — the nested unhide-attribute sweep
/// (the Q0684/Q0685-attributed SKIP rows — the B303 DONE sibling
/// `sweep_remove_unhide_attributes` riding as the OPAQUE dispatch;
/// the list rides VERBATIM) + the UNCONDITIONAL reset. The list
/// rides as the MUTABLE state carrier (the temp_show_zapped_element
/// twin — the share_dialog.rs:111 precedent). ASYNC-ERASURE: NO
/// await inside the body. QUIRKS (probe b407_probe.js H1-H8):
/// (1) the reset `#zappedElementsTempShown = []` (:382) is
/// UNCONDITIONAL (H3); (2) the order: the sweep legs see the FULL
/// list snapshot BEFORE the reset (H5); (3) the empty list — ZERO
/// query legs (the B303 U3 sweep-side quirk) + the reset no-op (H4);
/// (4) the removeAttribute is ONE-ARG (no value — the B303
/// set-side differential — the sweep owns it, H2); (5) the JS
/// returns NO value (undefined — H8).
pub fn temp_hide_zapped_element(
    zapped_elements_temp_shown: &mut Vec<String>,
    hide_dispatch: impl FnOnce(&[&str]),
) {
    // JS: this.#zappedElementsTempShown.forEach(selector => {
    //         this.document.querySelectorAll(selector).forEach(element => {
    //             element.removeAttribute("zen-zap-unhide");
    //         });
    //     }); — the Q0684/Q0685-attributed DONE nested sweep sibling
    //     (the list rides VERBATIM — QUIRK 2/3).
    hide_dispatch(
        &zapped_elements_temp_shown
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    );
    // JS: this.#zappedElementsTempShown = []; — the UNCONDITIONAL
    //     reset (QUIRK 1).
    zapped_elements_temp_shown.clear();
}
