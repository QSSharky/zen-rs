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

/// Clean-room `get mode()` of `ZapOverlay`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:51-53` (Q0636)
/// details: archive/FINDINGS_batches_B033.md.
#[must_use]
pub fn mode(state: &ZapOverlay) -> &str {
    &state.mode
}

/// Clean-room `handleSelectComponentSelect(cssSelector)`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:99-101` (Q0639,Q0641,Q0643,Q0656)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn handle_select_component_select(
    state: &ZapOverlay,
    css_selector: &str,
    handle_zap: impl FnOnce(&str, &str),
) {
    handle_zap(css_selector, &state.mode);
}

/// Clean-room `cancelZap()`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:156-158` (Q0577,Q0643)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn cancel_zap(set_state: impl FnOnce(&str)) {
    set_state(STATE_SELECTING);
}

/// Clean-room `elements.forEach(async element => { ... })` admission rule of `handleZap` — the anonymous callback captured by the audit as `forEach` (Q0642,Q2409,Q2924,Q2957)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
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

/// Clean-room `onZapUpdate()`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:106-109` (doc (Q0640,Q0644,Q0674)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn on_zap_update(update_zap_list: impl FnOnce(), send_notify: impl FnOnce(&str)) {
    update_zap_list();
    send_notify(ZAP_LIST_UPDATE_TOPIC);
}

/// Clean-room `endZapPreview()`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:211-214` (doc (Q0580,Q0645,Q0646,Q0669)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn end_zap_preview(temp_hide_zapped_element: impl FnOnce(), remove_highlight: impl FnOnce()) {
    temp_hide_zapped_element();
    remove_highlight();
}

/// Clean-room `dissolveEffectPool.forEach(dissolve => dissolve.tearDown())`
/// callback of `tearDown` (`ZenZapOverlayChild.sys.mjs:238-240`, Q0660).
/// Divergent sibling of the admission-rule `for_each` (handleZap `:125`
/// family): no counter, no pool-size cap — every pool member is torn down.
/// The pool is push-built (`:83`), hence dense; JS forEach hole-skipping
/// is not representable (recorded, not modeled).
pub fn teardown_for_each(pool_len: usize, mut tear_down: impl FnMut(usize)) {
    for index in 0..pool_len {
        tear_down(index);
    }
}

/// Clean-room `handleEvent(event, prevent)` of `ZapOverlay`
/// (`ZenZapOverlayChild.sys.mjs:252-254`, Q0661, JSDoc `:246-251`):
/// optional-chaining delegation — the selector-component field receives
/// the event and the prevent flag only when the component exists; a null
/// component is a silent no-op. The event travels as an opaque generic
/// value (callers forward references, mirroring the JS object-reference
/// passing of `:253`). Queue head of the `handleEvent` family (x17 rows);
/// the ZenSelectorComponent `:440` body is a separate position.
pub fn handle_event<E>(event: E, prevent: bool, component: Option<impl FnOnce(E, bool)>) {
    if let Some(dispatch) = component {
        dispatch(event, prevent);
    }
}

/// Clean-room `tearDown()` of `ZapOverlay`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:232-244` (Q0659):
/// the fixed `tearDown()` sequence — `#initialized` reset to `false`, the
/// selector component torn down and then dropped, every dissolve-pool
/// member torn down, then the `window`/`document` references dropped.
/// No branch, no guard: the sequence runs unconditionally; only the
/// pool length varies. The four writes are caller seams (the fields
/// live on the host instance — `cancel_zap` set_state precedent); the
/// pool iteration delegates to the already-ported callback
/// (`teardown_for_each`, Q0660) — no second model of the same loop.
/// Family note: the two sibling `tearDown` bodies (ZenSelectorComponent
/// `:329`, ZenZapDissolve `:599`) are different positions with
/// different bodies — not covered here (queue rows stay theirs).
pub fn tear_down(
    set_initialized: impl FnOnce(bool),
    selector_component_tear_down: impl FnOnce(),
    clear_selector_component: impl FnOnce(),
    pool_len: usize,
    tear_down_pool_member: impl FnMut(usize),
    clear_window: impl FnOnce(),
    clear_document: impl FnOnce(),
) {
    set_initialized(false);
    selector_component_tear_down();
    clear_selector_component();
    teardown_for_each(pool_len, tear_down_pool_member);
    clear_window();
    clear_document();
}

// --- B246: the unzap orchestrator (Q0658; the end_zap_preview /
// --- cancel_zap / on_zap_update DONE sisters above are the composed
// --- bodies — the tear_down composition precedent, no second model).

/// Clean-room port: the unzap orchestrator (`unzap(selector)`,
/// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:221-227`, Q0658 — size 7;
/// the JSDoc `:216-220` records the chrome-bar unzap-button intent): the
/// FIXED four-delegation sequence with NO branch and NO guard —
/// `endZapPreview()` THEN `#cancelZap()` THEN
/// `zenBoostsChild.removeZapSelector(selector)` THEN `onZapUpdate()`
/// (probe b246_probe.js U1 pins the full six-leg order; U2 the selector
/// passthrough). The first, second and fourth delegations COMPOSE the
/// already-ported sisters (`end_zap_preview`, `cancel_zap`,
/// `on_zap_update`) — the tear_down composition precedent (the bodies
/// exist exactly once, here): the caller supplies their leaf seams, and
/// the constants ride inside (`cancel_zap` → `STATE_SELECTING`;
/// `on_zap_update` → the private `ZAP_LIST_UPDATE_TOPIC` «zap-list-
/// update»). The third delegation `removeZapSelector(selector)` is the
/// `zenBoostsChild` actor call — a host seam carrying the selector
/// (the JSDoc `:219` «The zapped selector»).
pub fn unzap(
    selector: &str,
    temp_hide_zapped_element: impl FnOnce(),
    remove_highlight: impl FnOnce(),
    set_state: impl FnOnce(&str),
    remove_zap_selector: impl FnOnce(&str),
    update_zap_list: impl FnOnce(),
    send_notify: impl FnOnce(&str),
) {
    // JS: this.endZapPreview();
    end_zap_preview(temp_hide_zapped_element, remove_highlight);
    // JS: this.#cancelZap();
    cancel_zap(set_state);
    // JS: this.zenBoostsChild.removeZapSelector(selector);
    remove_zap_selector(selector);
    // JS: this.onZapUpdate();
    on_zap_update(update_zap_list, send_notify);
}

// --- B258: the initialize-twins + mouse-trio — this file carries the
// --- Q0647 initialize (the ZapOverlayChild twin; Q0628 went to
// --- zap_dissolve.rs, the mouse trio to editor_ops.rs).

/// Clean-room port: the overlay initializer (`initialize()` —
/// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:58`, Q0647 — size 13,
/// ASYNC with NO await: the port orchestrates the legs SYNCHRONOUSLY —
/// the B257 initialize precedent): `if (this.#initialized) { console.warn
/// ("[ZenZapOverlayChild]: Skipping initialize because initialized.");
/// return; } this.#selectorComponent.initialize(); this.#initialized =
/// true; this.updateZapList();` — the GUARD logs the VERBATIM warning
/// literal PORT-SIDE and then the rest is SILENT (probe W1/W2/W5 — the
/// warn leg is the ONLY guard leg); the delegate `#selectorComponent
/// .initialize()` is the Q0574 DONE method (the B257 port — the NS seam
/// CLOSED; the host wires it); the flag write precedes updateZapList
/// (probe W4); updateZapList is the Q0654 queued method = a SEAM (the
/// B100 precedent). FAMILY NOTE: the canonical name `initialize` is
/// carried by THREE modules (selector_ops Q0574 + this + zap_dissolve
/// Q0628) — the boosts-level re-export stays OFF (the get_element_by_id
/// B169 precedent — full module paths for tests + audit).
pub fn initialize(
    initialized: bool,
    console_warn: impl FnOnce(&str),
    selector_component_initialize: impl FnOnce(),
    mark_initialized: impl FnOnce(),
    update_zap_list: impl FnOnce(),
) {
    // JS: if (this.#initialized) { console.warn("..."); return; } — the
    // GUARD: the warn literal VERBATIM port-side, then SILENT (probe
    // W1/W2/W5).
    if initialized {
        console_warn("[ZenZapOverlayChild]: Skipping initialize because initialized.");
        return;
    }
    // JS: this.#selectorComponent.initialize(); — the Q0574 DONE delegate
    // (the B257 port; the host wires it).
    selector_component_initialize();
    // JS: this.#initialized = true; — the flag write BEFORE updateZapList
    // (probe W4).
    mark_initialized();
    // JS: this.updateZapList(); — the Q0654 queued method = seam (LAST).
    update_zap_list();
}
