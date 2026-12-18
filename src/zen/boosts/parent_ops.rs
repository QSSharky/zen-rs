// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of `src/zen/boosts/actors/ZenBoostsParent.sys.mjs`
//! (the chrome-side actor of the boosts family — the PARENT twin of
//! `child_ops.rs`). Leading-`#` private-method convention DROPPED
//! (B171): `#setZapBarVisible` → `set_zap_bar_visible`.

/// Observer topic `zen-boosts-update` (VERBATIM literal,
/// `ZenBoostsParent.sys.mjs:15` — the OBSERVERS static array entry;
/// the observe switch case :90 carries the SAME string).
const ZEN_BOOTS_UPDATE_TOPIC: &str = "zen-boosts-update";

/// Observer topic `zen-boosts-disable-zap` (VERBATIM literal,
/// `ZenBoostsParent.sys.mjs:16` — OBSERVERS entry; case label :93).
const ZEN_BOOTS_DISABLE_ZAP_TOPIC: &str = "zen-boosts-disable-zap";

/// Observer topic `zen-boosts-disable-picker` (VERBATIM literal,
/// `ZenBoostsParent.sys.mjs:17` — OBSERVERS entry; case label :96).
const ZEN_BOOTS_DISABLE_PICKER_TOPIC: &str = "zen-boosts-disable-picker";

/// The OBSERVERS static array (VERBATIM, `ZenBoostsParent.sys.mjs:14-18`
/// — three topics in DECLARATION order: update, disable-zap,
/// disable-picker). The constructor (:38) ADDS them and `didDestroy`
/// (:47) REMOVES them — both loops ride this constant.
const PARENT_OBSERVERS: [&str; 3] = [
    ZEN_BOOTS_UPDATE_TOPIC,
    ZEN_BOOTS_DISABLE_ZAP_TOPIC,
    ZEN_BOOTS_DISABLE_PICKER_TOPIC,
];

/// Fixed actor-message name `ZenBoost:BoostDataUpdated` (VERBATIM
/// literal, `ZenBoostsParent.sys.mjs:91` — the observe case body for
/// `zen-boosts-update`).
const BOOST_DATA_UPDATED_MESSAGE: &str = "ZenBoost:BoostDataUpdated";

/// Fixed actor-message name `ZenBoost:DisableZapMode` (VERBATIM
/// literal, `ZenBoostsParent.sys.mjs:94` — the observe case body for
/// `zen-boosts-disable-zap`).
const DISABLE_ZAP_MODE_MESSAGE: &str = "ZenBoost:DisableZapMode";

/// Fixed actor-message name `ZenBoost:DisablePickerMode` (VERBATIM
/// literal, `ZenBoostsParent.sys.mjs:97` — the observe case body for
/// `zen-boosts-disable-picker`).
const DISABLE_PICKER_MODE_MESSAGE: &str = "ZenBoost:DisablePickerMode";

/// The custom element tag `zen-zap-bar` (VERBATIM literal,
/// `ZenBoostsParent.sys.mjs:74` — the createElement argument of the
/// zap-bar show path).
const ZEN_ZAP_BAR_TAG: &str = "zen-zap-bar";

/// The insert position `afterend` (VERBATIM literal,
/// `ZenBoostsParent.sys.mjs:77` — the insertAdjacentElement argument).
const ZAP_BAR_INSERT_POSITION: &str = "afterend";

// --- Q0692: didDestroy (ZenBoostsParent.sys.mjs:46) ---

/// Clean-room `didDestroy()`
/// (`src/zen/boosts/actors/ZenBoostsParent.sys.mjs:46-51`, Q0692 —
/// size 6): the actor teardown — the OBSERVERS removal loop (EVERY
/// topic gets EXACTLY ONE `removeObserver` dispatch, in declaration
/// order; the loop STATEMENT :47 is Q0693's own row — INLINED here
/// per the Q0454/Q0660 lambda-tail precedent, recorded in the SKIP
/// registry) + the `#setZapBarVisible(false)` dispatch (the FALSE
/// literal :50 is port-owned). The bound `_observe` callback identity
/// is HOST-SIDE (it rides `observe_handle`). QUIRKS (probe
/// b304_probe.js U1a-U1e): (1) NO guards — the teardown ALWAYS fires
/// all three remove legs (U1a); (2) the leg order is the OBSERVERS
/// declaration order (U1b); (3) the dispatch argument is STRICTLY
/// `false` (U1c); (4) the handle rides VERBATIM into every remove
/// leg (U1d); (5) the form is repeatable — a second call fires
/// another four legs (U1e — no once-guard); (6) the dispatch
/// carries the boolean through the seam (the B302 payload-carry
/// precedent — the literal belongs to the port). NOTE: this name
/// COLLIDES with `child_ops::did_destroy` (the child twin, Q0662) —
/// the flat re-export is SKIPPED (B290/B121/B172/B273 chain); the
/// canonical path is `zen::boosts::parent_ops::did_destroy`.
pub fn did_destroy(
    observe_handle: u64,
    remove_observer: impl Fn(u64, &str),
    set_zap_bar_visible_dispatch: impl FnOnce(bool),
) {
    // JS: ZenBoostsParent.OBSERVERS.forEach(observe => {
    //         Services.obs.removeObserver(this._observe, observe);
    //     });
    for observe in PARENT_OBSERVERS {
        remove_observer(observe_handle, observe);
    }
    // JS: this.#setZapBarVisible(false);
    set_zap_bar_visible_dispatch(false);
}

// --- Q0694: setZapBarVisible (ZenBoostsParent.sys.mjs:58) ---

/// Clean-room `#setZapBarVisible(visible)`
/// (`src/zen/boosts/actors/ZenBoostsParent.sys.mjs:58-79`, Q0694 —
/// size 22): the zap-bar show/remove state machine. The `#zapBar`
/// field is HOST-SIDE state (it rides `zap_bar: Option<u64>`); its
/// writes (`= null` / `= bar`) are host-side — the port signals the
/// taken path through the legs. The `browsingContext?.top.
/// embedderElement` chain is HOST-EXTRACT (`browser: Option<u64>` —
/// the `?.` semantics: a null context yields None). QUIRKS (probe
/// b304_probe.js U2a-U2i): (1) the HIDE path (`!visible`) removes
/// ONLY WHEN a bar is present (`?.` — U2a) and writes null ALWAYS
/// (host-side); (2) the SHOW path with a bar ALREADY present is a
/// NO-OP (guard 2 — U2c); (3) the guard `!browser ||
/// browsingContext.parent` SHORT-CIRCUITS — a null browser returns
/// BEFORE the parent is consulted (U2d — the host passes
/// `parent_present` eagerly; the port consults it only when the
/// browser is Some — no observable difference, recorded); (4) the
/// full show path fires EXACTLY FOUR legs in order: create
/// («zen-zap-bar» — U2g), assign browser (:75), assign actor (:76),
/// insert («afterend» — U2g) — U2f; (5) the assignment order is
/// browser BEFORE actor (U2h); (6) the insert seam receives the
/// BROWSER handle as receiver (the `parentNode` read resolves
/// host-side inside the seam closure — U2i); (7) the actor handle
/// rides as an argument (`bar.actor = this` — the host identity);
/// (8) NO return value — the `#zapBar` write target is a host field
/// and the legs expose the path exactly (the written-state return
/// convention B251/B287 applies where the port OWNS the written
/// value; recorded in FINDINGS).
#[allow(clippy::too_many_arguments)]
pub fn set_zap_bar_visible(
    visible: bool,
    zap_bar: Option<u64>,
    browser: Option<u64>,
    parent_present: bool,
    actor_handle: u64,
    remove_zap_bar: impl FnOnce(u64),
    create_element: impl FnOnce(&str) -> u64,
    assign_browser: impl FnOnce(u64, u64),
    assign_actor: impl FnOnce(u64, u64),
    insert_adjacent_element: impl FnOnce(u64, &str, u64),
) {
    // JS: if (!visible) { this.#zapBar?.remove(); this.#zapBar = null; return; }
    if !visible {
        if let Some(bar) = zap_bar {
            remove_zap_bar(bar);
        }
        // JS: this.#zapBar = null; — the host-side state write.
        return;
    }
    // JS: if (this.#zapBar) { return; }
    if zap_bar.is_some() {
        return;
    }
    // JS: if (!browser || browsingContext.parent) { return; } — the
    //     short-circuit order: the parent is consulted ONLY when the
    //     browser is truthy.
    if browser.is_none() || parent_present {
        return;
    }
    let browser = browser.expect("presence ensured by the guard above");
    // JS: const bar = browser.ownerDocument.createElement("zen-zap-bar");
    let bar = create_element(ZEN_ZAP_BAR_TAG);
    // JS: bar.browser = browser;
    assign_browser(bar, browser);
    // JS: bar.actor = this;
    assign_actor(bar, actor_handle);
    // JS: browser.parentNode.insertAdjacentElement("afterend", bar);
    insert_adjacent_element(browser, ZAP_BAR_INSERT_POSITION, bar);
    // JS: this.#zapBar = bar; — the host-side state write.
}

// --- Q0695: observe (ZenBoostsParent.sys.mjs:88) ---

/// Clean-room `observe(subject, topic)`
/// (`src/zen/boosts/actors/ZenBoostsParent.sys.mjs:88-100`, Q0695 —
/// size 13): the observer callback — the switch over the three OBSERVERS
/// topics dispatching `sendAsyncMessage` with the mapped chrome
/// message name. QUIRKS (probe b304_probe.js U3abc/U3d/U3e/U3f):
/// (1) the three mappings are EXACT (topic → message: update →
/// BoostDataUpdated, disable-zap → DisableZapMode, disable-picker →
/// DisablePickerMode — U3a/U3b/U3c); (2) exactly ONE leg per known
/// topic; (3) the switch has NO default — an unknown topic is a
/// NO-OP (U3d); (4) the `subject` parameter is DEAD in the JS body
/// — carried as `_subject` per the B226 signature-fidelity precedent
/// (share_dialog.rs:231 / editor_ops.rs:2263 sibling observe ports —
/// U3e); (5) the message names ride VERBATIM (U3f); (6) NO return
/// (undefined). NOTE: the name COLLIDES with the sibling observe
/// ports (share_dialog / editor_ops) — the flat re-export is
/// SKIPPED; the canonical path is `zen::boosts::parent_ops::observe`.
pub fn observe(_subject: u64, topic: &str, send_async_message: impl Fn(&str)) {
    // JS: switch (topic) { ... } — NO default arm: the unknown topic
    //     falls through to the end (no-op).
    match topic {
        // JS: case "zen-boosts-update": this.sendAsyncMessage("ZenBoost:BoostDataUpdated");
        ZEN_BOOTS_UPDATE_TOPIC => send_async_message(BOOST_DATA_UPDATED_MESSAGE),
        // JS: case "zen-boosts-disable-zap": this.sendAsyncMessage("ZenBoost:DisableZapMode");
        ZEN_BOOTS_DISABLE_ZAP_TOPIC => send_async_message(DISABLE_ZAP_MODE_MESSAGE),
        // JS: case "zen-boosts-disable-picker": this.sendAsyncMessage("ZenBoost:DisablePickerMode");
        ZEN_BOOTS_DISABLE_PICKER_TOPIC => send_async_message(DISABLE_PICKER_MODE_MESSAGE),
        _ => {}
    }
}
