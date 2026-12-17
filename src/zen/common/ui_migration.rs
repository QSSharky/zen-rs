// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the UI-migration singleton
//! (`src/zen/common/sys/ZenUIMigration.sys.mjs`; queue Q0774 `clearVariables`).
//!
//! Original observation: the class `nsZenUIMigration` carries the observed
//! constants `PREF_NAME = "zen.ui.migration.version"` (`:18`) and
//! `MIGRATION_VERSION = 9` (`:19`). The `_migrationVersion` getter (`:37-39`,
//! queue Q0771) reads `Services.prefs.getIntPref(this.PREF_NAME, 0)` and the
//! setter (`:41-43`, queue Q0772) writes `Services.prefs.setIntPref(this.PREF_NAME, value)`
//! — the FFI side (`Services` is a bare chrome global, no import line binds
//! it in the file) is a separate position, not yet implemented. The `init`
//! method (queue Q0770, `[DONE]` via the pre-audit legacy scaffold in
//! `downloads/lib.rs`) calls `clearVariables` at `:31`. No unit here reads
//! the pref directly — the carrier models the pref value slot.

/// The observed migration ceiling (`ZenUIMigration.sys.mjs:19`).
pub const MIGRATION_VERSION: i32 = 9;

/// Clean-room port: Clear the migration variables (`clearVariables`, `ZenUIMigration.sys.mjs:53-55`, Q0774)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn clear_variables(migration_version: &mut i32) {
    *migration_version = MIGRATION_VERSION;
}

// --- Q0916: _migrationVersion GET (ZenUIMigration.sys.mjs:37) ---

/// The PORT-OWNED dotted pref key — SHARED with the Q0917 setter
/// direction (the M4 pin — BOTH accessor directions address the SAME
/// key; dots NOT underscores). PUBLIC so the setter module
/// (`ui_migration_set.rs`) imports the ONE literal source — the
/// sharing is structural, not duplicated.
pub const PREF_NAME: &str = "zen.ui.migration.version";

/// Clean-room port: the migration-version getter
/// (`get _migrationVersion()`, `src/zen/common/sys/ZenUIMigration.sys.mjs:37-39`,
/// Q0916 — size 3). ONE hop: `Services.prefs.getIntPref("zen.ui.migration.version", 0)`
/// — the dotted key + the default `0` are port-owned literals (probe
/// M1); the answer passes back VERBATIM including boundaries (probe
/// M2 — no coercion). The accessor pair shares the key with the
/// setter (probe M4); the round-trip through a common host slot
/// never diverges (probe M5). The leading-underscore private
/// convention is DROPPED by the port (the `_isOwner` B171 precedent).
/// NOTE — the SETTER direction lives in the `ui_migration_set`
/// module under the SAME canonical name `migration_version` (the
/// audit's name-match contract requires the canonical token; the
/// B169 colliding-name precedent — the two directions are distinct
/// MODULES, the parent level re-exports NEITHER). Probe
/// b173_probe.js M1–M5, P-M.
#[must_use]
pub fn migration_version(get_int_pref: impl FnOnce(&str, i32) -> i32) -> i32 {
    // JS: return Services.prefs.getIntPref(this.PREF_NAME, 0);
    get_int_pref(PREF_NAME, 0)
}

// --- Q0922: _migrateV2 (ZenUIMigration.sys.mjs:128) ---

/// Clean-room port: migration step V2 (`_migrateV2()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:128`, Q0922 —
/// size 5): the platform gate — when `AppConstants.platform`
/// is NOT «linux» the gradient-legacy pref is reset to `0`.
/// The comparison is EXACT (case-sensitive): «Linux» FIRES the
/// write (probe G3 — recorded, not fixed); the empty platform
/// fires too (probe G3b). `AppConstants.platform` is a bare
/// chrome global (FFI-side, like `Services` — the module-header
/// observation); the port injects the platform string as data.
/// The dotted key + the value `0` are port-owned literals
/// (probe G2). NO return (JS undefined → `()`). The
/// leading-underscore private convention is DROPPED by the port
/// (the `_isOwner` B171 precedent). Probe b180_probe.js
/// G1–G3, P-L, P-T2.
pub fn migrate_v2(platform: &str, set_int_pref: impl FnOnce(&str, i32)) {
    // JS: if (AppConstants.platform !== "linux") {
    //       Services.prefs.setIntPref("zen.theme.gradient-legacy-version", 0);
    //     }
    if platform != "linux" {
        set_int_pref("zen.theme.gradient-legacy-version", 0);
    }
}

// --- Q0923: _migrateV3 (ZenUIMigration.sys.mjs:134) ---

/// The accent-color pref key — the SAME key is READ (with the
/// empty-string default) and WRITTEN (the SINGLE SOURCE — the
/// B178 STORE_URL precedent).
const ACCENT_COLOR_PREF: &str = "zen.theme.accent-color";

/// Clean-room port: migration step V3 (`_migrateV3()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:134`, Q0923 —
/// size 9): the accent-color gate — when the stored value
/// `startsWith("system")` the SAME key is rewritten to the
/// literal «AccentColor». `startsWith` is a PREFIX test, NOT
/// equality — «systemAccent» FIRES (probe S2 — recorded
/// quirk); «System» (case) and «xsystem» stay SILENT (probe
/// S3). The read default is the empty string (probe S4 — a
/// missing key reads "" → silent). The written VALUE is
/// port-owned — the read value never flows into it (no
/// injection path). NO return. Probe b180_probe.js S1–S4,
/// P-L, P-T2.
pub fn migrate_v3(
    get_string_pref: impl FnOnce(&str, &str) -> String,
    set_string_pref: impl FnOnce(&str, &str),
) {
    // JS: if (Services.prefs.getStringPref("zen.theme.accent-color", "").startsWith("system")) {
    //       Services.prefs.setStringPref("zen.theme.accent-color", "AccentColor");
    //     }
    if get_string_pref(ACCENT_COLOR_PREF, "").starts_with("system") {
        set_string_pref(ACCENT_COLOR_PREF, "AccentColor");
    }
}

// --- Q0924: _migrateV4 (ZenUIMigration.sys.mjs:144) ---

/// The MISSPELLED legacy key — the typo «sysyem» is in the
/// ORIGINAL (the read address of the old mistyped pref);
/// RECORDED, not fixed (the port reproduces it faithfully).
const MISSPELLED_THEME_PREF: &str = "zen.theme.use-sysyem-colors";
/// The corrected key — the WRITE target of the spelling fix.
const SYSTEM_COLORS_PREF: &str = "zen.theme.use-system-colors";

/// Clean-room port: migration step V4 (`_migrateV4()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:144`, Q0924 —
/// size 7): the spelling fix — the value of the MISSPELLED key
/// (read with the `false` default) is written to the CORRECTED
/// key. The write is UNCONDITIONAL — a missing read (false
/// default) still WRITES false (probe T3). The JS argument
/// evaluation order: the read happens FIRST, the write second
/// (probe T2 — the Rust argument evaluation matches). Both
/// keys are port-owned literals — the typo included (probe
/// T2/P-T2). NO return. Probe b180_probe.js T1–T3, P-L, P-T2.
pub fn migrate_v4(
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    set_bool_pref: impl FnOnce(&str, bool),
) {
    // JS: Services.prefs.setBoolPref(
    //       "zen.theme.use-system-colors",
    //       Services.prefs.getBoolPref("zen.theme.use-sysyem-colors", false)
    //     );
    set_bool_pref(
        SYSTEM_COLORS_PREF,
        get_bool_pref(MISSPELLED_THEME_PREF, false),
    );
}

// --- Q0925: _migrateV5 (ZenUIMigration.sys.mjs:152) ---

/// Clean-room port: migration step V5 (`_migrateV5()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:152`, Q0925 —
/// size 3): the closed write —
/// `setBoolPref("zen.site-data-panel.show-callout", true)`.
/// The port is FULLY CLOSED: no data parameter exists — only
/// the seam (an injection-shaped value is not even
/// expressible, probe C1/C2). Exactly ONE write per invocation;
/// the key and the value `true` are port-owned literals. NO
/// return (JS undefined → `()`). Probe b180_probe.js C1–C2,
/// P-L, P-T2.
pub fn migrate_v5(set_bool_pref: impl FnOnce(&str, bool)) {
    // JS: Services.prefs.setBoolPref("zen.site-data-panel.show-callout", true);
    set_bool_pref("zen.site-data-panel.show-callout", true);
}

// --- Q0927: _migrateV7 (ZenUIMigration.sys.mjs:194) ---

/// The sidebar-blend pref key — the SAME key is checked for a
/// user value AND read (the SINGLE SOURCE — the B178/B180
/// precedent).
const SIDEBAR_BLEND_PREF: &str = "widget.macos.sidebar-blend-mode.behind-window";

/// Clean-room port: migration step V7 (`_migrateV7()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:194`, Q0927 —
/// size 13): the macOS vibrancy gate — when the platform IS
/// «macosx» (the EXACT `===` comparison — «Macosx» stays
/// silent, probe W2), the blend-mode pref HAS a user value
/// (probe W3 — the `&&` short-circuit: a miss never reads) and
/// its value is FALSE, the window-vibrancy pref is written
/// `false`. The read key is addressed TWICE (has + get — one
/// literal source); the write key + the value are port-owned.
/// NO return. Probe b181_probe.js W1-W5, P-L, P-T2.
pub fn migrate_v7(
    platform: &str,
    pref_has_user_value: impl FnOnce(&str) -> bool,
    get_bool_pref: impl FnOnce(&str) -> bool,
    set_bool_pref: impl FnOnce(&str, bool),
) {
    // JS: if (AppConstants.platform === "macosx" &&
    //       Services.prefs.prefHasUserValue("widget.macos.sidebar-blend-mode.behind-window") &&
    //       !Services.prefs.getBoolPref("widget.macos.sidebar-blend-mode.behind-window")) {
    //       Services.prefs.setBoolPref("zen.widget.macos.window-vibrancy", false);
    //     }
    if platform == "macosx"
        && pref_has_user_value(SIDEBAR_BLEND_PREF)
        && !get_bool_pref(SIDEBAR_BLEND_PREF)
    {
        set_bool_pref("zen.widget.macos.window-vibrancy", false);
    }
}

// --- Q0928: _migrateV8 (ZenUIMigration.sys.mjs:208) ---

/// The gfx video-overlay blocklist key — the base address.
const GFX_VIDEO_OVERLAY_PREF: &str = "gfx.blacklist.video-overlay";
/// The failure-id companion key — base + the «.failureid»
/// SUFFIX (a DISTINCT address — probe C4).
const GFX_VIDEO_OVERLAY_FAILURE_ID_PREF: &str = "gfx.blacklist.video-overlay.failureid";

/// Clean-room port: migration step V8 (`_migrateV8()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:208`, Q0928 —
/// size 11): the gfx blocklist clear — when the video-overlay
/// pref HAS a user value, BOTH addresses are cleared (the base
/// FIRST, the «.failureid» companion SECOND — probe C1) and
/// the restart flag flips to `true`. The flag is CARRIER-STATE
/// (the JS `this.shouldRestart` field — the B177
/// DownloadsBatchState total-flip precedent): the port takes it
/// as `&mut bool` and NEVER flips it to false (probe C3 — the
/// miss path leaves it untouched). NO return. Probe
/// b181_probe.js C1-C4, P-L, P-T2.
pub fn migrate_v8(
    pref_has_user_value: impl FnOnce(&str) -> bool,
    clear_user_pref: impl Fn(&str),
    should_restart: &mut bool,
) {
    // JS: if (Services.prefs.prefHasUserValue("gfx.blacklist.video-overlay")) {
    //       Services.prefs.clearUserPref("gfx.blacklist.video-overlay");
    //       Services.prefs.clearUserPref("gfx.blacklist.video-overlay.failureid");
    //       this.shouldRestart = true;
    //     }
    if pref_has_user_value(GFX_VIDEO_OVERLAY_PREF) {
        clear_user_pref(GFX_VIDEO_OVERLAY_PREF);
        clear_user_pref(GFX_VIDEO_OVERLAY_FAILURE_ID_PREF);
        *should_restart = true;
    }
}

// --- Q0929: _migrateV9 (ZenUIMigration.sys.mjs:220) ---

/// The glance activation-method key — the SAME key is seeded
/// («alt») by the kept-table loop AND overwritten («none») by
/// the enabled-gate (the SINGLE SOURCE — probe K3).
const GLANCE_ACTIVATION_METHOD_PREF: &str = "zen.glance.activation-method";
/// The glance enabled key — READ (with the `true` default) and
/// CLEARED (the SINGLE SOURCE).
const GLANCE_ENABLED_PREF: &str = "zen.glance.enabled";

/// Clean-room port: migration step V9 (`_migrateV9()`,
/// `src/zen/common/sys/ZenUIMigration.sys.mjs:220`, Q0929 —
/// size 15): the glance migration — (1) the kept-table loop
/// (the JS `Object.entries` of the ONE-entry map — the
/// iteration order is the table order) seeds the
/// activation-method «alt» when it has NO user value; (2) the
/// enabled-gate — when `zen.glance.enabled` reads FALSE (the
/// `true` default on miss) the activation-method is
/// OVERWRITTEN «none» (the SAME key twice — last wins, probe
/// K3 — the recorded interaction quirk); (3) BOTH prefs
/// (glance.enabled + little-window.enabled) are CLEARED
/// UNCONDITIONALLY (probe K4 — the order glance FIRST). Four
/// distinct seams; every key + value is port-owned. NO return.
/// Probe b181_probe.js K1-K5, P-L, P-T2.
pub fn migrate_v9(
    pref_has_user_value: impl Fn(&str) -> bool,
    set_string_pref: impl Fn(&str, &str),
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    clear_user_pref: impl Fn(&str),
) {
    // JS: const kept = { "zen.glance.activation-method": "alt" };
    //     for (const [pref, value] of Object.entries(kept)) {
    //       if (!Services.prefs.prefHasUserValue(pref)) {
    //         Services.prefs.setStringPref(pref, value);
    //       }
    //     }
    //     if (!Services.prefs.getBoolPref("zen.glance.enabled", true)) {
    //       Services.prefs.setStringPref("zen.glance.activation-method", "none");
    //     }
    //     Services.prefs.clearUserPref("zen.glance.enabled");
    //     Services.prefs.clearUserPref("zen.little-window.enabled");
    const KEPT: [(&str, &str); 1] = [(GLANCE_ACTIVATION_METHOD_PREF, "alt")];
    for (pref, value) in KEPT {
        if !pref_has_user_value(pref) {
            set_string_pref(pref, value);
        }
    }
    if !get_bool_pref(GLANCE_ENABLED_PREF, true) {
        set_string_pref(GLANCE_ACTIVATION_METHOD_PREF, "none");
    }
    clear_user_pref(GLANCE_ENABLED_PREF);
    clear_user_pref("zen.little-window.enabled");
}
