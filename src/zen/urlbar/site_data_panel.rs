// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

//! Clean-room ports of the connected pair `#canCopyUrl` +
//! `#updateCopyUrlButton` (call-graph: :178 delegates to :430)
//! from `src/zen/urlbar/ZenSiteDataPanel.sys.mjs` — queue Q3064
//! (:430-436, size 7) + Q3051 (:176-183, size 8). Dedicated
//! module — the urlbar_close/target_for_drop precedent (ZenSiteDataPanel
//! had NO Rust host — grep zero; mocks untouched).
//!
//! B210 adds the boost-state trio (same module — the connected chain
//! `observe` :122 → `checkIfTabIsBoosted` :138 → `#getCurrentDomain`
//! :130, queue Q3047/Q3049/Q3048): the observer dispatch, the empty-
//! string-fallback domain read and the boosting-attribute updater.
//! `observe` is the TENTH carrier of the colliding canonical name —
//! NOT flat re-exported (the mod.rs NOTE); the other two names are new
//! and flat. The `#getCurrentDomain` helper is SHARED in the original
//! (:242/:727/:831 — the NS legs reuse the port).

/// Clean-room port: the copy-URL eligibility predicate
/// (`#canCopyUrl(uri)`, `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:430-436`,
/// Q3064 — size 7): the guard `if (!uri)` (:431-433) answers FALSE
/// WITHOUT reading the scheme; otherwise `uri.scheme.startsWith("http")`
/// (:435 — VERBATIM "http", PREFIX semantics). The host seam
/// extracts the URI facts (presence + scheme string); the nsIURI
/// object stays host-side. QUIRKS (recorded, not mirrored-away):
/// startsWith is PREFIX-not-word ("httpsfoo" is TRUE — probe N8)
/// and CASE-SENSITIVE ("HTTP://x" is FALSE — probe N9). Probe
/// b367_probe.js 17/17 (pins N1-N9).
#[must_use]
pub fn can_copy_url(uri_exists: bool, scheme: &str) -> bool {
    // JS :431-433 — if (!uri) { return false; } — the guard never
    // reads the scheme (probe N4).
    if !uri_exists {
        return false;
    }
    // JS :435 — return uri.scheme.startsWith("http"); — VERBATIM
    // "http", prefix semantics (probes N8/N9).
    scheme.starts_with("http")
}

/// Requested effects from original `#updateCopyUrlButton`; no DOM
/// is fabricated. The if/else (:178-182) answers EXACTLY ONE flag
/// (the attribute pair "disabled" VERBATIM :179/:181 — the
/// if/else exclusivity, probe U5); the element lookup
/// (getElementById "zen-copy-url-button" :177) stays host-side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyUrlButtonEffects {
    /// JS :179 — aElement.setAttribute("disabled", true).
    pub set_disabled: bool,
    /// JS :181 — aElement.removeAttribute("disabled").
    pub remove_disabled: bool,
}

/// Clean-room port: the copy-URL button updater
/// (`#updateCopyUrlButton(aLocation)`,
/// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:176-183`, Q3051 —
/// size 8): the delegation `if (!this.#canCopyUrl(aLocation))`
/// (:178 — the call-graph link to Q3064; the port mirrors the
/// chain by taking the SAME aLocation facts and delegating
/// internally) routes to setAttribute "disabled" (:179) OR
/// removeAttribute (:181) — EXACTLY ONE flag answers (the
/// if/else exclusivity — probe U5). The host seam extracts the
/// aLocation facts (presence + scheme); the element lookup
/// ("zen-copy-url-button" :177) stays host-side. Probe
/// b367_probe.js 17/17 (pins U1-U6, W1-W2).
#[must_use]
pub fn update_copy_url_button(uri_exists: bool, scheme: &str) -> CopyUrlButtonEffects {
    // JS :178 — if (!this.#canCopyUrl(aLocation)) { — the
    // delegation (the call-graph link to Q3064).
    if !can_copy_url(uri_exists, scheme) {
        // JS :179 — aElement.setAttribute("disabled", true);
        return CopyUrlButtonEffects {
            set_disabled: true,
            remove_disabled: false,
        };
    }
    // JS :181 — aElement.removeAttribute("disabled");
    CopyUrlButtonEffects {
        set_disabled: false,
        remove_disabled: true,
    }
}

/// Clean-room `observe(subject, topic)` — original
/// `ZenSiteDataPanel.sys.mjs:122-128` (Q3047 — B210). The observer
/// dispatch: `switch (topic)` with case «zen-boosts-update» VERBATIM
/// (the STRICT === equality — share_dialog/parent_ops precedents)
/// fires the check leg; the switch has NO default arm — an unknown
/// topic falls through to the end (silent no-op, the parent_ops
/// `_ => {}` precedent). `subject` is a DEAD PARAMETER — the JS body
/// never reads it (QUIRK — kept as `_subject`, JS-signature fidelity;
/// the B226 dead-param precedent via share_dialog.rs:231). The
/// cross-family topic differential: «zen-boosts-update» is ALSO the
/// Q0550 notify topic (boosts/parent_ops.rs:15) — the families own
/// their copies SEPARATELY (the ports never share; probe P1). NAME
/// COLLISION (recorded — the share_dialog/parent_ops NOTE precedents):
/// the canonical name `observe` is ALREADY carried by NINE zen ports
/// — this port is NOT flat-re-exported; the canonical path is
/// zen::urlbar::site_data_panel::observe (the test binary and the
/// audit attribution use exactly that path). Probe b210_probe.js P1.
pub fn observe(_subject: u64, topic: &str, check_leg: impl FnOnce()) {
    // JS: switch (topic) { case "zen-boosts-update": this.checkIfTabIsBoosted(); break; }
    // (the STRICT equality; NO default arm — the fall-through is the
    // if-without-else shape, probe P1.6).
    if topic == "zen-boosts-update" {
        // JS: this.checkIfTabIsBoosted(); (:125 — the Q3049 leg; the
        // host wires it — the facts ride the leg's closure).
        check_leg();
    }
}

/// Clean-room `#getCurrentDomain()` — original
/// `ZenSiteDataPanel.sys.mjs:130-136` (Q3048 — B210). The bare
/// `try { return this.window.gBrowser.currentURI.host } catch {
/// return ""; }` (:131-135 — the CATCH BINDING IS OMITTED, ES2019
/// optional catch binding; ANY exception answers the EMPTY STRING).
/// The host seam models the read as an Option domain: None = the
/// exception arm, Some(host) = the successful read (the value is a
/// string as-is — NO trimming, NO case folding, probe P2). A
/// legitimate empty host and the exception arm CONFLATE at the
/// return (both "" — the original does not distinguish; probe
/// P2.3). The helper is SHARED in the original (:242/:727/:831 —
/// the NS legs reuse the port). Probe b210_probe.js P2.
#[must_use]
pub fn get_current_domain(host_read: Option<&str>) -> String {
    // JS: try { return this.window.gBrowser.currentURI.host; } (:132)
    //     catch { return ""; } (:133-134)
    match host_read {
        Some(host) => host.to_string(),
        None => String::new(),
    }
}

/// Requested effects from original `checkIfTabIsBoosted`; no DOM is
/// fabricated (the B367 `CopyUrlButtonEffects` precedent). The
/// attribute pair «boosting» (:142/:144) — the if/else answers
/// EXACTLY ONE flag (the exclusivity, probe P3.11); the «true» on
/// :142 is a STRING literal (NOT a boolean — VERBATIM). The reflow
/// leg (:147-149 — `getBoundingClientRect()` discarded, the forced-
/// reflow side effect only; the :146 comment — «Force a reflow to
/// ensure the attribute change is applied before any potential
/// animation») answers the STRICT `state === "open"` comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoostStateUpdate {
    /// JS :142 — anchor.setAttribute("boosting", "true").
    pub set_boosting: bool,
    /// JS :144 — anchor.removeAttribute("boosting").
    pub remove_boosting: bool,
    /// JS :148 — anchor.getBoundingClientRect() (the :147 gate).
    pub reflow_forced: bool,
}

/// Clean-room `checkIfTabIsBoosted()` — original
/// `ZenSiteDataPanel.sys.mjs:138-150` (Q3049 — B210). The chain:
/// the internal delegation `const domain = this.#getCurrentDomain()`
/// (:139 — the port mirrors it by calling `get_current_domain`
/// internally, the B367 internal-delegation precedent); the external
/// `lazy.gZenBoostsManager.registeredBoostForDomain(domain)` (:140 —
/// the leg seam, the glance/manager_lifecycle observe precedent);
/// then the if/else attribute pair (:141-145 — EXACTLY ONE flag,
/// probe P3.1) and the gated reflow (:147-149 — strict «open»). The
/// EMPTY domain flows into the leg WITHOUT a guard (the exception
/// path answers "" and the lookup still runs — probe P3.4; QUIRK
/// recorded, not fixed). The anchor lookups stay host-side. Probe
/// b210_probe.js P3.
#[must_use]
pub fn check_if_tab_is_boosted(
    host_read: Option<&str>,
    boost_check: impl FnOnce(&str) -> bool,
    panel_state: &str,
) -> BoostStateUpdate {
    // JS :139 — const domain = this.#getCurrentDomain(); (the
    // internal delegation — the B367 mirror).
    let domain = get_current_domain(host_read);
    // JS :140 — const isBoosted =
    //     lazy.gZenBoostsManager.registeredBoostForDomain(domain);
    let is_boosted = boost_check(&domain);
    // JS :141-145 — if (isBoosted) { setAttribute } else { removeAttribute }
    // — the if/else exclusivity (EXACTLY ONE flag, probe P3.11).
    let (set_boosting, remove_boosting) = if is_boosted {
        (true, false)
    } else {
        (false, true)
    };
    // JS :147-149 — if (this.unifiedPanel.state === "open") {
    //     this.anchor.getBoundingClientRect();
    // } — the STRICT equality; the result discarded (:146 comment).
    let reflow_forced = panel_state == "open";
    BoostStateUpdate {
        set_boosting,
        remove_boosting,
        reflow_forced,
    }
}
