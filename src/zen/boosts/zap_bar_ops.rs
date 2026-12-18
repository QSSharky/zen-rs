// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Fixed actor-message name used by `onUnhover` (observed constant,
/// `ZenZapBar.mjs:72`).
pub const ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE: &str = "ZenBoost:ZapBarUnhover";

/// Clean-room port: Pure data carrier of the observed `_hoveredIndex` state field of the zap bar (`ZenZapBar.mjs`) (Q0604)
/// details: archive/FUNCTIONS_modules_B033.md.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarState {
    /// Observed field `_hoveredIndex` (`:12`, `:21`, `:40`, `:66`, `:71`,
    /// `:107`); `-1` = nothing hovered (observed sentinel).
    pub hovered_index: i64,
}

/// Clean-room `onUnhover()`. Original `src/zen/boosts/ZenZapBar.mjs:70-73` (Q0604,Q0605,Q0606)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn on_unhover(state: &mut ZapBarState, send: impl FnOnce(&str)) {
    state.hovered_index = -1;
    send(ZEN_BOOST_ZAP_BAR_UNHOVER_MESSAGE);
}

/// Fixed actor-message name used by `onHover` (observed constant,
/// `ZenZapBar.mjs:67`; the sibling unhover constant sits at `:9`).
pub const ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE: &str = "ZenBoost:ZapBarHover";

/// Pure data carrier of the observed payload `{ selector }` that
/// `onHover` sends (`ZenZapBar.mjs:67`); the entries element shape is
/// documented at `actors/ZenBoostsChild.sys.mjs:402`
/// (`{selector: string, count: number}[]` — `selector` is a string).
/// The send-with-payload seam shape is the `child_ops.rs` precedent
/// (`send_to_zap_bar: impl FnOnce(&str, ZapBarUpdatePayload)`).
pub struct ZapBarHoverPayload<'a> {
    /// Observed field `selector` (string — JSDoc `:402`).
    pub selector: &'a str,
}

/// Clean-room `onHover(index, selector)`. Original
/// `src/zen/boosts/ZenZapBar.mjs:65-68` (Q0614): sets `_hoveredIndex`
/// FIRST, then sends the hover message with payload `{ selector }`
/// (the sibling `onUnhover` sends no data — `#send`'s `data = null`
/// default at `:84`). Probe pins (/tmp/opencode/b101_probe.js P1/P2;
/// Node v24 host-language reimplementation; NOT original-code runs):
/// P1 state updated + message name + payload identity passthrough;
/// P2 the state is already set when send fires (state-before-send
/// order witness) + index/selector passthrough incl. the empty
/// string and `-1`. The caller `:103` is the button `@mouseenter`
/// handler (`selector` destructured from the entry at `:98`).
pub fn on_hover(
    state: &mut ZapBarState,
    index: i64,
    selector: &str,
    send: impl FnOnce(&str, ZapBarHoverPayload),
) {
    // JS: this._hoveredIndex = index;
    state.hovered_index = index;
    // JS: this.#send("ZenBoost:ZapBarHover", { selector });
    send(
        ZEN_BOOST_ZAP_BAR_HOVER_MESSAGE,
        ZapBarHoverPayload { selector },
    );
}

// --- B246: the ZapBar lifecycle cluster (Q0611 willUpdate + Q0612
// --- closeFindBar + Q0616 send; the on_hover/on_unhover DONE sisters
// --- above are the same-file family; the send-body port Q0616 is the
// --- #send model their send-seams delegate to).

/// Fixed attribute name toggled by `willUpdate` (observed literal,
/// `ZenZapBar.mjs:39`): `toggleAttribute("empty", !entries.length)` — the
/// port-owned VERBATIM literal rides the seam so the test witnesses it.
const ZAP_BAR_EMPTY_ATTRIBUTE: &str = "empty";

/// Fixed changed-properties name read by `willUpdate` (observed literal,
/// `ZenZapBar.mjs:38`): `changedProperties.has("entries")`.
const ZAP_BAR_ENTRIES_PROPERTY: &str = "entries";

/// Clean-room port: the Lit `willUpdate` lifecycle hook (`willUpdate(
/// changedProperties)`, `src/zen/boosts/ZenZapBar.mjs:37-43`, Q0611 — size
/// 7): the SINGLE guard `changedProperties.has("entries")` — the property
/// name «entries» is a port-owned VERBATIM literal riding the seam (probe
/// b246_probe.js W1: a non-entries change is silent) — THEN the fixed
/// three-leg body: `toggleAttribute("empty", !entries.length)` (the
/// length-0 negation is port-side: `entries_len == 0`; the «empty»
/// attribute name is the port-owned VERBATIM constant above, probe W2/W3
/// pin both polarities), the `_hoveredIndex = -1` reset (the shared
/// `ZapBarState` carrier — the on_hover/on_unhover sisters write the same
/// field), and the `#updateTooltips()` delegation (the async l10n body is
/// the separate queue row Q0613 — the seam carries it, the B079 mechanism:
/// the delegated body stays its own position). ORDER witness (probe W4):
/// toggle FIRST, then the reset, then the tooltip update.
pub fn will_update(
    state: &mut ZapBarState,
    changed_properties_has: impl FnOnce(&str) -> bool,
    entries_len: usize,
    toggle_attribute: impl FnOnce(&str, bool),
    update_tooltips: impl FnOnce(),
) {
    // JS: if (changedProperties.has("entries")) {
    if changed_properties_has(ZAP_BAR_ENTRIES_PROPERTY) {
        // JS: this.toggleAttribute("empty", !this.entries.length);
        toggle_attribute(ZAP_BAR_EMPTY_ATTRIBUTE, entries_len == 0);
        // JS: this._hoveredIndex = -1;
        state.hovered_index = -1;
        // JS: this.#updateTooltips(); — Q0613 delegation (seam).
        update_tooltips();
    }
}

/// Clean-room port: the find-bar close chain (`#closeFindBar()`,
/// `src/zen/boosts/ZenZapBar.mjs:45-50`, Q0612 — size 6, PRIVATE method —
/// the queue position is the definition head): the `&&` SHORT-CIRCUIT
/// ladder — `this.browser && gBrowser.getTabForBrowser(this.browser)`
/// (a falsy browser NEVER calls getTabForBrowser, probe C1/C5), THEN the
/// `tab && isFindBarInitialized(tab)` guard (a null tab skips the init
/// check, probe C2; an uninitialized find bar skips the close, probe C3),
/// THEN the `getCachedFindBar(tab).close()` chain — the B241 set_zoom
/// precedent: the chain + the terminal call ride ONE host seam
/// (`close_cached_find_bar`; the JS carries NO null-check on the cached
/// bar's return — a null there is a host-side TypeError, recorded not
/// modeled). Call order getTab → isInit → close (probe C4).
pub fn close_find_bar(
    browser: Option<u64>,
    get_tab_for_browser: impl FnOnce(u64) -> Option<u64>,
    is_find_bar_initialized: impl FnOnce(u64) -> bool,
    close_cached_find_bar: impl FnOnce(u64),
) {
    // JS: const tab = this.browser && gBrowser.getTabForBrowser(this.browser);
    let tab = match browser {
        Some(b) => get_tab_for_browser(b),
        // A falsy/absent browser: the `&&` short-circuits — tab is falsy
        // (the JS yields the browser value itself; None models it).
        None => None,
    };
    // JS: if (tab && gBrowser.isFindBarInitialized(tab)) {
    if let Some(t) = tab {
        if is_find_bar_initialized(t) {
            // JS: gBrowser.getCachedFindBar(tab).close(); — chain + call.
            close_cached_find_bar(t);
        }
    }
}

/// Clean-room port: the actor-message sender (`#send(messageName,
/// data = null)`, `src/zen/boosts/ZenZapBar.mjs:83-89`, Q0616 — size 7,
/// PRIVATE method — the queue position is the definition head; the JSDoc
/// `:75-82` records the destroyed-actor intent): the OPTIONAL-CHAINING
/// delivery `this.actor?.sendAsyncMessage(messageName, data)` (a null
/// actor is a silent no-op, probe S1) wrapped in `try { ... } catch { }`
/// — the SWALLOW is BY DESIGN (the `:87` comment «The actor was
/// destroyed; nothing to deliver to.»; a throwing send is NOT propagated,
/// probe S3 — the error channel of the seam is discarded, `let _ =`).
/// The `data = null` default (:83) is the caller's `Option` (None ≡ null;
/// probe S4 — on_hover passes Some(payload), on_unhover None; the existing
/// on_hover/on_unhover send-seams delegate to this body). The payload
/// type is a generic `D` (the observed payloads are `{ selector }` — the
/// `ZapBarHoverPayload` carrier — and bare null).
pub fn send<D>(
    actor: Option<impl FnOnce(&str, Option<D>) -> Result<(), String>>,
    message_name: &str,
    data: Option<D>,
) {
    // JS: try { this.actor?.sendAsyncMessage(messageName, data); } catch { }
    if let Some(deliver) = actor {
        // The swallow is by design (QUIRK pinned — probe S3); the error
        // channel is intentionally discarded.
        let _ = deliver(message_name, data);
    }
}
