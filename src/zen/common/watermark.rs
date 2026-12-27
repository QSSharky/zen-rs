// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` watermark-gate units (B249 + B250 + B251).
//!
//! Observed host: `src/zen/common/modules/ZenStartup.mjs` — the
//! private getter `get #shouldUseWatermark()` (`:35-41`): the
//! watermark decision conjunction — one pref read + TWO host-state
//! reads. The leading-`#` private marker DROPS in the Rust name
//! (the B171 / Q2757 precedent). The two host states
//! (`gZenWorkspaces.shouldHaveWorkspaces`,
//! `gZenVerticalTabsManager.hidesTabsToolbar`) ride through as
//! PRECOMPUTED bool carriers — the glance carrier-note precedent
//! (manager_accessors.rs:20-25: host values injected, never
//! fabricated). CROSS-REF: the call sites `:146`
//! (`if (!this.#shouldUseWatermark)`) and `:159`
//! (`if (this.#shouldUseWatermark)`) gate the watermark flow —
//! openWatermark (Q0771) and closeWatermark (Q0772) port BELOW
//! (B250 + B251). The gate unit needs no DOM; the open unit
//! rides THREE documented DOM seams (attribute removal / element
//! query / opacity write); the close unit rides SIX (attribute
//! removal / animation + promise continuation / element query /
//! property removal / rAF / event dispatch) — no FFI beyond
//! them, no panic.

/// Clean-room port: the watermark decision gate
/// (`#shouldUseWatermark()`,
/// `src/zen/common/modules/ZenStartup.mjs:35-41`, Q0766 — size 7;
/// private getter → free-fn convention — the routing_predicates.rs
/// predicate-home precedent): JS :36-40 — the single return
/// conjunction of THREE operands: the pref read
/// `getBoolPref("zen.watermark.enabled", false)` (:37 — the
/// literal pair port-owned VERBATIM),
/// `gZenWorkspaces.shouldHaveWorkspaces` (:38 — read as-is), and
/// `!gZenVerticalTabsManager.hidesTabsToolbar` (:39 — the ONLY
/// negated operand). The pref seam is the ESTABLISHED two-argument
/// bool shape `impl FnOnce(&str, bool) -> bool` (little_window/
/// chrome.rs:382 + host/pref_facts.rs:23). Quirk (recorded, NOT
/// fixed): JS `&&` short-circuits the TWO host reads when the pref
/// is false; the port takes both carriers as values — the host-side
/// read elision is unobservable in the carrier model (the glance
/// carrier-note precedent). Probe b249_probe.js P1.1-P1.7 (9th
/// consecutive first-run pure ASCII).
#[must_use]
pub fn should_use_watermark(
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    should_have_workspaces: bool,
    hides_tabs_toolbar: bool,
) -> bool {
    // JS :37 — Services.prefs.getBoolPref("zen.watermark.enabled", false).
    // JS :38 — gZenWorkspaces.shouldHaveWorkspaces.
    // JS :39 — !gZenVerticalTabsManager.hidesTabsToolbar (the ONLY
    // negated operand).
    get_bool_pref("zen.watermark.enabled", false) && should_have_workspaces && !hides_tabs_toolbar
}

/// The VERBATIM ignore list (JS :15 —
/// `#watermarkIgnoreElements = ["zen-toast-container",
/// "zen-browser-background"]`; read-only in the original — the
/// ONLY other uses :151/:160 are reads; the private-`#` field
/// becomes a module const, the B171 marker-drop convention).
const WATERMARK_IGNORE_ELEMENTS: [&str; 2] = ["zen-toast-container", "zen-browser-background"];

/// Clean-room port: the watermark open pass (`openWatermark()`,
/// `src/zen/common/modules/ZenStartup.mjs:145-155`, Q0771 — size
/// 11, DOM leg; plain public method → free-fn convention — B171):
/// the gate carrier `should_use_watermark` is PRECOMPUTED (the JS
/// getter read at :146 is UNCONDITIONAL — no short-circuit
/// laziness to diverge from; the chrome.rs `default_item_present`
/// precedent — B240). FALSE branch (:146-149): the VERBATIM
/// attribute "zen-before-loaded" rides the seam port-owned (the
/// chrome.rs `remove_l10n_attribute` precedent :660/:681) and the
/// pass RETURNS EARLY. TRUE branch (:150-154): the selector is
/// composed PORT-SIDE from the VERBATIM literals — the ignore
/// list with the "#" per-id prefix and the ", " separator,
/// wrapped in `#browser > *:not(` ... `), #urlbar` — then each
/// matched element (u64 handle — the welcome_ops.rs
/// `get_children` precedent :99) receives the VERBATIM opacity
/// value 0 through the seam (the style-value-rides-seam shape —
/// welcome_ops.rs:102 `set_style_display`; the repo opacity
/// convention is f64 — download_animation.rs:204). Quirk
/// (recorded, NOT fixed): the JS `for...of` iterates the LIVE
/// NodeList while the port iterates the SNAPSHOT the seam
/// returns — the write pass touches no element's membership, so
/// the divergence is unobservable. Probe b250_probe.js
/// P1.1-P1.7 (10th consecutive first-run pure ASCII).
pub fn open_watermark(
    should_use_watermark: bool,
    remove_attribute: impl FnOnce(&'static str),
    query_elements: impl FnOnce(&str) -> Vec<u64>,
    mut set_element_opacity: impl FnMut(u64, f64),
) {
    // JS :146-149 — if (!this.#shouldUseWatermark) {
    //     document.documentElement.removeAttribute("zen-before-loaded");
    //     return;
    // }
    if !should_use_watermark {
        remove_attribute("zen-before-loaded");
        return;
    }
    // JS :150-152 — the selector template
    // `#browser > *:not(${ids.map(id => "#" + id).join(", ")}), #urlbar`
    // composed from the VERBATIM ignore list (:15).
    let ignored = WATERMARK_IGNORE_ELEMENTS
        .iter()
        .map(|id| format!("#{}", id))
        .collect::<Vec<String>>()
        .join(", ");
    let selector = format!("#browser > *:not({}), #urlbar", ignored);
    // JS :150-154 — for (let elem of document.querySelectorAll(sel))
    //     elem.style.opacity = 0;
    for elem in query_elements(&selector) {
        set_element_opacity(elem, 0.0);
    }
}

/// Clean-room port: the watermark close pass (`closeWatermark()`,
/// `src/zen/common/modules/ZenStartup.mjs:157-186`, Q0772 — size
/// 30, DOM leg; plain public method → free-fn convention — B171;
/// the body has NO switch/match — the GOAL section 3 per-branch
/// rule names switch/match branches ONLY, so the floor-7 set
/// stands alone). THREE beats in source order. (1) :158 the
/// VERBATIM attribute "zen-before-loaded" rides the remove seam
/// UNCONDITIONALLY — BEFORE the gate (the asymmetry vs
/// openWatermark's false-branch-only removal — recorded, NOT
/// fixed). (2) :159-182 WHEN the precomputed gate carrier holds:
/// the selector is composed PORT-SIDE from the VERBATIM ignore
/// list (the "#" per-id prefix + ", " join — the open_watermark
/// shape) wrapped in `#browser > *:not(` ... `), #urlbar,
/// #tabbrowser-tabbox > *` (the suffix DIFFERS from
/// openWatermark's), then the animation seam receives the
/// VERBATIM opacity pair (0.0, 1.0 — JS :169 [0, 1]; the f64
/// convention download_animation.rs:204) and duration 0.1 (JS
/// :172) PLUS the BOXED .then continuation (the space_element.rs
/// hide_scroll_to_tab :1229-1288 animate_then precedent — the
/// host-side promise resolution runs it): the cleanup loop (JS
/// :176-180) queries the CLEANUP selector (VERBATIM, NO :not()
/// wrapper — JS :177) and removes the VERBATIM "opacity" property
/// per element. (3) :183-185 OUTSIDE the gate: the rAF seam
/// receives the BOXED frame callback (the folders_ops.rs :87
/// request_animation_frame precedent — the host-side frame timing
/// runs it) dispatching the VERBATIM "resize" event (JS :184).
/// SIX seams; query_elements / remove_property / dispatch_event
/// ride + 'static (the boxed continuations capture them — the
/// B134/B132 boxing precedents). Quirk (recorded, NOT fixed): the
/// promise and rAF timings are HOST-side — the port only QUEUES
/// both boxed callbacks; the cleanup loop's LIVE-vs-snapshot
/// NodeList divergence is the open_watermark unobservable class.
/// Probe b251_probe.js P1.1-P1.7 (11th consecutive first-run
/// pure ASCII).
#[allow(clippy::too_many_arguments)] // 7 params — B125 precedent
pub fn close_watermark(
    should_use_watermark: bool,
    remove_attribute: impl FnOnce(&'static str),
    animate_then: impl FnOnce(&str, (f64, f64), f64, Box<dyn FnOnce() + 'static>),
    query_elements: impl FnOnce(&str) -> Vec<u64> + 'static,
    mut remove_property: impl FnMut(u64, &'static str) + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce() + 'static>),
    dispatch_event: impl FnOnce(&'static str) + 'static,
) {
    // JS :158 — document.documentElement.removeAttribute("zen-before-loaded");
    // UNCONDITIONAL (BEFORE the gate — the asymmetry vs openWatermark).
    remove_attribute("zen-before-loaded");
    // JS :159-182 — if (this.#shouldUseWatermark) { ... }
    if should_use_watermark {
        // JS :160-167 — the selector template
        // "#browser > *:not(" + ids.map(id => "#" + id).join(", ") +
        // "), #urlbar, #tabbrowser-tabbox > *" composed from the
        // VERBATIM ignore list (:15).
        let ignored = WATERMARK_IGNORE_ELEMENTS
            .iter()
            .map(|id| format!("#{}", id))
            .collect::<Vec<String>>()
            .join(", ");
        let selector = format!(
            "#browser > *:not({}), #urlbar, #tabbrowser-tabbox > *",
            ignored
        );
        // JS :163-174 + .then (:175-181) — the animation with the
        // BOXED cleanup continuation (host-side promise resolution).
        animate_then(
            &selector,
            (0.0, 1.0),
            0.1,
            Box::new(move || {
                // JS :176-178 — for (let elem of
                //     document.querySelectorAll(
                //         "#browser > *, #urlbar, #tabbrowser-tabbox > *"))
                let elements = query_elements("#browser > *, #urlbar, #tabbrowser-tabbox > *");
                // JS :179 — elem.style.removeProperty("opacity");
                for elem in elements {
                    remove_property(elem, "opacity");
                }
            }),
        );
    }
    // JS :183-185 — OUTSIDE the gate:
    //     window.requestAnimationFrame(() => {
    //         window.dispatchEvent(new window.Event("resize"));
    //     }); — the rAF callback is BOXED (host-side frame timing).
    request_animation_frame(Box::new(move || {
        // JS :184 — window.dispatchEvent(new window.Event("resize"));
        dispatch_event("resize");
    }));
}
