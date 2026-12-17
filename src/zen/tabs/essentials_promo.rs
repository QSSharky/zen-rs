// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room ports of the `ZenEssentialsPromo.mjs` units (batch
//! B166 opens the file's port home — queue Q2982 `updatePinnedHeight`
//! first; Q2983 `connectedCallback`, Q2984 `remove` and Q2985
//! `createZenEssentialsPromo` follow in later windows).

/// Clean-room port: pinned-height update (`updatePinnedHeight`,
/// `src/zen/tabs/ZenEssentialsPromo.mjs:9-11`, Q2982). ZERO-ARG
/// pure delegation: the function body is the single call
/// `gZenWorkspaces.updateTabsContainers()` — the port forwards
/// NOTHING to the seam (the JS call is argument-less; probe U2) and
/// the seam's (absent) answer is dropped (the function returns
/// undefined). The `gZenWorkspaces` global is host state — the
/// delegation travels as the injected handle (the
/// `is_tab_group_label` delegation precedent, B164). Probe
/// b166_probe.js U1–U3, P-U.
pub fn update_pinned_height(update_tabs_containers: impl FnOnce()) {
    // JS: gZenWorkspaces.updateTabsContainers();
    // (the seam name follows the `tabs_toolbar.rs` recorded-seam
    // precedent — the same call site family.)
    update_tabs_containers();
}

// --- Q2983: connectedCallback (ZenEssentialsPromo.mjs:22) ---

/// Clean-room port: the custom-element connection callback
/// (`connectedCallback`, `src/zen/tabs/ZenEssentialsPromo.mjs:22-30`,
/// Q2983). The DOUBLE guard first: `this.delayConnectedCallback() ||
/// this.#hasConnected` → EARLY return (the `||` short-circuit: the
/// delay answer alone suffices; the private field alone suffices —
/// probe K1/K2/K6). The full path: the `this.constructor.fragment`
/// read (the static member — host state, read at call time) →
/// `appendChild` → the VERBATIM `classList.add("zen-drop-target")`
/// (the `movingtab` literal-pin precedent; the Q1140 literal family)
/// → the `#hasConnected = true` assignment. The port RETURNS the
/// post-call value of the `#hasConnected` private field (the guard
/// path returns the input UNCHANGED — observable-through-absence:
/// the effects simply never happen; the full path returns TRUE —
/// the host stores the result back; the private field is class
/// state, the return models the mutation). The bare name follows
/// the established precedent (the three existing `connected_callback`
/// functions in spaces/folders — module-qualified; the queue's
/// canonical-name-collision note resolves citation-driven via the
/// import path). Probe b167_probe.js K1–K6, P-K.
#[must_use]
pub fn connected_callback(
    element: u64,
    has_connected: bool,
    delay_connected_callback: impl FnOnce(u64) -> bool,
    get_constructor_fragment: impl FnOnce(u64) -> u64,
    append_child: impl FnOnce(u64, u64),
    class_list_add: impl FnOnce(u64, &str),
) -> bool {
    // JS: if (this.delayConnectedCallback() || this.#hasConnected) {
    //       return;
    //     }
    // (the guard path leaves the field UNCHANGED — the returned
    // value IS the input.)
    if delay_connected_callback(element) || has_connected {
        return has_connected;
    }
    // JS: this.appendChild(this.constructor.fragment);
    // (the fragment read happens as the append argument — the
    // read precedes the append.)
    let fragment = get_constructor_fragment(element);
    append_child(element, fragment);
    // JS: this.classList.add("zen-drop-target");
    // (the VERBATIM port-owned literal.)
    class_list_add(element, "zen-drop-target");
    // JS: this.#hasConnected = true;
    true
}

// --- Q2984: remove (ZenEssentialsPromo.mjs:32) ---

/// Clean-room port: the element removal (`remove`,
/// `src/zen/tabs/ZenEssentialsPromo.mjs:32-39`, Q2984). The
/// `this.parentElement` read → the TRUTHY guard: the present
/// parent takes the `delete section.essentialsPromo` (the delete
/// receives the SECTION — the parent handle — never the element);
/// the ABSENT parent (null) skips ONLY the delete. Then the
/// UNCONDITIONAL tail: `super.remove()` (the base-class hop — the
/// host seam; the base element is not vendored — recorded) and
/// `updatePinnedHeight()` — FAMILY COMPOSE: the Q2982 port of this
/// very module runs DIRECTLY (the `styleCleanup` direct-compose
/// precedent, B162). The bare name follows the faithful
/// normalization (the queue's canonical-name-collision note
/// resolves citation-driven; no free `remove` exists in the crate
/// yet — the method at `sync/model.rs` is not a glob export).
/// Probe b167_probe.js R1–R4, P-R.
pub fn remove(
    element: u64,
    get_parent_element: impl FnOnce(u64) -> Option<u64>,
    delete_essentials_promo: impl FnOnce(u64),
    super_remove: impl FnOnce(u64),
    update_tabs_containers: impl FnOnce(),
) {
    // JS: const section = this.parentElement;
    //     if (section) {
    //       delete section.essentialsPromo;
    //     }
    if let Some(section) = get_parent_element(element) {
        delete_essentials_promo(section);
    }
    // JS: super.remove();
    super_remove(element);
    // JS: updatePinnedHeight();
    // (the FAMILY COMPOSE — the Q2982 delegation port above.)
    update_pinned_height(update_tabs_containers);
}

// --- Q2985: createZenEssentialsPromo (ZenEssentialsPromo.mjs:50) ---

/// The outcome of the promo creation — the JS MIXED return
/// `{"created"|"shown"|false}` (the JSDoc contract at `:44-48`;
/// NOTE the doc/comment mismatch quirk: the JSDoc `@returns`
/// mentions «exists» while the CODE returns «shown» — recorded,
/// not fixed; the enum variants pin the CODE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromoCreateOutcome {
    /// The «shown» string — the section is absent OR the promo
    /// already exists (the two-guard first return).
    Shown,
    /// The JS `false` value — the section is not empty (the
    /// third guard; the boolean return, NOT a string).
    False,
    /// The «created» string — the promo was created and appended.
    Created,
}

/// Clean-room port: the promo creation factory
/// (`createZenEssentialsPromo`,
/// `src/zen/tabs/ZenEssentialsPromo.mjs:50-68`, Q2985). The
/// default parameter `container = undefined` → `Option<u64>`: the
/// ABSENT container reads `getCurrentSpaceContainerId()` (probe
/// E1); the PRESENT one skips the read entirely (probe E2). The
/// section fetch → the SHORT-CIRCUIT guard `!section ||
/// section.essentialsPromo` → «shown» (the absent section NEVER
/// reads `essentialsPromo` — the `||` order pin, probe E3); the
/// children guard `section.children.length` truthiness → the JS
/// `false` (probe E5 — the boolean, NOT «shown»). The created path:
/// `createXULElement(TAG_NAME)` — the TAG_NAME module const `:5` =
/// «zen-essentials-promo» port-owned VERBATIM (probe E7) →
/// `appendChild` → `section.essentialsPromo = element` → the `void
/// section.offsetHeight` FORCED-REFLOW bare read (the value
/// DISCARDED — the `flushCollapsedRelayout` offsetHeight-seam
/// precedent, B162; probe E9) → `updatePinnedHeight()` FAMILY
/// COMPOSE (the Q2982 port — ZERO fires on every guard path,
/// probe E10) → «created». Probe b167_probe.js E1–E10, P-E.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn create_zen_essentials_promo(
    container: Option<u64>,
    get_current_space_container_id: impl FnOnce() -> u64,
    get_essentials_section: impl FnOnce(u64) -> Option<u64>,
    get_essentials_promo: impl FnOnce(u64) -> Option<u64>,
    get_children_length: impl FnOnce(u64) -> u64,
    create_xule_element: impl FnOnce(&str) -> u64,
    append_child: impl FnOnce(u64, u64),
    set_essentials_promo: impl FnOnce(u64, u64),
    read_offset_height: impl FnOnce(u64) -> u64,
    update_tabs_containers: impl FnOnce(),
) -> PromoCreateOutcome {
    // JS: if (container === undefined) {
    //       container = gZenWorkspaces.getCurrentSpaceContainerId();
    //     }
    // (the default-parameter destructuring — Option models the
    // absent argument; the read fires ONLY on the absent path.)
    let container = match container {
        Some(c) => c,
        None => get_current_space_container_id(),
    };
    // JS: const section = gZenWorkspaces.getEssentialsSection(container);
    //     if (!section || section.essentialsPromo) {
    //       return "shown";
    //     }
    // (the SHORT-CIRCUIT: the absent section never reaches the
    // `essentialsPromo` read.)
    let section = match get_essentials_section(container) {
        Some(s) => s,
        None => return PromoCreateOutcome::Shown,
    };
    if get_essentials_promo(section).is_some() {
        return PromoCreateOutcome::Shown;
    }
    // JS: if (section.children.length) {
    //       return false;
    //     }
    // (the truthiness: ZERO continues, ANY positive length returns
    // the JS `false` — the enum's False variant.)
    if get_children_length(section) != 0 {
        return PromoCreateOutcome::False;
    }
    // JS: const element = document.createXULElement(TAG_NAME);
    // (TAG_NAME = "zen-essentials-promo" — the module const :5,
    // the port-owned VERBATIM literal.)
    let element = create_xule_element("zen-essentials-promo");
    // JS: section.appendChild(element);
    //     section.essentialsPromo = element;
    append_child(section, element);
    set_essentials_promo(section, element);
    // JS: void section.offsetHeight;
    // (the FORCED-REFLOW bare read — the value DISCARDED; the
    // B162 offsetHeight-seam precedent; the comment at :59 «Trigger
    // re-calculation of pinned height to avoid any flickering».)
    read_offset_height(section);
    // JS: updatePinnedHeight();
    // (the FAMILY COMPOSE — the Q2982 delegation port above.)
    update_pinned_height(update_tabs_containers);
    // JS: return "created";
    PromoCreateOutcome::Created
}
