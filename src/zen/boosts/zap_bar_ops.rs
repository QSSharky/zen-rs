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

/// Clean-room `onUnhover()`. Original `src/zen/boosts/ZenZapBar.mjs:70-73` (Q0615)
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

// --- B305: the render template (Q0617) ---

// --- Q0617: render (ZenZapBar.mjs:91) ---

/// The stylesheet href (VERBATIM literal, `ZenZapBar.mjs:95` — the
/// `<link rel="stylesheet">` href of the template head).
const ZAP_BAR_CSS_HREF: &str = "chrome://browser/content/zen-styles/zen-zap-bar.css";

/// The list container class (VERBATIM literal, `ZenZapBar.mjs:97` —
/// the `<div class="zen-zap-bar-list">`).
const ZEN_ZAP_BAR_LIST_CLASS: &str = "zen-zap-bar-list";

/// The per-entry button class (VERBATIM literal, `ZenZapBar.mjs:101`
/// — the unzapper button of each entry).
const ZEN_ZAP_BAR_UNZAP_CLASS: &str = "zen-zap-bar-unzap";

/// The helper span class (VERBATIM literal, `ZenZapBar.mjs:112`).
const ZEN_ZAP_BAR_HELPER_CLASS: &str = "zen-zap-bar-helper";

/// The helper l10n id for the NON-EMPTY list (VERBATIM literal,
/// `ZenZapBar.mjs:114` — the `entries.length ?` true-arm: a list
/// that HAS entries offers removal).
const ZEN_REMOVE_ZAP_HELPER_L10N: &str = "zen-remove-zap-helper";

/// The helper l10n id for the EMPTY list (VERBATIM literal,
/// `ZenZapBar.mjs:114` — the false-arm: an empty list offers adding).
const ZEN_ADD_ZAP_HELPER_L10N: &str = "zen-add-zap-helper";

/// The done-button class (VERBATIM literal, `ZenZapBar.mjs:119`).
const ZEN_ZAP_BAR_DONE_CLASS: &str = "zen-zap-bar-done";

/// The done-button l10n id (VERBATIM literal, `ZenZapBar.mjs:120`).
const ZEN_ZAP_DONE_L10N: &str = "zen-zap-done";

/// The hovered-entry label (VERBATIM literal, `ZenZapBar.mjs:107` —
/// the `=== index ?` true-arm; the U+00D7 MULTIPLICATION SIGN is in
/// the CODE-established set). The false-arm is `index + 1` (the
/// position arithmetic — port-side).
const ZAP_BAR_HOVER_LABEL: &str = "×";

/// Per-entry render data — the two interpolated button VALUES
/// (`title` :102 and the label :107). The handler CLOSURES of the
/// entry (:103/:104/:105) are witnessed by the construction seams —
/// they are not carrier data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarRenderEntry {
    /// The per-entry button class (:101 — `class="zen-zap-bar-unzap"`;
    /// the SAME literal on every entry button — the attribute is
    /// static template content, pinned per entry for observability).
    pub unzap_class: &'static str,
    /// The `title=${this._tooltips[index] ?? ""}` value (:102 — the
    /// `??` empty-string fallback; `_tooltips` is `[]`-initialized
    /// :20, so a short array yields the fallback, NEVER a throw).
    pub title: String,
    /// The `${this._hoveredIndex === index ? "×" : index + 1}` label
    /// (:107 — the hovered-entry sign or the 1-based position).
    pub label: String,
}

/// The render carrier — the computed template content: the static
/// literals (VERBATIM, port-owned) + the per-entry values + the
/// helper l10n ternary result. The handler closures are the
/// construction-seam witnesses (see `render`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapBarRender {
    /// The `<link>` stylesheet href (:95).
    pub stylesheet_href: &'static str,
    /// The list container class (:97).
    pub list_class: &'static str,
    /// The per-entry button values, in entry order (:98-110).
    pub entries: Vec<ZapBarRenderEntry>,
    /// The helper span class (:112).
    pub helper_class: &'static str,
    /// The helper l10n id — the `entries.length ?` ternary result
    /// (:113-115).
    pub helper_l10n_id: &'static str,
    /// The done-button class (:119).
    pub done_class: &'static str,
    /// The done-button l10n id (:120).
    pub done_l10n_id: &'static str,
}

/// Clean-room `render()` (`src/zen/boosts/ZenZapBar.mjs:91-124`,
/// Q0617 — size 34): the lit-html template method — the FIRST
/// interpolated-template port of the mission (the B134/Q2523
/// precedent covers the PURE static template; here the template
/// carries interpolations). The port models render's SYNCHRONOUS
/// output: the computed values (the `??` title fallback, the label
/// ternary, the helper l10n ternary) ride the carrier; the four
/// handler closures CONSTRUCTED at template-evaluation time ride
/// the construction seams, in attribute order. QUIRKS (probe
/// b305_probe.js U1a-U7, 15/15): (1) the label ternary — hovered
/// `===` index → «×», else `index + 1` (U1a/U1b/U1c — the -1
/// default :21 never matches a 0-based index); (2) the title
/// fallback — `tooltips[index] ?? ""` (a short array yields the
/// EMPTY string, never a throw — `_tooltips` is `[]`-initialized
/// :20; U2a/U2b); (3) extra tooltips beyond the entries are
/// IGNORED (the map rides the entries — U2c); (4) the helper l10n
/// ternary — non-empty list → «zen-remove-zap-helper», empty →
/// «zen-add-zap-helper» (U3a/U3b); (5) the construction order —
/// per entry: hover(index, selector), unhover(), unzap(selector)
/// (attribute order :103/:104/:105), THEN the done disable —
/// exactly ONCE (U4a/U4b/U4c); (6) the selector rides VERBATIM
/// into the hover/unzap legs (U5a); (7) the entry `count` field
/// is NOT destructured-read by the map (:98 `({ selector })` —
/// U6a quirk); (8) the message names of the closures (:105
/// «ZenBoost:ZapBarUnzap» — the child_ops B303 constant name; :121
/// «ZenBoost:DisableZapMode» — the parent_ops B304 constant name)
/// are HOST-SIDE closure internals (the DONE send/on_hover/
/// on_unhover ports receive them at call time — NOT port-owned).
/// The `entries` list rides `selectors: &[&str]` (the count is
/// unread — quirk 7); the hovered index rides the family
/// `ZapBarState` carrier (:107 reads the field on_hover/on_unhover
/// write). The handler CONCRETE bodies are the DONE ports'
/// business (host composition).
pub fn render(
    state: &ZapBarState,
    selectors: &[&str],
    tooltips: &[String],
    construct_hover_handler: impl Fn(i64, &str),
    construct_unhover_handler: impl Fn(),
    construct_unzap_handler: impl Fn(&str),
    construct_disable_handler: impl Fn(),
) -> ZapBarRender {
    // JS: ${this.entries.map(({ selector }, index) => html`...`)} —
    //     the map rides the entries IN ORDER (the count field :98
    //     is NOT read — QUIRK 7).
    let entries: Vec<ZapBarRenderEntry> = selectors
        .iter()
        .enumerate()
        .map(|(index, selector)| {
            // JS: title=${this._tooltips[index] ?? ""} — the ?? fallback.
            let title = tooltips.get(index).cloned().unwrap_or_default();
            // JS: @mouseenter=${() => this.#onHover(index, selector)} —
            //     the construction leg (attribute order :103).
            construct_hover_handler(index as i64, selector);
            // JS: @mouseleave=${() => this.#onUnhover()} — :104.
            construct_unhover_handler();
            // JS: @click=${() => this.#send("ZenBoost:ZapBarUnzap",
            //     { selector })} — :105.
            construct_unzap_handler(selector);
            // JS: ${this._hoveredIndex === index ? "×" : index + 1} —
            //     the label ternary (:107).
            let label = if state.hovered_index == index as i64 {
                ZAP_BAR_HOVER_LABEL.to_string()
            } else {
                (index + 1).to_string()
            };
            ZapBarRenderEntry {
                unzap_class: ZEN_ZAP_BAR_UNZAP_CLASS,
                title,
                label,
            }
        })
        .collect();
    // JS: data-l10n-id=${this.entries.length ? "zen-remove-zap-helper"
    //     : "zen-add-zap-helper"} — the helper ternary (:113-115).
    let helper_l10n_id = if selectors.is_empty() {
        ZEN_ADD_ZAP_HELPER_L10N
    } else {
        ZEN_REMOVE_ZAP_HELPER_L10N
    };
    // JS: done-button @click=${() => this.#send("ZenBoost:DisableZapMode")}
    //     — the disable construction (:121), exactly once.
    construct_disable_handler();
    ZapBarRender {
        stylesheet_href: ZAP_BAR_CSS_HREF,
        list_class: ZEN_ZAP_BAR_LIST_CLASS,
        entries,
        helper_class: ZEN_ZAP_BAR_HELPER_CLASS,
        helper_l10n_id,
        done_class: ZEN_ZAP_BAR_DONE_CLASS,
        done_l10n_id: ZEN_ZAP_DONE_L10N,
    }
}
