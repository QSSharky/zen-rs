// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SETTINGS-SHORTCUTS family wirings —
//! src/zen/settings/sections/ZenSettingsShortcuts.mjs (655 lines):
//! the settings-panel section for keyboard shortcuts. Slice 1
//! (INTEGRATION-180): the SIX pub ports of the family DONE-tier
//! (shortcutsWindow Q2264 / refreshShortcutRow Q2273 / shortcutKeys
//! Q2276 / removeShortcut Q2285 / resetShortcut Q2286 /
//! openExtensionShortcuts Q2288). The TWENTY-SEVEN NS rows stay
//! layer 5, UNTOUCHED (initLittleWindow Q2256 / updateLittleWindow
//! Q2257 / initConflicts Q2258 / updateConflict Q2259 / onPaneShown
//! Q2260 / shortcutsList Q2261 / shortcutRows Q2262 /
//! selectedShortcutRow Q2263 / initShortcuts Q2265 /
//! addEventListener Q2266 + Q2267 / setShortcutsMessage Q2268 /
//! buildShortcuts Q2269 / isShortcutInView Q2270 / createShortcutRow
//! Q2271 / updateShortcutRow Q2272 / filterShortcuts Q2274 /
//! selectShortcut Q2275 / followPointer Q2277 / snap Q2278 /
//! updateShortcutDetails Q2279 / startRecording Q2280 /
//! stopRecording Q2281 / showRecordedText Q2282 / onRecordedKey
//! Q2283 / resolveShortcutConflict Q2284 / resetAllShortcuts
//! Q2287). The ports live in src/zen/settings/shortcuts_ops.rs
//! (:35/:64/:87/:129/:185 — 221 lines; B375 + B381) +
//! src/zen/settings/lib.rs (:161 — the window-tracker getter; the
//! B359 client_ops / B360 links_ops module precedent — the lib.rs
//! ZenSettings struct stays UNTOUCHED). The wire prefix
//! settings_shortcuts_* is FREE (verified against the registry — no
//! collision; the second verification ran against the dispatch
//! table — 0 keys; the Zen-removal naming precedent — ZenUIComponent
//! -> ui_component, ZenSpaceCreation -> space_creation).
//!
//! The leg conventions per port:
//! - shortcuts_window: the get_top_window seam records
//!   "get-top-window" — EXACTLY once per getter call (the no-state
//!   pin); the answer rides byte-identical (the adversarial-payload
//!   witness — the unit is total, it adds no interpretation).
//! - refresh_shortcut_row: the TWO-seam chain records
//!   "get-shortcut:<win>|<row-id>" -> "update-shortcut-row:<row-id>|<sc>"
//!   (the C11 call-log order); the null window skips BOTH legs (the
//!   win guard — R1); the update seam fires UNCONDITIONALLY inside
//!   the guard even when getShortcut answers None — the None rides
//!   as «none» (the about.rs none-leg precedent — the R3
//!   faithfulness); the row_id and the win token ride byte-
//!   identical (R4/R5).
//! - remove_shortcut: the "clear-key:<id>" leg THEN the
//!   "build-shortcuts" leg (the statement order — M4; the await
//!   rides on the seam — the B366/B369 precedent); the EMPTY id
//!   skips BOTH legs (the falsy guard — M2); the id the seam
//!   RECEIVED rides into the leg (the M5 capture).
//! - reset_shortcut: the win guard EARLY-returns with NO legs (X1);
//!   "get-default-shortcut:<win>|<id>" fires; the resolve leg
//!   "resolve-shortcut-conflict:<id>|<sc>" fires ONLY on the Some
//!   shortcut (the || short-circuit — X2); "reset-key:<id>" fires
//!   only when the guard fires; "build-shortcuts" fires
//!   UNCONDITIONALLY after the win guard, OUTSIDE the if (X5 — the
//!   full order get -> resolve -> reset -> build — X7).
//! - open_extension_shortcuts: the "focus:<win>" leg BEFORE the
//!   "open-addons-mgr:<win>|addons://shortcuts/shortcuts" leg (the
//!   O2 order); the literal rides VERBATIM in the port (the O3
//!   capture — the B115 precedent); BOTH legs receive the SAME win
//!   token (the O7 identity consistency).
//! - shortcut_keys: PURE splitter — legs EMPTY (the result array IS
//!   the observable; the trailing-plus splice loss, the glyph peel
//!   and the astral agreement ride the witness bin — probes
//!   P1-P14 and the K_MODIFIER_SYMBOLS constant pin C1).
//!
//! The RESULT conventions: the value ports answer their Rust return
//! (the window Option<String> / the keys Vec<String>); the VOID
//! ports (the JS answers undefined) compare against Value::Null
//! (refresh / remove / reset / open — the about.rs compare_result
//! precedent).
//!
//! The HOST-SIDE stands: the BrowserWindowTracker top-window
//! service, the ZenKeyboardShortcuts getShortcut /
//! getDefaultShortcutDisplay FFI, the CustomKeys clearKey /
//! resetKey FFI, the win.focus / win.BrowserAddonUI.openAddonsMgr
//! FFI and the #resolveShortcutConflict / #buildShortcuts NS
//! callees (the awaits ride on the seams — the B366/B369 precedent;
//! the settings primitive convention — the row rides as its
//! dataset.id, the B375 header).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use crate::zen::settings::shortcuts_ops::{
    open_extension_shortcuts, refresh_shortcut_row, remove_shortcut, reset_shortcut, shortcut_keys,
};
use crate::zen::settings::shortcuts_window;
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The Q2264 shortcuts_window wiring: the window-tracker getter
/// (JS :179-181 — `return lazy.BrowserWindowTracker.getTopWindow();`).
/// The seam records "get-top-window" EXACTLY once per getter call
/// (the no_state pin); the answer rides byte-identical (the
/// adversarial-payload witness — the unit is total over handle
/// behavior, it adds no interpretation).
pub(in crate::host::equivalence) fn wire_settings_shortcuts_window(spec: &TraceSpec) -> Verdict {
    let answer: Option<String> = serde_json::from_value(spec.call["get_top_window_answer"].clone())
        .expect("the settings_shortcuts traces carry the get_top_window answer");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let observed = shortcuts_window(move || {
        // JS: return lazy.BrowserWindowTracker.getTopWindow(); — the
        // seam fires EXACTLY once (the no_state pin); the answer
        // rides byte-identical (the adversarial witness).
        l.borrow_mut().push("get-top-window".to_string());
        answer.clone()
    });
    let result = observed.map_or(Value::Null, Value::String);
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2273 refresh_shortcut_row wiring: the row-refresh chain
/// (JS :354-363 — the win guard; getShortcut(win, row.dataset.id);
/// updateShortcutRow(row, RESULT)). The TWO-seam chain records the
/// C11 order; the null window skips BOTH legs (R1); the update
/// fires UNCONDITIONALLY inside the guard even on the None answer —
/// the None rides as «none» (the about.rs none-leg precedent — the
/// R3 faithfulness); the row_id and the win token ride byte-
/// identical (R4/R5 — the settings primitive convention — the row
/// rides as its dataset.id, the B375 header).
pub(in crate::host::equivalence) fn wire_settings_shortcuts_refresh_row(
    spec: &TraceSpec,
) -> Verdict {
    let window: Option<String> = serde_json::from_value(spec.call["window"].clone())
        .expect("the settings_shortcuts traces carry the window option");
    let row_id: String = serde_json::from_value(spec.call["row_id"].clone())
        .expect("the settings_shortcuts traces carry the row_id");
    let shortcut: Option<String> = serde_json::from_value(spec.call["shortcut"].clone())
        .expect("the settings_shortcuts traces carry the shortcut option");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let l2 = legs.clone();
    refresh_shortcut_row::<String, String>(
        window.as_ref(),
        &row_id,
        move |w: &String, r: &str| {
            // JS: lazy.ZenKeyboardShortcuts.getShortcut(win,
            // row.dataset.id) — the lazy global seam; the win token
            // and the row id ride into the leg (R4/R5 capture).
            l.borrow_mut().push(format!("get-shortcut:{w}|{r}"));
            shortcut.clone()
        },
        move |r: &str, s: Option<String>| {
            // JS: this.#updateShortcutRow(row, <RESULT>) — the update
            // fires UNCONDITIONALLY inside the guard (R3); the None
            // rides as «none» (the about.rs none-leg precedent).
            l2.borrow_mut().push(format!(
                "update-shortcut-row:{r}|{}",
                s.unwrap_or_else(|| "none".to_string())
            ));
        },
    );
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2285 remove_shortcut wiring: the id-falsy guard + the
/// clearKey-then-build chain (JS :611-617). The "clear-key:<id>"
/// leg THEN the "build-shortcuts" leg — the statement order (M4;
/// the await rides on the seam — the B366/B369 precedent); the
/// EMPTY id skips BOTH legs (M2 — the falsy guard); the id the
/// seam RECEIVED rides into the leg (the M5 capture).
pub(in crate::host::equivalence) fn wire_settings_shortcuts_remove(spec: &TraceSpec) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the settings_shortcuts traces carry the id");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let l2 = legs.clone();
    remove_shortcut(
        &id,
        move |received: &str| {
            // JS: lazy.CustomKeys.clearKey(id); — the id the seam
            // RECEIVED rides into the leg (the M5 capture).
            l.borrow_mut().push(format!("clear-key:{received}"));
        },
        move || {
            // JS: await this.#buildShortcuts(); — the await rides on
            // the seam (the B366/B369 precedent); the statement order
            // is the leg order (M4).
            l2.borrow_mut().push("build-shortcuts".to_string());
        },
    );
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2286 reset_shortcut wiring: the win guard + the
/// getDefaultShortcutDisplay / resolveShortcutConflict / resetKey /
/// buildShortcuts chain (JS :618-631). The null window EARLY-
/// returns with NO legs (X1); the resolve leg fires ONLY on the
/// Some shortcut (the || short-circuit — X2); "reset-key:<id>"
/// fires only when the guard fires; "build-shortcuts" fires
/// UNCONDITIONALLY after the win guard, OUTSIDE the if (X5 — the
/// full order get -> resolve -> reset -> build — X7).
pub(in crate::host::equivalence) fn wire_settings_shortcuts_reset(spec: &TraceSpec) -> Verdict {
    let window: Option<String> = serde_json::from_value(spec.call["window"].clone())
        .expect("the settings_shortcuts traces carry the window option");
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the settings_shortcuts traces carry the id");
    let shortcut: Option<String> = serde_json::from_value(spec.call["shortcut"].clone())
        .expect("the settings_shortcuts traces carry the shortcut option");
    let conflict: bool = serde_json::from_value(spec.call["conflict"].clone())
        .expect("the settings_shortcuts traces carry the conflict flag");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let l2 = legs.clone();
    let l3 = legs.clone();
    let l4 = legs.clone();
    reset_shortcut::<String, String>(
        window.as_ref(),
        &id,
        move |w: &String, i: &str| {
            // JS: lazy.ZenKeyboardShortcuts.getDefaultShortcutDisplay(
            // win, id) — the lazy FFI seam; the win token and the id
            // ride into the leg (the X8 capture).
            l.borrow_mut().push(format!("get-default-shortcut:{w}|{i}"));
            shortcut.clone()
        },
        move |i: &str, s: &String| {
            // JS: await this.#resolveShortcutConflict(id, shortcut) —
            // the NS callee + the await ride on the seam; the leg
            // fires ONLY on the Some branch (the || short-circuit —
            // X2; the X6 arg capture).
            l2.borrow_mut()
                .push(format!("resolve-shortcut-conflict:{i}|{s}"));
            conflict
        },
        move |i: &str| {
            // JS: lazy.CustomKeys.resetKey(id); — only when the guard
            // fires (X3/X4).
            l3.borrow_mut().push(format!("reset-key:{i}"));
        },
        move || {
            // JS: await this.#buildShortcuts(); — OUTSIDE the if (X5):
            // the build fires whenever the win guard passed.
            l4.borrow_mut().push("build-shortcuts".to_string());
        },
    );
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2288 open_extension_shortcuts wiring: the win guard + the
/// focus-then-openAddonsMgr chain (JS :648-654). The "focus:<win>"
/// leg BEFORE the "open-addons-mgr:<win>|<literal>" leg (the O2
/// order); the literal "addons://shortcuts/shortcuts" rides
/// VERBATIM in the port (the O3 capture — the B115 precedent); BOTH
/// legs receive the SAME win token (the O7 identity consistency).
pub(in crate::host::equivalence) fn wire_settings_shortcuts_open_extension(
    spec: &TraceSpec,
) -> Verdict {
    let window: Option<String> = serde_json::from_value(spec.call["window"].clone())
        .expect("the settings_shortcuts traces carry the window option");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let l2 = legs.clone();
    open_extension_shortcuts::<String>(
        window.as_ref(),
        move |w: &String| {
            // JS: win.focus(); — BEFORE openAddonsMgr (the O2 order);
            // the win token rides into the leg (the O4 capture).
            l.borrow_mut().push(format!("focus:{w}"));
        },
        move |w: &String, loc: &str| {
            // JS: win.BrowserAddonUI.openAddonsMgr("addons://
            // shortcuts/shortcuts"); — the literal lives VERBATIM in
            // the port; the leg captures what the seam RECEIVED (the
            // O3/O5 captures).
            l2.borrow_mut().push(format!("open-addons-mgr:{w}|{loc}"));
        },
    );
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2276 shortcut_keys wiring: the PURE shortcut-string
/// splitter (JS :410-430 — the static method; the B360 free-fn
/// convention). Legs EMPTY — the result array IS the observable
/// (the trailing-plus splice loss + the glyph peel + the astral
/// agreement ride the witness bin — probes P1-P14 + the
/// K_MODIFIER_SYMBOLS constant pin C1; the glyphs ride the trace as
/// \\u escapes — the PURE-ASCII rule).
pub(in crate::host::equivalence) fn wire_settings_shortcuts_keys(spec: &TraceSpec) -> Verdict {
    let shortcut: String = serde_json::from_value(spec.call["shortcut"].clone())
        .expect("the settings_shortcuts traces carry the shortcut");
    // JS: return keys; — the port answers the fresh caller-owned Vec;
    // the wire renders it as the JSON array.
    let observed: Value = shortcut_keys(&shortcut)
        .into_iter()
        .map(Value::String)
        .collect();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
