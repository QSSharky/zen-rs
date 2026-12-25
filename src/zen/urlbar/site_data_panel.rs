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
//!
//! B211 adds the panel-init pair (same module — the constructor
//! halves `#initUnifiedPanel` :226 and `#initExtensionsPanel` :214,
//! queue Q3055/Q3054; stored into `this.unifiedPanel`/`this.extensionsPanel`
//! at :29/:41): the leg-totalety unified half and the crash-blocked
//! reachability chain of the extensions half (the optional chaining
//! defers the setAttribute crash — recorded, not fixed).
//!
//! B212 adds the list-reset pair (same module — `#updateSiteBoost`
//! :283 and `#resetSiteOptionsList` :438, queue Q3059/Q3065): both
//! helpers clear lists through the innerHTML-assignment idiom; the
//! boost list is cleared TWICE in the preparePanel flow (:233/:234 —
//! recorded, not fixed). The delegate leg of `#updateSiteBoost`
//! rides to `#setSiteBoost` (Q3057 — NS, the leg-seam precedent).
//!
//! B213 adds the dispatch pair (same module — `#getPermissionStateLabelId`
//! :621 and `handleEvent` :895, queue Q3071/Q3078): the permission
//! label switch (the shared BLOCK/AUTOPLAY_BLOCKED_ALL branch) and the
//! event dispatcher (NO default arm — the B210 observe precedent).
//! `handle_event` is the NEXT carrier of the colliding canonical name —
//! NOT flat re-exported (the mod.rs NOTE; the B148 folders precedent);
//! `get_permission_state_label_id` is new and flat.
//!
//! B214 adds the state-judgment pair (same module — `#setAddonsOverflow`
//! :360 and `get #currentPageIsBookmarked` :369, queue Q3061/Q3062):
//! both read DOM state and render a judgment — the exclusive overflow
//! flag (the strict-420 threshold) and the optional-chaining undefined
//! domain (None is NOT the same as Some(false)).
//!
//! B215 adds the orchestration pair (same module — `#openGetAddons`
//! :707 and `#preparePanel` :232, queue Q3073/Q3056): both are pure
//! call-order functions — the two-leg sequencer (format-then-open,
//! the pref string and the boolean VERBATIM) and the six-leg panel
//! orchestrator (the dispatch pair's popupshowing case delegates
//! here — B213 handle_event :905).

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

/// Clean-room `#initUnifiedPanel()` — original
/// `ZenSiteDataPanel.sys.mjs:226-230` (Q3055 — B211). The panel-init
/// pair half: the host looks up the element
/// (getElementById «zen-unified-site-data-panel» VERBATIM :227) and
/// rides the handle as u64; the port calls the initializePanel leg
/// and RETURNS the same handle (:229 — the constructor stores it
/// into `this.unifiedPanel` at :29). QUIRK: NO null guard — the
/// original calls `initializePanel(panel)` even when the lookup
/// missed (the crash is deferred host-side); the port carries the
/// TOTALETY — the leg fires for ANY handle, 0 included (probe U3).
/// The glance/manager_lifecycle leg precedent (FnOnce seam). Probe
/// b211_probe.js P1.
pub fn init_unified_panel(panel_handle: u64, initialize_panel: impl FnOnce(u64)) -> u64 {
    // JS :227 — const panel = this.document.getElementById(
    //     "zen-unified-site-data-panel"); — the host-side lookup.
    // JS :228 — this.window.gUnifiedExtensions.initializePanel(panel);
    // (the NO-null-guard call — the leg fires unconditionally).
    initialize_panel(panel_handle);
    // JS :229 — return panel;
    panel_handle
}

/// Requested effects + reachability from original
/// `#initExtensionsPanel`; no DOM is fabricated (the B367
/// `CopyUrlButtonEffects` precedent). The attribute pair rides the
/// REACHABILITY chain (the optional chaining does NOT protect — it
/// defers the crash to setAttribute; a throw blocks the later steps
/// and the return): `id_set` needs panel+view; `main_view_id_set`
/// needs panel+view+multiview; `panel_returned` needs BOTH
/// setAttribute calls to have succeeded. The view VALUE
/// («original-unified-extensions-view» :31 — the constructor field,
/// VERBATIM) rides host-side — the effects do NOT depend on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtensionsPanelInitUpdate {
    /// JS :218 — extensionsView.setAttribute("id", view) — fires
    /// only when the panel AND the view exist.
    pub id_set: bool,
    /// JS :221 — panelMultiView.setAttribute("mainViewId", view) —
    /// fires only when the first call did NOT throw.
    pub main_view_id_set: bool,
    /// JS :223 — return panel — reached only when BOTH setAttribute
    /// calls succeeded (the constructor stores it at :41).
    pub panel_returned: bool,
}

/// Clean-room `#initExtensionsPanel()` — original
/// `ZenSiteDataPanel.sys.mjs:214-224` (Q3054 — B211). The
/// panel-init pair half: the optional chaining
/// `panel?.querySelector(...)` (:217/:220) short-circuits to
/// undefined when the panel is absent — and the setAttribute calls
/// (:218/:221) CRASH on undefined/null: the chaining defers the
/// crash, it does not prevent it (QUIRK recorded, not fixed). The
/// port models the crash-blocked reachability as the outcome chain
/// (the throw domain itself is host-side — the lib never panics);
/// the full 8-combination truth table is probe E7. Probe
/// b211_probe.js P2.
#[must_use]
pub fn init_extensions_panel(
    panel_exists: bool,
    extensions_view_exists: bool,
    panel_multiview_exists: bool,
) -> ExtensionsPanelInitUpdate {
    // JS :217 — const extensionsView = panel?.querySelector(
    //     "#unified-extensions-view"); — the chaining defers the
    // crash to :218; the effect fires only when both exist.
    let id_set = panel_exists && extensions_view_exists;
    // JS :220-221 — the second setAttribute runs only when the
    // first did NOT throw (the reachability chain).
    let main_view_id_set = id_set && panel_multiview_exists;
    // JS :223 — return panel; — reached only when BOTH calls
    // succeeded (the :218/:221 throws block it).
    let panel_returned = main_view_id_set;
    ExtensionsPanelInitUpdate {
        id_set,
        main_view_id_set,
        panel_returned,
    }
}

/// Clean-room `#updateSiteBoost()` — original
/// `ZenSiteDataPanel.sys.mjs:283-288` (Q3059 — B212). The list-reset
/// pair half: the host looks up the element (getElementById
/// «zen-site-data-boost-list» VERBATIM :284) and rides the handle as
/// u64; the port fires the clear leg (:285 — the innerHTML-assignment
/// idiom, NOT removeChild), THEN the delegate leg (:287 —
/// `this.#setSiteBoost()`, Q3057 NS s41 — the leg-seam; the
/// glance/manager_lifecycle precedent). QUIRK: NO null guard — when
/// the lookup misses, the innerHTML assignment crashes host-side
/// (deferred); the port carries the TOTALETY — the legs fire for ANY
/// handle, 0 included. Probe b212_probe.js P1.
pub fn update_site_boost(
    boost_list_handle: u64,
    clear_list_leg: impl FnOnce(u64),
    set_site_boost_leg: impl FnOnce(),
) {
    // JS :285 — boostList.innerHTML = ""; — the innerHTML assignment
    // (legacy idiom); the clear leg fires FIRST (the :284-285 order).
    clear_list_leg(boost_list_handle);
    // JS :287 — this.#setSiteBoost(); — the delegate leg fires SECOND.
    set_site_boost_leg();
}

/// Clean-room `#resetSiteOptionsList()` — original
/// `ZenSiteDataPanel.sys.mjs:438-445` (Q3065 — B212). The list-reset
/// pair half: clears TWO lists with the SAME innerHTML-assignment
/// idiom — the settings list FIRST (:439-442 — getElementById
/// «zen-site-data-settings-list» VERBATIM), the boost list SECOND
/// (:443-444 — «zen-site-data-boost-list» VERBATIM — the SAME list
/// `update_site_boost` clears: the preparePanel flow :233/:234
/// clears the boost list TWICE — recorded, not fixed). QUIRK: NO
/// null guard on either lookup. The clear leg is FnMut (it fires
/// TWICE). Probe b212_probe.js P2.
pub fn reset_site_options_list(
    settings_list_handle: u64,
    boost_list_handle: u64,
    mut clear_list_leg: impl FnMut(u64),
) {
    // JS :442 — settingsList.innerHTML = ""; — the FIRST clear
    // (the :439-442 order).
    clear_list_leg(settings_list_handle);
    // JS :444 — boostList.innerHTML = ""; — the SECOND clear (the
    // :443-444 order).
    clear_list_leg(boost_list_handle);
}

/// Clean-room `#getPermissionStateLabelId(permission)` — original
/// `ZenSiteDataPanel.sys.mjs:621-639` (Q3071 — B213). The permission
/// label dispatcher: the host destructures SitePermissions (:622 —
/// host-side constants; the port receives them as PARAMETERS) and
/// switches on permission.state. QUIRK: the BLOCK (:630) and
/// AUTOPLAY_BLOCKED_ALL (:631) cases SHARE ONE branch (fall-through —
/// two constants, one body); the id === «site-protection» sub-branch
/// (:626/:632) VERBATIM; default returns null (:637-638 — the port:
/// None). The :624 comment («There should only be these types being
/// displayed in the panel») recorded. Strict === comparisons.
/// Probe b213_probe.js P1.
pub fn get_permission_state_label_id(
    permission_state: i64,
    permission_id: &str,
    allow_state: i64,
    block_state: i64,
    autoplay_blocked_all_state: i64,
) -> Option<&'static str> {
    // JS :623 — switch (permission.state)
    if permission_state == allow_state {
        // case SitePermissions.ALLOW (:625)
        if permission_id == "site-protection" {
            // :626-627 — the site-protection sub-branch
            return Some("zen-site-data-protections-enabled");
        }
        return Some("zen-site-data-setting-allow"); // :628
    }
    // case BLOCK (:630) + case AUTOPLAY_BLOCKED_ALL (:631) — the
    // SHARED branch (the fall-through of the two cases).
    if permission_state == block_state || permission_state == autoplay_blocked_all_state {
        if permission_id == "site-protection" {
            // :632-633 — the site-protection sub-branch (shared)
            return Some("zen-site-data-protections-disabled");
        }
        return Some("zen-site-data-setting-block"); // :634
    }
    None // :637-638 — default -> null
}

/// Clean-room `handleEvent(event)` — original
/// `ZenSiteDataPanel.sys.mjs:895-908` (Q3078 — B213). The event
/// dispatcher (the EventListener-interface method — the getter ->
/// free fn B171 convention): the switch on event.type with the
/// VERBATIM cases «click» (:898) / «command» (:901) / «popupshowing»
/// (:904); each case delegates through a leg seam — #onClickEvent
/// (Q3077 NS s39), #onCommandEvent (Q3074 NS s60), #preparePanel
/// (Q3056 NS s8). The legs take NO argument (the original passes the
/// opaque event object — the host binds it via closure capture; no
/// argument is fabricated). QUIRK: NO default arm — an unknown event
/// type: silent fall-through (the B210 observe precedent).
/// `handle_event` is the NEXT carrier of the colliding canonical
/// name — NOT flat re-exported (the mod.rs NOTE; the B148 folders
/// precedent); the canonical path is
/// zen::urlbar::site_data_panel::handle_event. Probe b213_probe.js P2.
pub fn handle_event(
    event_type: &str,
    click_leg: impl FnOnce(),
    command_leg: impl FnOnce(),
    popup_showing_leg: impl FnOnce(),
) {
    // JS :896-897 — const type = event.type; switch (type)
    if event_type == "click" {
        // JS :899 — this.#onClickEvent(event); :900 — break;
        click_leg();
    } else if event_type == "command" {
        // JS :902 — this.#onCommandEvent(event); :903 — break;
        command_leg();
    } else if event_type == "popupshowing" {
        // JS :905 — this.#preparePanel(); :906 — break;
        popup_showing_leg();
    }
    // NO default arm — an unknown type: silent fall-through (no-op).
}

/// Clean-room `#setAddonsOverflow()` — original
/// `ZenSiteDataPanel.sys.mjs:360-367` (Q3061 — B214). The overflow-flag
/// judgment: the original reads the addons row height through the :361
/// getElementById lookup (host-side; the port receives the height as a
/// FACT) and sets/removes the «overflowing» attribute. QUIRK: the
/// threshold 420 VERBATIM with STRICT > (:362 — a boundary height of
/// exactly 420 goes to the REMOVE branch); the attribute value «true»
/// is a STRING (:363); the two branches are EXCLUSIVE (if/else). Legs:
/// setAttribute -> leg 1, removeAttribute -> leg 2. Probe
/// b214_probe.js P1.
pub fn set_addons_overflow(
    height: f64,
    set_overflowing_leg: impl FnOnce(),
    remove_overflowing_leg: impl FnOnce(),
) {
    // JS :362 — if (addons.getBoundingClientRect().height > 420)
    // (the 420 threshold VERBATIM — Rust needs the float literal for
    // the f64 comparison; the media > 0.0 precedent)
    if height > 420.0 {
        // :363 — addons.setAttribute("overflowing", "true");
        set_overflowing_leg();
    } else {
        // :365 — addons.removeAttribute("overflowing");
        remove_overflowing_leg();
    }
}

/// Clean-room `get #currentPageIsBookmarked()` — original
/// `ZenSiteDataPanel.sys.mjs:369-373` (Q3062 — B214). The bookmarked
/// getter: the optional chaining `star?.hasAttribute("starred")` (:372)
/// — the port receives star-existence + the starred fact and returns
/// Option<bool>: star ABSENT -> None (the JS undefined — the chaining
/// short-circuit); star present -> Some(bool). QUIRK: the undefined
/// domain is NOT the false domain — the port distinguishes (None vs
/// Some(false)). The :370-371 comment («A hacky way to check if the
/// current page is bookmarked, but it works for our purposes»)
/// recorded. Probe b214_probe.js P2.
pub fn current_page_is_bookmarked(star_exists: bool, has_starred: bool) -> Option<bool> {
    // JS :372 — this.window.BookmarkingUI.star?.hasAttribute("starred")
    if !star_exists {
        return None; // optional-chaining short-circuit -> undefined
    }
    Some(has_starred)
}

/// Clean-room `#openGetAddons()` — original
/// `ZenSiteDataPanel.sys.mjs:707-713` (Q3073 — B215). The addons
/// opener: the format leg (the :709-711 Services.urlFormatter
/// .formatURLPref call — the pref string «extensions.getAddons.link.url»
/// VERBATIM) then the open leg (the :712 switchToTabHavingURI call —
/// the boolean true VERBATIM). Both legs TAKE arguments (unlike the
/// B213/B214 no-arg legs — the host binds the window object via
/// closure capture). The :708 destructuring (const
/// { switchToTabHavingURI } = this.window) is host-side. Probe
/// b215_probe.js P1.
pub fn open_get_addons(
    format_url_leg: impl FnOnce(&str) -> String,
    open_tab_leg: impl FnOnce(String, bool),
) {
    // JS :709-711 — let amoUrl = Services.urlFormatter.formatURLPref(
    //   "extensions.getAddons.link.url");
    let amo_url = format_url_leg("extensions.getAddons.link.url");
    // JS :712 — switchToTabHavingURI(amoUrl, true);
    open_tab_leg(amo_url, true);
}

/// Clean-room `#preparePanel()` — original
/// `ZenSiteDataPanel.sys.mjs:232-239` (Q3056 — B215). The panel
/// orchestrator: SIX sequential no-arg legs in the VERBATIM order
/// (:233 reset -> :234 boost -> :235 permissions -> :236 security ->
/// :237 header -> :238 overflow). The dispatch pair's popupshowing
/// case (B213 handle_event :905) delegates here — this port CLOSES
/// that leg chain. The legs ride: reset -> the ported
/// reset_site_options_list (B212); boost -> Q3057 setSiteBoost (NS);
/// permissions -> Q3067 setSitePermissions (NS); security -> Q3066
/// setSiteSecurityInfo (NS); header -> Q3063 setSiteHeader (NS);
/// overflow -> the ported set_addons_overflow (B214) — the leg-seam
/// precedent. Probe b215_probe.js P2.
pub fn prepare_panel(
    reset_leg: impl FnOnce(),
    set_boost_leg: impl FnOnce(),
    set_permissions_leg: impl FnOnce(),
    set_security_info_leg: impl FnOnce(),
    set_header_leg: impl FnOnce(),
    set_addons_overflow_leg: impl FnOnce(),
) {
    reset_leg(); // JS :233 — this.#resetSiteOptionsList();
    set_boost_leg(); // :234 — this.#setSiteBoost();
    set_permissions_leg(); // :235 — this.#setSitePermissions();
    set_security_info_leg(); // :236 — this.#setSiteSecurityInfo();
    set_header_leg(); // :237 — this.#setSiteHeader();
    set_addons_overflow_leg(); // :238 — this.#setAddonsOverflow();
}
