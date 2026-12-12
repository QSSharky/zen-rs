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

/// Clean-room `sendNotify(topic, msg = null)`.
///
/// Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:436-438`:
/// `sendNotify(topic, msg = null) { this.sendAsyncMessage("ZenBoost:Notify",
/// { topic, msg }); }` — the actor's notify dispatch: it wraps `topic` and
/// `msg` (defaulting `msg` to `null`) into the `{ topic, msg }` payload and
/// sends it under the fixed message name `"ZenBoost:Notify"`. The transport
/// `sendAsyncMessage` is an actor-base-class method (FFI boundary, not
/// defined in this file) and is outside the modeled domain — it is injected
/// as `impl FnOnce` (closure-injection precedent: `observe`,
/// `on_inspector_button_pressed`). The JS default parameter `msg = null`
/// corresponds to `None`; observed call sites pass either one argument
/// (`:230`/`:231` `sendNotify("zap-list-update")` → `msg = None`) or two
/// (`:315` `sendNotify("selector-picker-state-update", "onenable")`). No
/// DOM, no FFI, no command execution, no panic. Queue note: canonical name
/// `sendNotify` covers 1 original position (Q0674).
pub fn send_notify(
    topic: &str,
    msg: Option<&str>,
    send_async_message: impl FnOnce(&str, NotifyPayload),
) {
    send_async_message(ZEN_BOOST_NOTIFY_MESSAGE, NotifyPayload { topic, msg });
}

/// Clean-room `onPickerSelection(cssSelector)`.
///
/// Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:318-320`:
/// `onPickerSelection(cssSelector) { this.sendNotify("selector-picker-picked",
/// cssSelector); }` — the picker-selection handler: one selection performs
/// exactly one `sendNotify` dispatch with the fixed topic
/// `"selector-picker-picked"` and the selected `cssSelector` as `msg`. It is
/// bound as a callback at `:309` (`this.onPickerSelection.bind(this)`).
/// The `sendNotify` method is a dependency of this position — it is injected
/// as `impl FnOnce(&str, Option<&str>)` representing a `sendNotify(topic,
/// msg)` call (closure-injection precedent). No DOM, no FFI, no command
/// execution, no panic. Queue note: canonical name `onPickerSelection`
/// covers 1 original position (Q0664).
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

/// Clean-room `sendZapBarUpdate(entries)`.
///
/// Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:404-406`:
/// `sendZapBarUpdate(entries) { this.#sendToZapBar("ZenBoost:ZapBarUpdate",
/// { entries }); }` — the zap-bar dispatch: it wraps the `entries` array into
/// the `{ entries }` payload object and sends it under the fixed message name
/// `"ZenBoost:ZapBarUpdate"` (observed constant `:405`). The transport
/// `#sendToZapBar(name, data)` (`:415-421`) IS a queue position (Q0672,
/// corrected B033 — the B006-era note "not a queue position" predates the
/// current audit numbering; private `#`-methods ARE captured); its own unit
/// is a separate future position, and it is injected here as
/// `impl FnOnce(&str, ZapBarUpdatePayload)`. Its own body is target-side and
/// recorded, not modeled: `try { this.sendAsyncMessage(name, data); } catch {
/// // Actor already destroyed. }` — a message that can no longer be sent is
/// dropped (`:408-414` doc; `sendAsyncMessage` is an actor-base-class method,
/// FFI boundary, outside the modeled domain — same as `send_notify` B006).
/// Observed caller: `this.zenBoostsChild.sendZapBarUpdate(entries);`
/// (`ZenZapOverlayChild.sys.mjs:181`, entries built `:171-178`) — a separate
/// position. Observed contract: one call = exactly one `#sendToZapBar`
/// dispatch with the fixed name and the `{ entries }` payload. No DOM, no
/// FFI, no command execution, no panic. Queue note: canonical name
/// `sendZapBarUpdate` covers 1 original position (Q0671).
pub fn send_zap_bar_update(
    entries: &[ZapBarEntry],
    send_to_zap_bar: impl FnOnce(&str, ZapBarUpdatePayload),
) {
    send_to_zap_bar(ZAP_BAR_UPDATE_MESSAGE, ZapBarUpdatePayload { entries });
}

/// Fixed actor-query message name used by `addZapSelector` (observed
/// constant, `ZenBoostsChild.sys.mjs:328`; the same name is also used by
/// the sibling `clearZapSelectors` `:342` and `removeZapSelector` `:357` —
/// separate queue positions, not modeled here).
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

/// Clean-room `addZapSelector(selector, mode = "zap")`.
///
/// Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:326-334`:
/// `addZapSelector(selector, mode = "zap") { const domain =
/// this.#hostWithoutPort; this.sendQuery("ZenBoost:ZapSelector", { action:
/// "add", selector, domain, mode }); }` — one call performs exactly one
/// `sendQuery` dispatch under the fixed message name `"ZenBoost:ZapSelector"`
/// (`:328`) with the `{ action: "add", selector, domain, mode }` payload
/// (`:329-332`; doc `:322-325`: `"zap" hides the selection, "focus" hides
/// everything else`). The JS default parameter `mode = "zap"` corresponds to
/// `None` → `"zap"`; observed callers: `ZenZapOverlayChild.sys.mjs:133`
/// (one argument → default `"zap"`) and `:144` (two arguments with `mode`).
/// The `#hostWithoutPort` getter (`:195-198`: `this.browsingContext.topWindow
/// ?.location.host` → `host?.split(":")[0]`) IS a queue position (Q0656,
/// corrected B033 — the B006-era note "not a queue position" predates the
/// current audit numbering; private `#`-methods ARE captured) and is modeled
/// as `host_without_port` in this file; its result is host state (the
/// browsing context's DOM/FFI side) — injected here as the computed
/// `domain: Option<&str>` (`None` models JS `undefined`), not recomputed
/// here. The transport
/// `sendQuery` is a `JSWindowActorChild` base-class method (`extends
/// JSWindowActorChild`, `:13`) — FFI boundary, outside the modeled domain
/// (same as `send_notify`'s `sendAsyncMessage`, B006); this position is
/// fire-and-forget (no `return`, contrast `getZapSelectors` `:212` which
/// returns the query promise — the promise side is not observed here). No
/// DOM, no FFI, no command execution, no panic. Queue note: canonical name
/// `addZapSelector` covers 1 original position (Q0665).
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

/// Clean-room `get #hostWithoutPort()` — the port-less host of the current
/// page, used as the `domain` field of the zap/selector messages.
///
/// Original `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:195-198`:
/// `get #hostWithoutPort() { const host =
/// this.browsingContext.topWindow?.location.host; return host?.split(":")[0];
/// }` — the host value is host state (the browsing context's DOM/FFI side:
/// `browsingContext.topWindow?.location.host`) and is injected as the
/// argument here; `None` models JS `undefined`/null short-circuit (the `?.`
/// chain yields `undefined` when `topWindow` or `location` is absent, and
/// `host?.split(...)` then yields `undefined` — no port-strip happens). For a
/// present host the result is the substring before the first `":"`: JS
/// `host?.split(":")[0]` — `split` always yields at least one element, so
/// index `[0]` is always present. The model uses `split_once(':')`: with a
/// colon it returns the before-part (identical to `split(":")[0]`); without
/// one it returns the whole host (identical — `split` yields `[host]`). `":"`
/// is ASCII, so every split point is a UTF-8 char boundary — no panic, no
/// bounds access. Observed call sites (all `const domain =
/// this.#hostWithoutPort;`): `:207` (`getZapSelectors`), `:327`
/// (`addZapSelector`), `:341` (`clearZapSelectors`), `:356`
/// (`removeZapSelector`). Pure string function; scheme-like host values
/// (`"javascript:alert(1)"` etc.) are plain substrings — nothing is parsed or
/// executed. No DOM, no FFI, no command execution, no panic. Queue note:
/// canonical name `hostWithoutPort` covers 1 original position (Q0656).
pub fn host_without_port(host: Option<&str>) -> Option<&str> {
    host.map(|h| h.split_once(':').map_or(h, |(before, _)| before))
}
