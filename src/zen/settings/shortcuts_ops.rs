// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B375: the shortcut-action family (Q2273/Q2285/Q2286/Q2288 —
//     ZenSettingsShortcuts.mjs; the shortcuts-operations file
//     joins the established settings module — the B359 client_ops
//     / B360 links_ops precedent: the lib.rs ZenSettings struct +
//     its named-list exports stay UNTOUCHED). The four #private
//     methods share the #shortcutsWindow leg (the DONE Q2264
//     shortcuts_window getter — the host resolves it; the ports
//     take window: Option<W>, the B374 host-extract precedent —
//     delegation to shortcuts_window is vacuous: it IS a
//     get_top_window seam wrapper) + the lazy.* global seams +
//     the #buildShortcuts NS seam (the awaits ride on the seams —
//     the B366/B369 precedent). The settings-module identity
//     convention is host-extracted PRIMITIVES (the window_ops
//     commit / links_ops trigger_display shape) — the row rides
//     as its dataset.id, the update seam receives the id (the
//     host maps id -> element if it needs the element). Probe
//     b375_probe.js 23/23 (pins R1-R5, M1-M5, X1-X7, O1-O5).

/// Clean-room port: `refreshShortcutRow`
/// (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:354-363`,
/// Q2273 — size 9, private `#` -> plain fn convention): the
/// #shortcutsWindow guard (:356-358 — a null window skips BOTH
/// legs); getShortcut(win, row.dataset.id) (:360 — the row_id
/// arg rides in); updateShortcutRow(row, RESULT) (:359 — the
/// result rides DIRECTLY: a null getShortcut STILL calls the
/// update seam with the None — the R3 faithfulness witness).
/// W/S are opaque (the host owns the window + shortcut types —
/// the shortcuts_window<W> generic precedent, lib.rs:161).
pub fn refresh_shortcut_row<W, S>(
    window: Option<&W>,
    row_id: &str,
    get_shortcut: impl FnOnce(&W, &str) -> Option<S>,
    update_shortcut_row: impl FnOnce(&str, Option<S>),
) {
    // JS :356-358 — const win = this.#shortcutsWindow; if (win)
    if let Some(win) = window {
        // JS :360 — lazy.ZenKeyboardShortcuts.getShortcut(win,
        // row.dataset.id) — the lazy global seam.
        let shortcut = get_shortcut(win, row_id);
        // JS :359 — this.#updateShortcutRow(row, <RESULT>) — the
        // update fires UNCONDITIONALLY inside the guard (the
        // NS Q2272 callee rides as the seam; the row rides as
        // its dataset.id — the settings primitive convention).
        update_shortcut_row(row_id, shortcut);
    }
}

/// Clean-room port: `removeShortcut`
/// (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:611-617`,
/// Q2285 — size 6, private `#` -> plain fn convention): the
/// id-falsy guard (:612 — an empty id skips BOTH legs; the JS
/// undefined id is unreachable in port form — &str is never
/// None, the B374 selectedTab record); clearKey(id) (:613 —
/// the lazy.CustomKeys FFI seam) THEN await buildShortcuts
/// (:614 — the NS Q2269 callee; the await rides on the seam —
/// the B366/B369 precedent; the sync order is the statement
/// order — the M4 witness).
pub fn remove_shortcut(id: &str, clear_key: impl FnOnce(&str), build_shortcuts: impl FnOnce()) {
    // JS :612 — if (id) { — the truthy guard ("" is falsy).
    if !id.is_empty() {
        // JS :613 — lazy.CustomKeys.clearKey(id);
        clear_key(id);
        // JS :614 — await this.#buildShortcuts();
        build_shortcuts();
    }
}

/// Clean-room port: `resetShortcut`
/// (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:618-631`,
/// Q2286 — size 14, private `#` -> plain fn convention): the
/// win guard (:619-622 — early return, NO leg runs — the X1
/// witness; :630 is past the guard); getDefaultShortcutDisplay
/// (:623-626 — the lazy.ZenKeyboardShortcuts FFI seam); the
/// !shortcut || await resolveShortcutConflict(id, shortcut)
/// SHORT-CIRCUIT (:627 — a null shortcut skips the resolve leg
/// — the X2 witness; the NS Q2284 callee + the await ride on
/// the seam); resetKey (:628 — the lazy.CustomKeys FFI seam)
/// only when the guard fires; await buildShortcuts (:630 —
/// UNCONDITIONAL after the win guard, OUTSIDE the if — the X5
/// witness).
pub fn reset_shortcut<W, S>(
    window: Option<&W>,
    id: &str,
    get_default_shortcut: impl FnOnce(&W, &str) -> Option<S>,
    resolve_shortcut_conflict: impl FnOnce(&str, &S) -> bool,
    reset_key: impl FnOnce(&str),
    build_shortcuts: impl FnOnce(),
) {
    // JS :619-622 — const win = this.#shortcutsWindow; if (!win)
    // { return; }
    let win = match window {
        Some(w) => w,
        None => return,
    };
    // JS :623-626 — const shortcut =
    // lazy.ZenKeyboardShortcuts.getDefaultShortcutDisplay(win, id);
    let shortcut = get_default_shortcut(win, id);
    // JS :627 — if (!shortcut || (await this.#resolveShortcutConflict(
    // id, shortcut))) { — the || short-circuits: a null shortcut
    // NEVER calls the resolve leg.
    let needs_reset = match shortcut {
        None => true,
        Some(ref s) => resolve_shortcut_conflict(id, s),
    };
    if needs_reset {
        // JS :628 — lazy.CustomKeys.resetKey(id);
        reset_key(id);
    }
    // JS :630 — await this.#buildShortcuts(); — OUTSIDE the if:
    // the build fires whenever the win guard passed.
    build_shortcuts();
}

/// Clean-room port: `openExtensionShortcuts`
/// (`src/zen/settings/sections/ZenSettingsShortcuts.mjs:648-654`,
/// Q2288 — size 7, private `#` -> plain fn convention): the
/// #shortcutsWindow guard (:649-650 — a null window skips BOTH
/// legs); focus() (:651 — the win FFI seam) BEFORE
/// openAddonsMgr (:652 — the win.BrowserAddonUI FFI seam; the
/// ORDER witness O2); the literal "addons://shortcuts/shortcuts"
/// VERBATIM (the :652 arg — the B115 precedent; the O3
/// capture).
pub fn open_extension_shortcuts<W>(
    window: Option<&W>,
    focus_window: impl FnOnce(&W),
    open_addons_mgr: impl FnOnce(&W, &str),
) {
    // JS :649-650 — const win = this.#shortcutsWindow; if (win)
    if let Some(win) = window {
        // JS :651 — win.focus();
        focus_window(win);
        // JS :652 — win.BrowserAddonUI.openAddonsMgr("addons://shortcuts/shortcuts");
        open_addons_mgr(win, "addons://shortcuts/shortcuts");
    }
}
