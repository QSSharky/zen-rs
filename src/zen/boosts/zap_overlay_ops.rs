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

/// Clean-room `get mode()` of `ZapOverlay`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:51-53` (Q0646)
/// details: archive/FINDINGS_batches_B033.md.
#[must_use]
pub fn mode(state: &ZapOverlay) -> &str {
    &state.mode
}

/// Clean-room `handleSelectComponentSelect(cssSelector)`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:99-101` (Q0649,Q0641,Q0643,Q0656)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn handle_select_component_select(
    state: &ZapOverlay,
    css_selector: &str,
    handle_zap: impl FnOnce(&str, &str),
) {
    handle_zap(css_selector, &state.mode);
}

/// Clean-room `cancelZap()`. Original `src/zen/boosts/ZenZapOverlayChild.sys.mjs:156-158` (Q0653,Q0643)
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

// --- B270: the ZenZapOverlayChild lifecycle trio (Q0648/Q0656/Q0654) —
// --- the AUTONOMOUS strongest-link pick (no question round): the TOP
// --- non-skip head cluster (#19/#20/#22); B269 CLOSED the previewZap
// --- showHighlight dependency (the Q0584 port); update_zap_list CLOSES
// --- the initialize (Q0647) + on_zap_update (Q0650) seams — the B269
// --- show_highlight/update_highlight precedent. The async bodies ride
// --- the B205/B257 host-resolved-seam convention (NO promise modelling).

/// Clean-room port: the lazy dissolve-effect getter (`#getNextDissolveEffect()`
/// — `src/zen/boosts/ZenZapOverlayChild.sys.mjs:78`, Q0648 — size 15, ASYNC:
/// the port orchestrates SYNCHRONOUSLY, the B205/B257 precedent — the seams
/// deliver the RESOLVED values): the ctor branch (`currentDissolveIndex >=
/// pool.length` → `new lazy.ZapDissolve(this.document)` → `await
/// .initialize()` → `pool.push`), the index CAPTURE before the write, the
/// modulo rotation `(index + 1) % poolSize` (the `#dissolvePoolSize = 5`
/// field `:21` — NEVER written, the host invariant; DIVERGENCE: pool_size 0
/// → JS NaN vs Rust panic — recorded, not modelled), the pool-array return.
/// SEAMS: create_dissolve_effect ← the lazy ctor (the document handle rides
/// the parameter); initialize_dissolve_effect ← the awaited initialize
/// (Q0629 — the queued ZapDissolve method; host-resolved); pool_push /
/// set_current_dissolve_index ← the host-state writes; pool_get ← the
/// array read. The Q0651 handleZap caller is the deep head (#70) — the
/// for_each admission-rule sister (Q0652 family) is R1-skipped. Probe pins
/// (/tmp/opencode/b270_probe.js D1–D7; Node v24 host-language
/// reimplementation; NOT original-code runs): D1 the no-ctor path; D2 the
/// ctor chain order; D3 the capture PRECEDES the write (QUIRK); D4 the
/// modulo wrap; D5 the boundaries (== poolLen → ctor; == poolLen-1 → wrap);
/// D6 the effect identity flow; D7 purity ×1000.
#[allow(clippy::too_many_arguments)]
pub fn get_next_dissolve_effect(
    document: u64,
    current_dissolve_index: usize,
    pool_len: usize,
    pool_size: usize,
    create_dissolve_effect: impl FnOnce(u64) -> u64,
    initialize_dissolve_effect: impl FnOnce(u64),
    pool_push: impl FnOnce(u64),
    set_current_dissolve_index: impl FnOnce(usize),
    pool_get: impl FnOnce(usize) -> u64,
) -> u64 {
    // JS: if (this.#currentDissolveIndex >= this.#dissolveEffectPool.length) {
    if current_dissolve_index >= pool_len {
        // JS: const dissolveEffect = new lazy.ZapDissolve(this.document);
        // — the LAZY ctor (the document handle; the B269 eager-parameter
        // convention — the field read rides the parameter).
        let effect = create_dissolve_effect(document);
        // JS: await dissolveEffect.initialize(); — the B205 host-resolved
        // seam (the promise is NOT modelled).
        initialize_dissolve_effect(effect);
        // JS: this.#dissolveEffectPool.push(dissolveEffect); — the pool is
        // push-built, hence DENSE (the teardown_for_each :81 note).
        pool_push(effect);
    }
    // JS: const returnIndex = this.#currentDissolveIndex; — QUIRK (probe
    // D3): the capture PRECEDES the index write (the get sees the ORIGINAL
    // index, the set sees the rotated one).
    let return_index = current_dissolve_index;
    // JS: this.#currentDissolveIndex = (this.#currentDissolveIndex + 1) %
    //     this.#dissolvePoolSize; — the modulo rotation (port-side
    // arithmetic; the DIVERGENCE note above).
    set_current_dissolve_index((current_dissolve_index + 1) % pool_size);
    // JS: return this.#dissolveEffectPool[returnIndex]; — the ASYNC return
    // is the plain u64 (the host resolves; the B205 precedent).
    pool_get(return_index)
}

/// Clean-room port: the zap preview (`previewZap(selector)` —
/// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:190`, Q0656 — size 17, SYNC):
/// the FIXED three-leg order — `zenBoostsChild.tempShowZappedElement`
/// FIRST, the rAF body (the `#initialized` guard + querySelectorAll + the
/// length-gated `#selectorComponent.showHighlight(selection)`), the
/// `#cancelZap()` tail LAST (the synchronous tail AFTER the schedule —
/// the B268 disableAllPickers precedent). The rAF body captures the
/// 'static seams (the B267/B268 Box precedent); the `#initialized` read is
/// EAGER (the B268 divergence precedent — JS reads it inside the body, the
/// next frame). SEAMS: temp_show_zapped_element / cancel_zap ← the
/// cross-object + private-method calls (the Q0653 DONE port needs
/// set_state — NOT available here → the B255 bare seam, the B169 shadow
/// param); query_selector_all ← the document call (the get_selection
/// Q0599 precedent — the Vec<u64> carrier); show_highlight ← the Q0584
/// DONE port host-wired (the B269 concrete port; the B257 bare-seam
/// convention — the selection vec flows VERBATIM). Probe pins
/// (/tmp/opencode/b270_probe.js P1–P7): P1 the fixed order; P2 the
/// not-initialized SILENT body; P3 the empty selection (NO highlight);
/// P4 the selection identity; P5 the selector passthrough; P6 the eager
/// guard value; P7 purity ×1000.
pub fn preview_zap(
    selector: String,
    initialized: bool,
    temp_show_zapped_element: impl FnOnce(&str),
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    query_selector_all: impl FnOnce(&str) -> Vec<u64> + 'static,
    show_highlight: impl FnOnce(Vec<u64>) + 'static,
    cancel_zap: impl FnOnce(),
) {
    // JS: this.zenBoostsChild.tempShowZappedElement(selector); — the
    // reveal FIRST (the JSDoc `:193-194`: the layout lands the NEXT frame).
    temp_show_zapped_element(&selector);
    // JS: this.window.requestAnimationFrame(() => { ... }); — the body
    // captures the 'static seams (the Box precedent).
    request_animation_frame(Box::new(move || {
        // JS: if (!this.#initialized) { return; } — the EAGER guard value
        // (the B268 divergence precedent; probe P2/P6).
        if !initialized {
            return;
        }
        // JS: const selection = this.document.querySelectorAll(selector);
        let selection = query_selector_all(&selector);
        // JS: if (selection.length) { this.#selectorComponent.showHighlight
        //     (selection); } — the Q0584 DONE port host-wired (probe P3/P4:
        // the EMPTY selection skips the highlight).
        if !selection.is_empty() {
            show_highlight(selection);
        }
    }));
    // JS: this.#cancelZap(); — the Q0653 DONE port host-wired; set_state
    // NOT available → the B255 bare seam (the B169 shadow param).
    cancel_zap();
}

/// Clean-room port: the zap-list refresh (`updateZapList()` —
/// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:164`, Q0654 — size 19, ASYNC:
/// the B205 host-resolved seam convention): the `await
/// zenBoostsChild.getZapSelectors()` FIRST (QUIRK probe U1 — the seam runs
/// BEFORE the guard), the compound guard (`!#initialized || !selectors`),
/// the destructuring `const { zapSelectors } = selectors` (HOST-RESOLVED —
/// the seam delivers the list; None = the falsy object), the map loop with
/// the per-element try/catch (the Q0655 map-lambda line is R1-skipped; the
/// loop rides the port — the for_each admission-rule precedent, no second
/// model), the send LAST. The entries members ARE observed HERE (the
/// construction site `{ selector, count }` — the child_ops ZapBarEntry
/// opaque marker stays the chrome-side carrier; the host bridges the
/// pairs). The falsy selector = "" (the handle-null convention; JS null
/// NOT representable — divergence recorded). This port CLOSES the
/// initialize (Q0647) + on_zap_update (Q0650) seams (the B269 precedent).
/// SEAMS: count_query ← the querySelectorAll().length (None = the THROW —
/// probe U5: the count stays 0, the loop CONTINUES; the falsy selector
/// queries NOTHING — probe U4); send_zap_bar_update ← the actor call (the
/// child_ops Q0671 DONE port host-wired). Probe pins (/tmp/opencode/
/// b270_probe.js U1–U7): U1 the await-before-guard; U2 the falsy
/// selectors; U3 the entries map order; U4 the falsy selector; U5 the
/// throw-catch; U6 the empty list (the guard does NOT check emptiness);
/// U7 purity ×1000.
pub fn update_zap_list(
    initialized: bool,
    get_zap_selectors: impl FnOnce() -> Option<Vec<String>>,
    mut count_query: impl FnMut(&str) -> Option<usize>,
    send_zap_bar_update: impl FnOnce(Vec<(&str, usize)>),
) {
    // JS: const selectors = await this.zenBoostsChild.getZapSelectors(); —
    // the B205 host-resolved seam (the promise + the destructuring are
    // host-side; the divergence recorded above).
    let selectors = get_zap_selectors();
    // JS: if (!this.#initialized || !selectors) { return; } — QUIRK (probe
    // U1): the seam ran BEFORE the guard (the JS evaluation order).
    if !initialized || selectors.is_none() {
        return;
    }
    // JS: const { zapSelectors } = selectors; — the guarded destructuring
    // (the manager_ops :1457 guarded-expect precedent).
    let zap_selectors = selectors.expect("guard: falsy selectors returned earlier");
    // JS: const entries = zapSelectors.map(selector => { ... }); — the
    // R1-skipped Q0655 lambda rides the loop (the for_each precedent).
    let mut entries: Vec<(&str, usize)> = Vec::new();
    for selector in &zap_selectors {
        // JS: let count = 0; try { count = selector ?
        //     this.document.querySelectorAll(selector).length : 0; }
        //     catch { /* An invalid selector matches nothing. */ } — the
        // None = the throw (probe U5); the falsy selector = "" (probe U4).
        let count = if selector.is_empty() {
            0
        } else {
            count_query(selector).unwrap_or(0)
        };
        entries.push((selector.as_str(), count));
    }
    // JS: this.zenBoostsChild.sendZapBarUpdate(entries); — the child_ops
    // Q0671 DONE port host-wired (the pairs ride; the LAST leg).
    send_zap_bar_update(entries);
}
