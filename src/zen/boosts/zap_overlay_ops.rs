// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::selector_ops::STATE_SELECTING;

/// Pure data carrier of the observed `ZapOverlay` state read by the `mode`
/// getter (`ZenZapOverlayChild.sys.mjs:13` `export class ZapOverlay`).
/// Only the observed `#mode` member is carried; the other private members
/// (`#initialized` `:16`, `#selectorComponent` `:18`, `#dissolvePoolSize`
/// `:22`, ...) are separate positions, UNKNOWN here, not fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZapOverlay {
    /// Observed private field `#mode` (declared `:19`, assigned `:35`, read
    /// `:52`, `:100`). Doc comment `:27-30` observed: `@param {string}
    /// [mode]` — "zap" hides what is picked, "focus" hides everything but
    /// what is picked; constructor default `"zap"` (`:31`).
    pub mode: String,
}

/// Clean-room `get mode()` of `ZapOverlay`.
///
/// Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:51-53`:
/// `get mode() { return this.#mode; }` — the getter mirrors the private
/// field verbatim (no transformation, no guards observed). The carrier type
/// guarantees the field exists (the JS private field is always initialized:
/// `#mode = "zap"` at `:19`); no fabricated absence semantics. Queue note:
/// canonical name `mode` covers 1 original position (Q0636). No DOM,
/// no actor, no FFI, no panic.
#[must_use]
pub fn mode(state: &ZapOverlay) -> &str {
    &state.mode
}

/// Clean-room `handleSelectComponentSelect(cssSelector)`.
///
/// Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:99-101`:
/// `handleSelectComponentSelect(cssSelector) { this.#handleZap(cssSelector,
/// this.#mode); }` — doc comment `:95-98`: "Handles the onSelect callback
/// from the SelectComponent". Observed contract: one select callback performs
/// exactly one `#handleZap` dispatch forwarding the `cssSelector` and the
/// overlay's CURRENT mode (`this.#mode`, the same private field the `mode`
/// getter mirrors). It is bound as a callback at `:41`
/// (`this.handleSelectComponentSelect.bind(this)`). The private `#handleZap`
/// method IS a queue position (Q0641, corrected B033 — the B006-era note
/// "NOT a separate queue position / private `#` methods are not captured by
/// the audit" predates the current audit numbering; private `#`-methods ARE
/// captured: #cancelZap Q0643, #handleZap Q0641, #hostWithoutPort Q0656);
/// its dissolve/prefs body is a complex separate concern with its own future
/// unit — here it is injected as `impl FnOnce(&str, &str)` representing the
/// `#handleZap(cssPath, mode)` call (closure-injection precedent); no part
/// of its body is fabricated here. The current mode is read from the
/// `ZapOverlay` carrier (faithful to `this.#mode`). No DOM, no actor, no
/// FFI, no command execution, no panic. Queue note: canonical name
/// `handleSelectComponentSelect` covers 1 original position (Q0639).
pub fn handle_select_component_select(
    state: &ZapOverlay,
    css_selector: &str,
    handle_zap: impl FnOnce(&str, &str),
) {
    handle_zap(css_selector, &state.mode);
}

/// Clean-room `#cancelZap()`.
///
/// Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:156-158`:
/// `#cancelZap() { this.#selectorComponent.setState(lazy.SelectorComponent.STATES.SELECTING); }`
/// — doc comment `:153-155`: "Cancels the current zap operation". Same
/// SELECTING target value as `cancel_select` (Q0577,
/// `selector_ops::STATE_SELECTING`) but dispatched through the
/// `#selectorComponent` field (`:18`, host state — the lazy-imported
/// `SelectorComponent` instance) instead of `this`; the body is otherwise
/// the same one-dispatch shape (no return, no guard). Observed call sites:
/// `:205`, `:223`. The receiver's `setState` is host state — injected as
/// `impl FnOnce(&str)` capturing the selector component at the call site
/// (closure-injection precedent); nothing of `setState` is fabricated here.
/// The body text mirrors `cancel_select` because the original bodies are
/// equivalent up to the receiver — the two queue positions (Q0577, Q0643)
/// are distinct units with distinct receivers, not aliases. Queue note:
/// canonical name `cancelZap` covers 1 original position (Q0643). No DOM,
/// no actor, no FFI, no command execution, no panic.
pub fn cancel_zap(set_state: impl FnOnce(&str)) {
    set_state(STATE_SELECTING);
}

/// Clean-room `elements.forEach(async element => { ... })` admission rule of
/// `#handleZap` — the anonymous callback captured by the audit as `forEach`.
///
/// Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:125-142`, inside
/// `#handleZap(cssPath, mode)`, dissolve branch (`mode === "zap" &&
/// !this.window.gReduceMotion && useDissolve`, `:121`): `let counter = 0;
/// elements.forEach(async element => { if (counter >= this.#dissolvePoolSize)
/// { return; } counter++; this.#getNextDissolveEffect().then(dissolve =>
/// { ... }); });`. Observed synchronous skeleton: NodeList iteration in
/// document order; a shared `counter` admits an element only while
/// `counter < #dissolvePoolSize` (observed default `5`, `:21`), then
/// increments BEFORE scheduling; the early `return` inside the callback
/// skips that element only (`forEach` semantics — iteration continues). Each
/// admitted element then schedules an async dissolve chain:
/// `#getNextDissolveEffect()` (`:78-92`, pool growth + round-robin index) →
/// `dissolve.dissolve(element, done)` → on done: `addZapSelector(cssPath)`
/// (`:133` — ONE argument: mode is NOT forwarded on this path, observed;
/// contrast the non-dissolve branch `:144` which passes `mode`),
/// `onZapUpdate()`, `requestAnimationFrame` →
/// `element.style.removeProperty("opacity")`; immediately after scheduling:
/// `element.style.setProperty("opacity", "0", "important")` (`:140`). The
/// async interleaving across elements is host scheduling — UNKNOWN, not
/// modeled; the per-element scheduling body is injected as `impl FnMut`
/// receiving the element index (elements are DOM — opaque at the call site,
/// closure-injection precedent).
///
/// Admission math (provable from the counter rule, pinned by tests): the
/// admitted count is exactly `min(element_count, dissolve_pool_size)` and
/// the admitted indices are the first `min(...)` document positions, in
/// order. The original `forEach` returns undefined; the model returns
/// nothing either (the count is verified through the injected closure, not
/// fabricated into the signature). No panic (usize; `counter` is bounded by
/// `element_count`, no overflow), no DOM, no FFI, no command execution.
/// Queue note: canonical name `forEach` covers 4 original positions — Q0642
/// (this unit, the modeled body) and Q2409 (`ZenGradientGenerator.mjs:2523`,
/// size 17), Q2924 (`ZenSiteDataPanel.sys.mjs:261`), Q2957
/// (`ZenUBActionsProvider.sys.mjs:425`) — name-based matching marks all
/// DONE; the other 3 are rework candidates needing their own units (the
/// `clamp` multi-position caveat precedent).
pub fn for_each(element_count: usize, dissolve_pool_size: usize, mut admit: impl FnMut(usize)) {
    let mut counter = 0usize;
    for index in 0..element_count {
        if counter >= dissolve_pool_size {
            continue;
        }
        counter += 1;
        admit(index);
    }
}

/// Fixed notification topic used by `onZapUpdate` (observed constant,
/// `ZenZapOverlayChild.sys.mjs:108`).
const ZAP_LIST_UPDATE_TOPIC: &str = "zap-list-update";

/// Clean-room `onZapUpdate()`.
///
/// Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:106-109` (doc
/// `:103-105`: "Notifies listeners for an update in the zap list"):
/// `onZapUpdate() { this.updateZapList();
/// this.zenBoostsChild.sendNotify("zap-list-update"); }` — two observed
/// operations in order: the list refresh and one notification under the
/// fixed topic `"zap-list-update"` (`:108`). No return value, no guard.
///
/// `this.updateZapList()` (`:164`) is queue position Q0644 (NOT_STARTED,
/// separate future position) and is injected as `impl FnOnce()`;
/// `this.zenBoostsChild.sendNotify(topic)` is the modeled `send_notify`
/// (`child_ops.rs`, Q0674) reached through the `zenBoostsChild` actor
/// reference (host state) — injected here as `impl FnOnce(&str)` representing
/// the call (closure-injection precedent). No DOM, no FFI, no command
/// execution, no panic. Queue note: canonical name `onZapUpdate` covers 1
/// original position (Q0640).
pub fn on_zap_update(update_zap_list: impl FnOnce(), send_notify: impl FnOnce(&str)) {
    update_zap_list();
    send_notify(ZAP_LIST_UPDATE_TOPIC);
}

/// Clean-room `endZapPreview()`.
///
/// Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:211-214` (doc
/// `:208-210`: "Ends the preview started by previewZap."):
/// `endZapPreview() { this.zenBoostsChild.tempHideZappedElement();
/// this.#selectorComponent.removeHighlight(); }` — two observed operations in
/// order: the zapped element re-show and the selector highlight removal. No
/// return value, no guard.
///
/// `tempHideZappedElement` is queue position Q0669
/// (`ZenBoostsChild.sys.mjs:375`, NOT_STARTED) reached through the
/// `zenBoostsChild` actor reference (host state); `removeHighlight` is queue
/// position Q0580 (`ZenSelectorComponent.sys.mjs:296`, NOT_STARTED) reached
/// through the observed `#selectorComponent` field — both injected as `impl
/// FnOnce()` (closure-injection precedent). The counterpart
/// `previewZap(selector)` (`:190`, Q0645) starts the preview this unit ends
/// (doc cross-reference `:209`); it is a separate position, not modeled here.
/// No DOM, no FFI, no command execution, no panic. Queue note: canonical name
/// `endZapPreview` covers 1 original position (Q0646).
pub fn end_zap_preview(temp_hide_zapped_element: impl FnOnce(), remove_highlight: impl FnOnce()) {
    temp_hide_zapped_element();
    remove_highlight();
}
