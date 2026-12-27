// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenStartup` welcome-gate units (B255).
//!
//! Observed host: `src/zen/common/modules/ZenStartup.mjs` — the
//! welcome-screen gate `#checkForWelcomePage()` (`:188-220`, Q0773):
//! the headless env gate (:191-194), the kiosk gate (:195-199), the
//! seen/always-show pref gate (:200-203) and the two branches — the
//! welcome write block (:204-216: mark seen + stamp the build id and
//! the version + load the ZenWelcome script) vs the update-animation
//! delegation (:218 — the DONE `createUpdateAnimation` unit, Q0774,
//! `startup_delegates.rs:98`, fire-and-forget). The sibling
//! ZenStartup houses: watermark.rs (B251), delayed_startup.rs
//! (B253/B254), startup_delegates.rs (B010/B252). The house name
//! `welcome_gate` DISTINGUISHES this ZenStartup-side gate from the
//! `zen::welcome` module house (the ZenWelcome.mjs units — a
//! DIFFERENT original; the :214 script load reaches that module at
//! RUNTIME through the seam — the module itself is a separate queue
//! family). The remaining ZenStartup tail (init Q0765,
//! zenInitBrowserLayout Q0767, delayedStartupFinished Q0770) ports
//! in LATER batches — :76 calls this gate from the
//! gZenWorkspaces.init().then callback. No DOM in the port (the
//! `window` target argument :215 is ambient — host-bound, the
//! watermark dispatch_event precedent); Services.* (XPCOM: env /
//! prefs / appinfo / scriptloader) rides the host-side seams — no
//! FFI in the port (the B253 pattern); no command execution, no
//! panic.

/// The SEEN pref key — JS :189 `kWelcomeScreenSeenPref`
/// ("zen.welcome-screen.seen"). The NAMED-const form (the B240
/// precedent: a named constant in the source becomes a port-owned
/// const; the INLINE literals — :206/:210/:214 — stay inline
/// VERBATIM). The key is READ at :201 (gate leg one) and WRITTEN at
/// :192 (headless branch) / :204 (welcome branch) — THREE sites.
pub const WELCOME_SCREEN_SEEN_PREF: &str = "zen.welcome-screen.seen";

/// The always-show pref key — JS :190 `kWelcomeScreenAlwaysShowPref`
/// ("zen.welcome-screen.always-show"). READ at :202 (gate leg two —
/// SHORT-CIRCUITED behind leg one; the inline :206/:210/:214
/// literals stay inline — the B240 named-const rule).
pub const WELCOME_SCREEN_ALWAYS_SHOW_PREF: &str = "zen.welcome-screen.always-show";

/// Clean-room port: the welcome-screen gate (`#checkForWelcomePage()`,
/// `src/zen/common/modules/ZenStartup.mjs:188-220`, Q0773 — size 33,
/// dom=yes (the window target argument :215 — host-bound); Services.*
/// XPCOM rides the host-side seams (no FFI in the port — the B253
/// pattern); plain private method → free-fn convention — the B171 /
/// Q2757 precedent (the leading-`#` marker drops; the caller is
/// zenInitBrowserLayout :76 — Q0767, a LATER port). Parameter order
/// mirrors the first source occurrence. FIVE beats in source order.
/// (1) :191-194 the HEADLESS gate: `Services.env.get("MOZ_HEADLESS")`
/// truthy → :192 `setBoolPref(kWelcomeScreenSeenPref, true)` + :193
/// early return — the env read rides the HOST-EXTRACTED bool (the
/// pgo_training host-seam precedent: the host passes the truthiness;
/// the env name literal is host-side knowledge, documented VERBATIM
/// in the body mirror; QUIRK: a null or absent env answers falsy —
/// the host absorbs it, the pgo unguarded-read quirk class). (2)
/// :195-199 the KIOSK gate: `BrowserHandler.kiosk` truthy → :198
/// SILENT early return — SEEN is NOT marked on this path (the
/// :195-196 comment: the welcome wizard resizes and locks the
/// window, breaking the fullscreen kiosk; Firefox's ASRouter stays
/// off in kiosk mode too — gh-15976); HOST-EXTRACTED bool (the
/// ambient global property — the B251 `should_use_watermark` carrier
/// precedent). (3) :200-203 the SEEN/ALWAYS gate:
/// `!getBoolPref(SEEN, false) || getBoolPref(ALWAYS_SHOW, false)` —
/// the READS ride the `get_bool_pref` seam (the ui_migration
/// migrate_v4 + should_use_watermark precedents — the keys and the
/// `false` default are port-owned literals; QUIRK: the `||`
/// SHORT-CIRCUITS — leg two runs only when leg one answers false;
/// the Rust `||` mirrors the short-circuit as written; QUIRK:
/// `alwaysShow=true` OVERRIDES `seen=true` — the welcome fires
/// despite the seen mark). (4) :204-216 the WRITE branch: mark SEEN
/// (:204), stamp `zen.updates.last-build-id` ← appinfo.appBuildID
/// (:205-208) and `zen.updates.last-version` ← appinfo.version
/// (:209-212) — the two appinfo reads are PURE: host-extracted &str
/// carriers (the zen_session_manager should_restore_only_pinned
/// precedent — the host pre-reads are unobservable); then :213-216
/// `loadSubScript` with the chrome:// URL literal port-owned
/// VERBATIM — the `window` target argument (:215) is the ambient
/// global, host-bound (the seam carries ONLY the URL — the watermark
/// dispatch_event/request_animation_frame precedent). (5) :217-219
/// the ELSE branch: `this.#createUpdateAnimation()` (:218) —
/// fire-and-forget: the async method's promise DISCARDS (the B252
/// doc records the caller discard — host-side timing, not modeled);
/// the DONE unit (`startup_delegates.rs:98`, Q0774) rides the
/// closure-injection seam (the B010 same-name precedent; NO
/// cross-house direct call — verified at design time, grep 0 hits;
/// the B243 lesson). NINE parameters — the
/// `#[allow(clippy::too_many_arguments)]` (the little_window/
/// chrome.rs:717/720 precedent). The body has NO switch/match (the
/// gate-if chain) — the GOAL section 3 per-branch rule names
/// switch/match branches ONLY, so the floor-7 set stands alone.
/// Probe b255_probe.js P1.1-P1.7.
#[allow(clippy::too_many_arguments)]
pub fn check_for_welcome_page(
    moz_headless: bool,
    set_bool_pref: impl FnOnce(&str, bool),
    kiosk: bool,
    mut get_bool_pref: impl FnMut(&str, bool) -> bool,
    mut set_string_pref: impl FnMut(&str, &str),
    app_build_id: &str,
    app_version: &str,
    load_sub_script: impl FnOnce(&'static str),
    create_update_animation: impl FnOnce(),
) {
    // JS :191 — if (Services.env.get("MOZ_HEADLESS")) {
    //     — the env literal is host-side knowledge (documented
    //     VERBATIM here — the pgo_training host-seam precedent);
    //     the truthiness rides the HOST-EXTRACTED bool.
    if moz_headless {
        // JS :192 — Services.prefs.setBoolPref(kWelcomeScreenSeenPref, true);
        set_bool_pref(WELCOME_SCREEN_SEEN_PREF, true);
        // JS :193 — return;  (the kiosk gate :197 is NEVER reached)
        return;
    }
    // JS :197 — if (BrowserHandler.kiosk) {
    //     — the ambient global property (host-extracted — the B251
    //     should_use_watermark carrier precedent). The :195-196
    //     comment rides the fn doc (gh-15976).
    if kiosk {
        // JS :198 — return;  (SILENT — SEEN is NOT marked)
        return;
    }
    // JS :200-203 — if (!Services.prefs.getBoolPref(kWelcomeScreenSeenPref,
    //     false) || Services.prefs.getBoolPref(kWelcomeScreenAlwaysShowPref,
    //     false)) {
    //     — the Rust `||` mirrors the JS SHORT-CIRCUIT as written.
    if !get_bool_pref(WELCOME_SCREEN_SEEN_PREF, false)
        || get_bool_pref(WELCOME_SCREEN_ALWAYS_SHOW_PREF, false)
    {
        // JS :204 — Services.prefs.setBoolPref(kWelcomeScreenSeenPref, true);
        set_bool_pref(WELCOME_SCREEN_SEEN_PREF, true);
        // JS :205-208 — Services.prefs.setStringPref(
        //     "zen.updates.last-build-id", Services.appinfo.appBuildID);
        //     — the appinfo read is PURE: the host-extracted &str
        //     carrier (the zen_session_manager precedent).
        set_string_pref("zen.updates.last-build-id", app_build_id);
        // JS :209-212 — Services.prefs.setStringPref(
        //     "zen.updates.last-version", Services.appinfo.version);
        set_string_pref("zen.updates.last-version", app_version);
        // JS :213-216 — Services.scriptloader.loadSubScript(
        //     "chrome://browser/content/zen-components/ZenWelcome.mjs",
        //     window);
        //     — the URL literal is port-owned VERBATIM; the
        //     `window` target argument (:215) is the ambient
        //     global — host-bound (the seam carries ONLY the URL —
        //     the watermark dispatch_event precedent).
        load_sub_script("chrome://browser/content/zen-components/ZenWelcome.mjs");
    } else {
        // JS :218 — this.#createUpdateAnimation();
        //     — fire-and-forget: the async method's promise
        //     DISCARDS (the B252 doc records the caller discard —
        //     host-side timing, not modeled); the DONE unit
        //     (startup_delegates.rs:98, Q0774) rides the
        //     closure-injection seam (the B010 same-name
        //     precedent; NO cross-house direct call — verified at
        //     design time, grep 0 hits).
        create_update_animation();
    }
}
