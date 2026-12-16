// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Action-handler family of `ZenGradientGenerator.mjs` (B089 cluster
//! Q2497, Q2503, Q2510; B092 adds Q2504, Q2505, Q2513 — the editing-
//! workspace state accessors and the gradient-cache invalidation; B094
//! adds Q2506 the picker opener; B096 adds Q2509 the panel-close
//! handler): the native-accent-cache invalidation closure
//! (`invalidate` :2314 — an arrow-const inside
//! `#initNativeAccentColorInvalidation()`; B087 `getBrowserBg`
//! precedent: a NAMED definition, not a lambda call-site), the dot-list
//! rebuild loop (`recalculateDots` :2396) and the panel-open handler
//! (`handlePanelOpen` :2501). All three delegate their platform touches
//! to caller seams (observer registration, DOM element creation,
//! timer). NAME COLLISION (gate-relevant): `invalidate` already exists
//! in `zen::sync::model` (`model.rs:412`) and `zen/mod.rs` glob-exports
//! both modules — NOT flat-re-exported (`theme_values::is_dark_mode`
//! B079 precedent): canonical path
//! `zen::spaces::picker_actions::invalidate`. JS semantics (cache →
//! null, call-count + order, verbatim `true`/`200`, the deferred timer
//! firing) pinned by local host-language probes (Node v24,
//! `/tmp/opencode/b089_probe.js`, NOT original-code runs).

use super::theme_structure::GradientColor;
use super::Workspace;
use std::collections::HashMap;

/// The `setTimeout` delay of `handlePanelOpen`
/// (`ZenGradientGenerator.mjs:2505`) — verbatim `200`.
pub const K_PANEL_OPEN_DELAY_MS: f64 = 200.0;

/// `invalidate` (`ZenGradientGenerator.mjs:2314`, Q2497) — the arrow-const
/// `() => { this.#nativeAccentColorCache = null; }`. Probe pins: the
/// cache goes to `null` (Rust seam: `&mut Option<[f64; 3]>` ← the
/// `#nativeAccentColorCache = null` field (:194), consumed by
/// `getNativeAccentColor` (Q2499 — DONE as `get_native_accent_color` in
/// accent_color.rs, B097) as an RGB triple or
/// null); the closure returns `undefined` (Rust: `()`); DOUBLE
/// invalidation is idempotent (no crash). SEAMS: the observer
/// registrations — `Services.obs.addObserver(invalidate,
/// "look-and-feel-changed")` (:2316), `Services.prefs.addObserver
/// ("zen.theme.accent-color", invalidate)` (:2317), the `unload`
/// listener (:2318+) — are the CALLER's; the port is the callback body.
pub fn invalidate(native_accent_color_cache: &mut Option<[f64; 3]>) {
    *native_accent_color_cache = None;
}

/// `recalculateDots` (`ZenGradientGenerator.mjs:2396`, Q2503):
/// `for (const color of colors) { this.createDot(color, true); }`.
/// Probe pins: call-count equals the color count, ORDER preserved, the
/// second argument VERBATIM `true` (fromWorkspace); the empty array →
/// zero calls (no crash). DIVERGENCE recorded: the JS `for..of` THROWS
/// `TypeError` on null/undefined (probe: not iterable) — the Rust slice
/// seam collapses those to the caller passing `&[]` (Rust cannot throw;
/// out of domain — the call sites pass arrays). SEAM: `create_dot` ←
/// `this.createDot` (the DOM method :2410+ — `document.createElement
/// ("div")` + classList; not ported here).
pub fn recalculate_dots(colors: &[GradientColor], create_dot: &dyn Fn(&GradientColor, bool)) {
    for color in colors {
        create_dot(color, true);
    }
}

/// `handlePanelOpen` (`ZenGradientGenerator.mjs:2501`, Q2510):
/// `this.initThemePicker(); setTimeout(() => {
/// this.updateCurrentWorkspace(); }, 200);`. Probe pins: `initThemePicker`
/// fires SYNCHRONOUSLY FIRST, then the timer registers with the VERBATIM
/// delay `200` (`K_PANEL_OPEN_DELAY_MS`); `updateCurrentWorkspace` does
/// NOT fire synchronously — only when the timer fires (the firing is the
/// caller's seam). SEAMS: `init_theme_picker` ← `this.initThemePicker`
/// (:645), `update_current_workspace` ← `this.updateCurrentWorkspace`,
/// `set_timeout` ← `window.setTimeout` (the delay passes through
/// verbatim; the port does not model the async clock).
pub fn handle_panel_open(
    init_theme_picker: &dyn Fn(),
    update_current_workspace: &dyn Fn(),
    set_timeout: &dyn Fn(f64, &dyn Fn()),
) {
    init_theme_picker();
    set_timeout(K_PANEL_OPEN_DELAY_MS, update_current_workspace);
}

/// `handlePanelClose` (`ZenGradientGenerator.mjs:2489`, Q2509) —
/// `if (this.updated) { this.updateCurrentWorkspace(false); }
/// this.uninitThemePicker(); if (this.#editingWorkspaceId) {
/// this.#editingWorkspaceId = null;
/// this.panel.setAttribute("hidepopovertail", "true");
/// this.onWorkspaceChange(gZenWorkspaces.getActiveWorkspace()); }`.
/// Probe pins (/tmp/opencode/b096_probe.js P1–P10, Node v24 host):
/// - P1/P2/P4/P9: falsy `updated` (undefined/false/0) → the update seam
///   is SKIPPED; `uninitThemePicker` fires UNCONDITIONALLY (second
///   statement, :2493).
/// - P3/P7: truthy `updated` → `update_current_workspace(false)` — the
///   `false` literal passes through the seam ARGS verbatim (the B094
///   K_PANEL_OPEN_DELAY_MS precedent; the `skipSave = true` default of
///   :2432 lives caller-side on the open path — the B089 `Fn()` shape).
/// - P5 QUIRK: `#editingWorkspaceId = ""` is JS-FALSY → the block is
///   SKIPPED and the field is NOT overwritten (a naive `is_some()`
///   diverges; the B092 "JS falsiness lives at the CONSUMERS" contract —
///   this function IS such a consumer, :2494).
/// - P6/P7 order: null-write → setAttribute → getActiveWorkspace →
///   onWorkspaceChange; P8: the seam writes `updated` (:2433) and the
///   null-write make a REPEAT call fire only `uninit` again; P10: a
///   whitespace id is TRUTHY (the block fires).
///
/// SEAMS: `updated` ← `this.updated` (dynamic prop — no declaration
/// line; undefined ≡ false, the B088 falsy precedent; the writer is
/// :2433); `editing_workspace_id` ← the caller-owned `#editingWorkspaceId`
/// field (B094 `&mut Option<String>` convention — field :2402, null ≡
/// None); `update_current_workspace` ← `this.updateCurrentWorkspace`
/// (Q2507 — queued complex s56: the seam boundary); `uninit_theme_picker`
/// ← `this.uninitThemePicker` (:657, Q2418 — queued; the DOM-teardown
/// family deferred with Q2490/Q2491); `panel_set_attribute` ←
/// `this.panel.setAttribute` (the panel is caller-captured — B089/B094
/// convention; the name/value literals pass through verbatim);
/// `get_active_workspace` ← `gZenWorkspaces.getActiveWorkspace` (Q2702
/// queued; AMBIENT CONTRACT: the active workspace EXISTS at panel-close
/// — a null/undefined pass would TypeError at `onWorkspaceChange` :2000
/// `workspace.uuid`, the B094 P8 ambient-pattern precedent);
/// `on_workspace_change` ← `this.onWorkspaceChange` (Q2492 — queued
/// complex s303: the seam boundary, the B094 `&dyn Fn(&Workspace)`
/// shape).
pub fn handle_panel_close(
    updated: bool,
    editing_workspace_id: &mut Option<String>,
    update_current_workspace: &dyn Fn(bool),
    uninit_theme_picker: &dyn Fn(),
    panel_set_attribute: &dyn Fn(&str, &str),
    get_active_workspace: &dyn Fn() -> Workspace,
    on_workspace_change: &dyn Fn(&Workspace),
) {
    // JS: if (this.updated) { this.updateCurrentWorkspace(false); }
    if updated {
        update_current_workspace(false);
    }
    // JS: this.uninitThemePicker();
    uninit_theme_picker();
    // JS: if (this.#editingWorkspaceId) { ... } — JS truthiness:
    // null/undefined/"" are falsy (P5 pin), any non-empty string is
    // truthy (P10 " " pin).
    if editing_workspace_id.as_ref().is_some_and(|s| !s.is_empty()) {
        // JS: this.#editingWorkspaceId = null;
        *editing_workspace_id = None;
        // JS: this.panel.setAttribute("hidepopovertail", "true");
        panel_set_attribute("hidepopovertail", "true");
        // JS: this.onWorkspaceChange(gZenWorkspaces.getActiveWorkspace());
        on_workspace_change(&get_active_workspace());
    }
}

/// `editingWorkspaceId` getter (`ZenGradientGenerator.mjs:2404`, Q2504) —
/// `return this.#editingWorkspaceId;`: the PURE projection of the
/// caller-owned editing-workspace state (field `#editingWorkspaceId =
/// null` :2402 — JS null ≡ None; set to `workspace.uuid` at :2423 by
/// `openThemePickerForWorkspace` — DONE as `open_theme_picker_for_workspace`
/// in B094, THIS module; read back at :2023 inside the
/// `onWorkspaceChange` loop). Probe pins (b092_probe.js E1/E2): null →
/// None, "uuid-1" → Some("uuid-1") — the projection does NOT filter (an
/// empty string passes through; JS falsiness lives at the CONSUMERS).
/// SEAM: caller-owned `&Option<String>` (the B089 recalculate_dots
/// slice precedent — the class field is the caller's).
pub fn editing_workspace_id(editing_workspace_id: &Option<String>) -> Option<&String> {
    editing_workspace_id.as_ref()
}

/// `workspaceBeingEdited` getter (`ZenGradientGenerator.mjs:2408`, Q2505) —
/// `return gZenWorkspaces.getWorkspaceFromId(this.#editingWorkspaceId) ??
/// gZenWorkspaces.getActiveWorkspace();`: the `??` chain — the id lookup
/// wins when present, ELSE the active workspace. Probe pins (b092_probe.js
/// W1–W4): from_id hit → the fallback is NEVER called (LAZINESS —
/// `or_else`); from_id miss / null id → the fallback fires exactly once;
/// both miss → None. SEAMS: `get_workspace_from_id` ← the ambient
/// `gZenWorkspaces.getWorkspaceFromId` (takes the RAW state — null or
/// uuid string; what a null lookup returns is the caller's ambient
/// semantics), `get_active_workspace` ← `gZenWorkspaces.getActiveWorkspace`.
/// The `Workspace` value (uuid, container_tab_id — spaces/mod.rs:104)
/// passes through the seam as an OWNED value (JS hands out object
/// references — the owned-value convention, B089 precedent).
pub fn workspace_being_edited(
    editing_workspace_id: &Option<String>,
    get_workspace_from_id: &dyn Fn(Option<&str>) -> Option<Workspace>,
    get_active_workspace: &dyn Fn() -> Option<Workspace>,
) -> Option<Workspace> {
    get_workspace_from_id(editing_workspace_id.as_deref()).or_else(get_active_workspace)
}

/// `invalidateGradientCache` (`ZenGradientGenerator.mjs:2545`, Q2513) —
/// `delete this.#gradientsCache[uuid];
/// gZenWorkspaces.workspaceElement(uuid)?.onGradientCacheChanged();`.
/// Probe pins (b092_probe.js I1–I3): an existing key is REMOVED (absent
/// key → no-op, no crash); the notify fires REGARDLESS of key presence
/// (the `?.` element-existence check lives at the SEAM boundary — the
/// caller encodes it; DIVERGENCE RISK recorded: a caller firing
/// unconditionally diverges from the `?.` guard); GENERIC over the cache
/// value (the original stores `{ signature, gradient }` at :2600 — the
/// B088 `Theme<T>` precedent). QUIRK (documented, not fixed): the field
/// is a `Map` (:191) but ALL FOUR access sites use BRACKET syntax
/// (:2546 delete, :2562/:2600/:2614 read/write) — `delete map[uuid]` on
/// a Map removes an own PROPERTY, never a Map entry (probe:
/// `cache.size` stays 0); the bracket semantics are self-consistent, so
/// the `HashMap` mirror is faithful. SEAM:
/// `on_gradient_cache_changed` ← `workspaceElement(uuid)?.
/// onGradientCacheChanged` (`&dyn Fn(&str)`).
pub fn invalidate_gradient_cache<V>(
    gradients_cache: &mut HashMap<String, V>,
    uuid: &str,
    on_gradient_cache_changed: &dyn Fn(&str),
) {
    gradients_cache.remove(uuid);
    on_gradient_cache_changed(uuid);
}

/// `openThemePickerForWorkspace` (`ZenGradientGenerator.mjs:2422`, Q2506) —
/// `openThemePickerForWorkspace(workspace, anchor, event)`:
/// `this.#editingWorkspaceId = workspace.uuid;
/// this.onWorkspaceChange(workspace);
/// this.panel.removeAttribute("hidepopovertail");
/// PanelMultiView.openPopup(this.panel, anchor, { position:
/// "bottomleft topleft", triggerEvent: event });`. Probe pins
/// (/tmp/opencode/b094_probe.js P1–P8): the state write takes the uuid
/// VERBATIM (P1 "w-1"; P7 empty uuid NOT filtered — Some(""); P8: a JS
/// null uuid assigns null verbatim — the Rust `Workspace.uuid: String`
/// (spaces/mod.rs:104) cannot represent null, the ambient contract keeps
/// uuid a string, so the write is always `Some`); the call ORDER is
/// state → change → removeAttribute → openPopup (P5); the change seam
/// receives the same workspace (P2); the attribute name "hidepopovertail"
/// and the popup position "bottomleft topleft" pass through the seam
/// ARGS verbatim (P3/P4 — the K_PANEL_OPEN_DELAY_MS literal-arg precedent).
/// SEAMS (all B089 convention — opaque DOM handles captured caller-side):
/// `editing_workspace_id` ← the caller-owned `#editingWorkspaceId` field
/// (`&mut Option<String>` — the B092 pair; THIS function is its WRITER at
/// :2423, the getter `editing_workspace_id` its READER);
/// `on_workspace_change` ← `this.onWorkspaceChange` (Q2492 — queued
/// complex, s303: the seam boundary); `panel_remove_attribute` ←
/// `this.panel.removeAttribute` (the panel is caller-captured);
/// `open_popup` ← `PanelMultiView.openPopup` (the FFI — panel/anchor/
/// event are opaque caller-captured handles; the position literal is the
/// seam arg).
pub fn open_theme_picker_for_workspace(
    editing_workspace_id: &mut Option<String>,
    workspace: &Workspace,
    on_workspace_change: &dyn Fn(&Workspace),
    panel_remove_attribute: &dyn Fn(&str),
    open_popup: &dyn Fn(&str),
) {
    // JS: this.#editingWorkspaceId = workspace.uuid;
    *editing_workspace_id = Some(workspace.uuid.clone());
    // JS: this.onWorkspaceChange(workspace);
    on_workspace_change(workspace);
    // JS: this.panel.removeAttribute("hidepopovertail");
    panel_remove_attribute("hidepopovertail");
    // JS: PanelMultiView.openPopup(this.panel, anchor, {
    //       position: "bottomleft topleft", triggerEvent: event });
    open_popup("bottomleft topleft");
}
