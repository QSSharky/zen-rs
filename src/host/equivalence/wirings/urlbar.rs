// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The URLBAR cluster wirings — the FIFTEEN pub free-function ports
//! across SEVEN urlbar JS files (INTEGRATION-182 — the urlbar tier
//! of the DONE rows):
//! - canCopyUrl Q3064 / updateCopyUrlButton Q3051
//!   (ZenSiteDataPanel.sys.mjs :430/:176 — site_data_panel.rs
//!   :25/:62 — the guard-before-scheme predicate and the delegation
//!   updater; the startsWith "http" PREFIX-not-word and
//!   CASE-SENSITIVE quirks ride RECORDED, the if/else exclusivity
//!   answers EXACTLY ONE flag).
//! - database Q3104 / shouldPrioritize Q3107 / getDeprioritizeIndex
//!   Q3108 / sortCommandsByPriority Q3109 (ZenUBResultsLearner
//!   .sys.mjs :51/:86/:94/:112 — results_learner.rs :46/:65/:96/
//!   :135 — the priority-READ family: the VERBATIM state
//!   pass-through, the falsy guards (None AND "" — both members),
//!   the `!!v && v > 0` / `Math.abs` / DESCENDING-stable answers;
//!   the `||` falsy-to-0 mapping).
//! - registerZenUrlbarProviders Q3102 (ZenUBProvider.sys.mjs :15 —
//!   urlbar_providers.rs :46 — the registration loop: the
//!   getInstanceForSap("urlbar") read FIRST UNCONDITIONALLY (the
//!   literal port-owned), the aligned (name, ctor) pairs, the
//!   get -> guard -> new -> register per-entry order, the lazy
//!   materialization ONCE).
//! - addDataToLazy Q3103 (ZenUBResultsLearner.sys.mjs :15 —
//!   urlbar_providers.rs :95 — the JSON-into-state try/catch: the
//!   assignment sits AFTER the parse INSIDE the try (a parse
//!   failure skips it — the state keeps its previous value), the
//!   EMPTY catch swallows, the data rides VERBATIM, ANY JSON
//!   parses (the schema is a CONVENTION).
//! - name Q3082 / calculateFuzzyScore Q3090 / getPriority Q3093 /
//!   formatValueSync Q3099 / labelFor Q3100 (ZenUBActionsProvider
//!   .sys.mjs :143/:293/:443 + ZenUBGlobalActions.sys.mjs :347/:359
//!   — urlbar_providers.rs :146/:195/:300/:319/:349 — the
//!   global-actions family quartet + the l10n pair: the 30-char
//!   VERBATIM provider literal (the sidebar twin cited NAME-ONLY —
//!   the B348 misattribution lesson), the fuzzy scorer (the
//!   index-0 consecutive collision, the word-boundary +15, the
//!   cumulative 20xn, the penalty cap min(d-1, 10), the exact-
//!   before-prefix ordering — ALL quirks RECORDED), the numeric
//!   zero EXACTLY, the one-hop l10n seam (the id and the result
//!   VERBATIM, "" rides), the cached label lookup (the truthy-only
//!   cache — the "" RETRY quirk).
//! - getViewUpdate Q3117 (ZenUBSidebarProvider.sys.mjs :166 —
//!   urlbar_providers.rs :452 — the PURE literal-builder: the four
//!   parts in the JS key order icon/titleStrong/path/userIcon; the
//!   icon src-only WITHOUT textContent; the titleStrong format leg
//!   rides VERBATIM even EMPTY; the path/userIcon hidden = !string
//!   TRUTHINESS (the EMPTY string is FALSY — the B236 family).
//! - handleUrlbarClose Q3127 (ZenUrlbarController.mjs :208-300 —
//!   urlbar_close.rs :174 — the 93-line close handler: the leading
//!   zenHandleUrlbarClose null-guard; the owner block (zen-newtab
//!   attribute, the 5-condition lastTab guard, the newtabButtons
//!   loop, the onSwitch immediate-clear vs the else deferred clear
//!   with the `_untrimmedValue || ""` fallback, the label-driven
//!   first setURI — the onSwitch arm's clearSessionData NULLS the
//!   label first, the recorded FIDELITY quirk — revert); the nested
//!   timer (the event dispatch BEFORE the owner re-check —
//!   interference can flip it, view close, the both-flags second
//!   setURI, the selectedTab browser-state reset); the else-if
//!   owner null. The three 0 ms timers always fire — the port
//!   models the bodies straight-line.
//!
//! The wire prefix urlbar_* is FREE for these FIFTEEN keys (verified
//! against the dispatch registry — 0 collisions; the occupied
//! neighbours: the ui_manager_* urlbar keys (matches_close_token /
//! get_open_uilink_where / revert_urlbar / on_urlbar_open /
//! on_urlbar_close — the ZenUIManager family, INTEGRATION-143-145
//! CLOSED: the Q3124/Q3134 delegates ride THAT prefix, a re-wire
//! would be a double), little_window_is_urlbar_only,
//! compact_mode_add_mouse_actions_urlbar_pair — NONE starts with
//! «urlbar_»).
//!
//! The DEFER trio (RECORDED, not wired): Q3068 Set (the built-in
//! `new Set(...)` EXPRESSION — a false host-attribution on
//! migration_items.rs:211), Q3126 revert (the real port is ABSENT —
//! only the println mock lib.rs:122; the semantics ride partially
//! as the revert_called flag of Q3127), Q3132 trimURL (the port is
//! mock-dependent AND its guard is INVERTED relative to the
//! original — the Rust `!has_attribute` early return vs the JS
//! `hasAttribute` early return; the divergence is RECORDED, the
//! witness bin is absent).
//!
//! The leg conventions per port:
//! - can_copy_url / update_copy_url_button / database /
//!   should_prioritize / get_deprioritize_index /
//!   sort_commands_by_priority / handle_urlbar_close / name /
//!   calculate_fuzzy_score / get_priority: PURE — legs EMPTY (the
//!   result IS the observable; the adversarial sets ride the
//!   witness bins — the N/U pins, the SP/GD/SC domains, the P1-P15
//!   scorer set).
//! - format_value_sync: the l10n seam records "l10n-format:<id>"
//!   EXACTLY once per call (the id rides VERBATIM — the FV1/FV3
//!   closure contract).
//! - label_for: the in-crate format composition records
//!   "l10n-format:<id>" ONLY on the MISS (the hit path runs ZERO
//!   legs — the LF2 witness; the cache state rides the RESULT —
//!   the sorted pairs).
//! - get_view_update: the titleStrong format leg records
//!   "l10n-format:<title_l10n>" EXACTLY once (the VU3 seam pin).
//! - add_data_to_lazy: the parse seam records "parse:<data>"
//!   EXACTLY once per call (the D6 one-attempt contract — the
//!   catch does not re-parse); the assign seam records
//!   "assign:<parsed>" ONLY on the success path (the assignment
//!   sits AFTER the parse inside the try — the D2 witness).
//! - register_zen_urlbar_providers: the five seams record in the
//!   CALL order — "get-instance-for-sap:<sap>" (the port-owned
//!   «urlbar» literal pins), "lazy-materialized" (EXACTLY once —
//!   the P21 pin), then per entry "get-provider:<name>" + (the
//!   guard passes) "new:<ctor>" + "register-provider:<provider>"
//!   (the C6 order; the guard asks the NAME, the instantiation
//!   uses the CTOR — the C7 alignment).
//!
//! The RESULT conventions: the value ports answer their Rust return
//! (the bool / the &str / the i64 / the Vec<String> / the
//! CopyUrlButtonEffects -> the {set_disabled, remove_disabled}
//! object); handle_urlbar_close answers the UrlbarCloseUpdate as
//! the 28-field object (the clear_timeout_delay rides the json_f64
//! normalization — the integral floats take the INTEGER lexical
//! form); label_for answers {label, cache} (the sorted pairs — the
//! cache observable); get_view_update answers the four-part object
//! (the AttrValue tag: Text -> the JSON string, Bool -> the JSON
//! boolean — the types distinguish the legs); the VOID ports
//! (add_data_to_lazy / register_zen_urlbar_providers — the JS
//! answers undefined) compare against Value::Null (the about.rs
//! compare_result precedent).
//!
//! The HOST-SIDE stands: the nsIURI object (the presence + the
//! scheme string ride as inputs), the DOM element lookups and
//! attribute writes ("zen-copy-url-button", "disabled", "zen-newtab",
//! "in-urlbar" — the requested effects ride as flags), the gURLBar
//! state machine (the focused flag, the _zenHandleUrlbarClose guard,
//! the setURI/close/updateTextOverflow calls — the recorded
//! outcomes), the three 0 ms timers (always fire — the bodies ride
//! as modeled outcomes), the lazy ES-module getters (the
//! materialized (name, ctor) pairs ride), the ProvidersManager
//! instance, the Services.l10n FFI (the one-hop seam), the
//! Services.obs locale-change clear (the cache shape stays), the
//! caller-owned labels map (a FRESH map starts empty, a
//! PRE-POPULATED map hits — the B089/B040 convention), the JS
//! in-place array mutation (the port CONSUMES the input list and
//! returns the NEW sorted state — the host applies it), the
//! String.prototype.toLowerCase FFI (the scorer tier — the Rust
//! to_lowercase rides the port's own length convention; the
//! UTF-16-vs-chars divergence RECORDED, NOT followed).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};

use crate::zen::urlbar::{
    add_data_to_lazy, calculate_fuzzy_score, can_copy_url, database, format_value_sync,
    get_deprioritize_index, get_priority, get_view_update, handle_urlbar_close, label_for, name,
    register_zen_urlbar_providers, should_prioritize, sort_commands_by_priority,
    update_copy_url_button, AttrValue, UrlbarCloseInput, ViewPart, ViewUpdatePayload,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;

/// The Q3064 canCopyUrl wiring: the guard-before-scheme predicate
/// (JS ZenSiteDataPanel.sys.mjs:430-436 — `if (!uri) { return false; }
/// return uri.scheme.startsWith("http");`). The startsWith "http"
/// PREFIX-not-word ("httpsfoo" TRUE) and CASE-SENSITIVE ("HTTP://x"
/// FALSE) quirks ride RECORDED (probe N8/N9); the guard NEVER reads
/// the scheme (probe N4).
pub(in crate::host::equivalence) fn wire_urlbar_can_copy_url(spec: &TraceSpec) -> Verdict {
    let uri_exists: bool = serde_json::from_value(spec.call["uri_exists"].clone())
        .expect("the urlbar traces carry the uri_exists");
    let scheme: String = serde_json::from_value(spec.call["scheme"].clone())
        .expect("the urlbar traces carry the scheme");
    let observed = Value::Bool(can_copy_url(uri_exists, &scheme));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3051 updateCopyUrlButton wiring: the delegation updater
/// (JS ZenSiteDataPanel.sys.mjs:176-183 — `if (!this.#canCopyUrl
/// (aLocation)) { setAttribute } else { removeAttribute }`). The
/// if/else exclusivity answers EXACTLY ONE flag (probe U5); the
/// set_disabled mirrors the NEGATED canCopyUrl answer for the same
/// facts (the U3/W2 hand-off); the element lookup ("zen-copy-url-
/// button" :177) stays host-side.
pub(in crate::host::equivalence) fn wire_urlbar_update_copy_url_button(
    spec: &TraceSpec,
) -> Verdict {
    let uri_exists: bool = serde_json::from_value(spec.call["uri_exists"].clone())
        .expect("the urlbar traces carry the uri_exists");
    let scheme: String = serde_json::from_value(spec.call["scheme"].clone())
        .expect("the urlbar traces carry the scheme");
    let effects = update_copy_url_button(uri_exists, &scheme);
    let observed = serde_json::json!({
        "set_disabled": effects.set_disabled,
        "remove_disabled": effects.remove_disabled,
    });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3104 database wiring: the VERBATIM state pass-through
/// (JS ZenUBResultsLearner.sys.mjs:51-53 — `get database() { return
/// lazyDatabaseData; }`). The getter performs NO parse, NO
/// clone-transform, NO guard — the injected value rides back
/// unchanged (the DB1-DB4 pins; the add_data_to_lazy sibling WRITES
/// the state through a seam — this side READS it).
pub(in crate::host::equivalence) fn wire_urlbar_database(spec: &TraceSpec) -> Verdict {
    let state: String = serde_json::from_value(spec.call["state"].clone())
        .expect("the urlbar traces carry the state");
    let observed = Value::String(database(state));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3107 shouldPrioritize wiring: the falsy guard + the
/// `!!v && v > 0` answer (JS ZenUBResultsLearner.sys.mjs:86-92). The
/// guard covers null/undefined (None) AND the empty string (both
/// falsy — probe SP1/SP2) WITHOUT a db read (SP7); a MISSING key
/// reads undefined (false), 0 is falsy (false), a negative score is
/// truthy but fails `> 0` (false), a positive wins (true).
pub(in crate::host::equivalence) fn wire_urlbar_should_prioritize(spec: &TraceSpec) -> Verdict {
    let command_id: Option<String> = serde_json::from_value(spec.call["command_id"].clone())
        .expect("the urlbar traces carry the command_id option");
    let db: HashMap<String, i64> =
        serde_json::from_value(spec.call["db"].clone()).expect("the urlbar traces carry the db");
    let observed = Value::Bool(should_prioritize(command_id.as_deref(), &db));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3108 getDeprioritizeIndex wiring: the falsy guard + the
/// negative-score `Math.abs` leg (JS ZenUBResultsLearner
/// .sys.mjs:94-105). The guard answers 1 WITHOUT a db read (GD1); a
/// MISSING key compares `undefined < 0` — false -> 1 (GD2); 0 fails
/// `< 0` -> 1 (GD3); only a NEGATIVE score takes the abs leg
/// (GD4a/b/c); the positive leg answers 1 with the original's own
/// "most likely never run" comment (GD5).
pub(in crate::host::equivalence) fn wire_urlbar_get_deprioritize_index(
    spec: &TraceSpec,
) -> Verdict {
    let command_id: Option<String> = serde_json::from_value(spec.call["command_id"].clone())
        .expect("the urlbar traces carry the command_id option");
    let db: HashMap<String, i64> =
        serde_json::from_value(spec.call["db"].clone()).expect("the urlbar traces carry the db");
    let observed = Value::from(get_deprioritize_index(command_id.as_deref(), &db));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3109 sortCommandsByPriority wiring: the DESCENDING
/// priority sort (JS ZenUBResultsLearner.sys.mjs:112-117 —
/// `commands.sort((a, b) => (db[b.commandId] || 0) -
/// (db[a.commandId] || 0))`). The `||` maps every falsy read
/// (undefined — a missing key — AND 0) to 0 while a negative score
/// stays (SC5/SC6); the sort is STABLE (ES2019 == Rust sort_by —
/// SC4/SC7/SC10); the port CONSUMES the input list and returns the
/// NEW sorted state (the written-state convention — the host
/// applies the JS in-place mutation).
pub(in crate::host::equivalence) fn wire_urlbar_sort_commands_by_priority(
    spec: &TraceSpec,
) -> Verdict {
    let commands: Vec<String> = serde_json::from_value(spec.call["commands"].clone())
        .expect("the urlbar traces carry the commands list");
    let db: HashMap<String, i64> =
        serde_json::from_value(spec.call["db"].clone()).expect("the urlbar traces carry the db");
    let observed = serde_json::json!(sort_commands_by_priority(commands, &db));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3127 handleUrlbarClose wiring: the 93-line close handler
/// (JS ZenUrlbarController.mjs:208-300). The trace carries the 21
/// modeled inputs (the XPCOM/DOM state — the seam inventory of
/// urlbar_close.rs) and the expected side is the 28-field
/// UrlbarCloseUpdate object. The FIDELITY quirk rides: the onSwitch
/// arm's clearSessionData NULLS the prev-urlbar-label field, so the
/// first setURI requires the ELSE arm AND a Some label. The three
/// 0 ms timers always fire — the bodies ride as modeled outcomes
/// (the nested timer behind isFocusedBefore; its owner re-check is
/// the SEPARATE is_owner_nested input — the interference tick). The
/// clear_timeout_delay rides the json_f64 normalization.
pub(in crate::host::equivalence) fn wire_urlbar_handle_urlbar_close(spec: &TraceSpec) -> Verdict {
    #[derive(serde::Deserialize)]
    struct WireCloseInput {
        close_seq: u32,
        on_switch: bool,
        on_element_picked: bool,
        zen_handle_urlbar_close_was_set: bool,
        is_focused_before: bool,
        is_owner: bool,
        is_owner_nested: bool,
        last_tab_exists: bool,
        last_tab_closing: bool,
        last_tab_document_global_exists: bool,
        last_tab_document_global_closed: bool,
        selected_tab_is_last_tab: bool,
        newtab_button_count: usize,
        untrimmed_value: Option<String>,
        had_clear_timeout: bool,
        wait_to_clear: f64,
        prev_urlbar_label: Option<String>,
        selected_tab_exists: bool,
        selected_tab_has_linked_browser: bool,
        selected_tab_closing: bool,
        browser_state_exists: bool,
    }
    let w: WireCloseInput = serde_json::from_value(spec.call["input"].clone())
        .expect("the urlbar traces carry the close input");
    let input = UrlbarCloseInput {
        close_seq: w.close_seq,
        on_switch: w.on_switch,
        on_element_picked: w.on_element_picked,
        zen_handle_urlbar_close_was_set: w.zen_handle_urlbar_close_was_set,
        is_focused_before: w.is_focused_before,
        is_owner: w.is_owner,
        is_owner_nested: w.is_owner_nested,
        last_tab_exists: w.last_tab_exists,
        last_tab_closing: w.last_tab_closing,
        last_tab_document_global_exists: w.last_tab_document_global_exists,
        last_tab_document_global_closed: w.last_tab_document_global_closed,
        selected_tab_is_last_tab: w.selected_tab_is_last_tab,
        newtab_button_count: w.newtab_button_count,
        untrimmed_value: w.untrimmed_value,
        had_clear_timeout: w.had_clear_timeout,
        wait_to_clear: w.wait_to_clear,
        prev_urlbar_label: w.prev_urlbar_label,
        selected_tab_exists: w.selected_tab_exists,
        selected_tab_has_linked_browser: w.selected_tab_has_linked_browser,
        selected_tab_closing: w.selected_tab_closing,
        browser_state_exists: w.browser_state_exists,
    };
    let u = handle_urlbar_close(&input);
    let observed = serde_json::json!({
        "zen_handle_urlbar_close_nulled": u.zen_handle_urlbar_close_nulled,
        "zen_newtab_attribute_removed": u.zen_newtab_attribute_removed,
        "last_tab_visually_selected": u.last_tab_visually_selected,
        "last_tab_cleared": u.last_tab_cleared,
        "newtab_buttons_unmarked": u.newtab_buttons_unmarked,
        "clear_session_data_called": u.clear_session_data_called,
        "last_search_set_to": u.last_search_set_to,
        "clear_timeout_cleared": u.clear_timeout_cleared,
        "clear_timeout_scheduled": u.clear_timeout_scheduled,
        "clear_timeout_delay": json_f64(u.clear_timeout_delay),
        "set_uri_first_called": u.set_uri_first_called,
        "set_uri_first_uri": u.set_uri_first_uri,
        "set_uri_first_due_to_tab_switch": u.set_uri_first_due_to_tab_switch,
        "set_uri_first_is_same_document": u.set_uri_first_is_same_document,
        "revert_called": u.revert_called,
        "zen_urlbar_closed_dispatched": u.zen_urlbar_closed_dispatched,
        "event_detail_on_switch": u.event_detail_on_switch,
        "event_detail_on_element_picked": u.event_detail_on_element_picked,
        "event_detail_close_seq": u.event_detail_close_seq,
        "nested_early_returned": u.nested_early_returned,
        "nested_owner_nulled": u.nested_owner_nulled,
        "view_close_called": u.view_close_called,
        "view_close_element_picked": u.view_close_element_picked,
        "update_text_overflow_called": u.update_text_overflow_called,
        "set_uri_second_called": u.set_uri_second_called,
        "browser_state_fetched": u.browser_state_fetched,
        "browser_state_urlbar_focused_nulled":
            u.browser_state_urlbar_focused_nulled,
        "owner_nulled_in_else": u.owner_nulled_in_else,
    });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3102 registerZenUrlbarProviders wiring: the provider-
/// registration loop (JS ZenUBProvider.sys.mjs:15-24). The five
/// seams record the leg chain in the CALL order: the
/// getInstanceForSap("urlbar") read FIRST UNCONDITIONALLY (the
/// literal is port-owned — the C1/C5 pins; even with EMPTY entries
/// the read + the materialization happen), the lazy materialization
/// EXACTLY once (P21), then per entry get-provider (the guard asks
/// the NAME) -> new (the instantiation uses the CTOR — the C7
/// alignment; the handles DISTINCT) -> register-provider (the C6
/// order; `new` NEVER runs for a present provider). The port is
/// VOID — the JS answers undefined (Value::Null).
pub(in crate::host::equivalence) fn wire_urlbar_register_zen_urlbar_providers(
    spec: &TraceSpec,
) -> Verdict {
    let instance_answer: u64 = spec.call["instance_answer"]
        .as_u64()
        .expect("the urlbar traces carry the instance_answer");
    let entries: Vec<(String, u64)> = serde_json::from_value(spec.call["entries"].clone())
        .expect("the urlbar traces carry the entries pairs");
    let existing: Vec<String> = serde_json::from_value(spec.call["existing"].clone())
        .expect("the urlbar traces carry the existing names");
    let legs = RefCell::new(Vec::new());
    register_zen_urlbar_providers(
        |sap| {
            legs.borrow_mut()
                .push(format!("get-instance-for-sap:{}", sap));
            instance_answer
        },
        || {
            legs.borrow_mut().push("lazy-materialized".to_string());
            entries.clone()
        },
        |_instance, name| {
            legs.borrow_mut().push(format!("get-provider:{}", name));
            if existing.iter().any(|e| e == name) {
                Some(0)
            } else {
                None
            }
        },
        |ctor| {
            legs.borrow_mut().push(format!("new:{}", ctor));
            ctor
        },
        |_instance, provider| {
            legs.borrow_mut()
                .push(format!("register-provider:{}", provider));
        },
    );
    let legs = legs.into_inner();
    let observed = Value::Null;
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3103 addDataToLazy wiring: the JSON-into-state try/catch
/// (JS ZenUBResultsLearner.sys.mjs:15-19). The parse seam records
/// "parse:<data>" EXACTLY once per call (the D6 one-attempt
/// contract — the data rides VERBATIM, D3); the assign seam records
/// "assign:<parsed>" ONLY on the success path (the assignment sits
/// AFTER the parse INSIDE the try — a parse failure skips it
/// ENTIRELY, the state keeps its previous value, D2; the EMPTY
/// catch swallows everything, D4). ANY JSON parses — the schema is
/// a CONVENTION, not a guard (D5). The port is VOID — the JS
/// answers undefined (Value::Null).
pub(in crate::host::equivalence) fn wire_urlbar_add_data_to_lazy(spec: &TraceSpec) -> Verdict {
    let data: String = serde_json::from_value(spec.call["data"].clone())
        .expect("the urlbar traces carry the data");
    let parse_ok: bool = serde_json::from_value(spec.call["parse_ok"].clone())
        .expect("the urlbar traces carry the parse_ok verdict");
    let parsed: String = serde_json::from_value(spec.call["parsed"].clone())
        .expect("the urlbar traces carry the parsed value");
    let legs = RefCell::new(Vec::new());
    add_data_to_lazy(
        &data,
        |d| {
            legs.borrow_mut().push(format!("parse:{}", d));
            if parse_ok {
                Some(parsed.clone())
            } else {
                None
            }
        },
        |p| {
            legs.borrow_mut().push(format!("assign:{}", p));
        },
    );
    let legs = legs.into_inner();
    let observed = Value::Null;
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3082 name wiring: the PURE constant getter (JS
/// ZenUBActionsProvider.sys.mjs:143-145 — `return
/// "ZenUrlbarProviderGlobalActions";`). The 30-char literal rides
/// VERBATIM (the NM1 pin); the sidebar twin answers a DIFFERENT
/// string — cited NAME-ONLY here (the B169/B348 misattribution
/// lesson: a file:line citation would CONFIRM the twin's queue row
/// through this port's doc_cites).
pub(in crate::host::equivalence) fn wire_urlbar_name(spec: &TraceSpec) -> Verdict {
    let observed = Value::String(name().to_string());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3090 calculateFuzzyScore wiring: the fuzzy-match scoring
/// predicate (JS ZenUBActionsProvider.sys.mjs:293-350). PURE over
/// the inputs — no seams. The QUIRKS ride RECORDED (probe P1-P15):
/// the index-0 consecutive collision ("abc"/"ac" -> 54, NOT 34 —
/// P9), the word-boundary +15 (P10/P11), the cumulative 20xn
/// (P7), the penalty cap min(distance-1, 10) (P12), the exact-
/// before-prefix ordering (P6), the case-insensitive compares
/// (P4/P13), the FULL-match gate (a partial -> 0 — P8/P14), the
/// dead queryLen===0 branch (the falsy gate catches "" first — P2,
/// RECORDED not modelled).
pub(in crate::host::equivalence) fn wire_urlbar_calculate_fuzzy_score(spec: &TraceSpec) -> Verdict {
    let target: Option<String> = serde_json::from_value(spec.call["target"].clone())
        .expect("the urlbar traces carry the target option");
    let query: String = serde_json::from_value(spec.call["query"].clone())
        .expect("the urlbar traces carry the query");
    let observed = Value::from(calculate_fuzzy_score(target.as_deref(), &query));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3093 getPriority wiring: the numeric zero, EXACTLY (JS
/// ZenUBActionsProvider.sys.mjs:443-445 — `return 0;`). The
/// boundary-contrast pin: it is NOT 1 (GP5); the i64 shape rides
/// the urlbar-module numeric convention. PURE — no inputs, no
/// seams.
pub(in crate::host::equivalence) fn wire_urlbar_get_priority(spec: &TraceSpec) -> Verdict {
    let observed = Value::from(get_priority());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3099 formatValueSync wiring: the one-hop l10n format seam
/// (JS ZenUBGlobalActions.sys.mjs:347-349 — `return
/// lazy.l10n.formatValueSync(l10nId);`). The seam leg records
/// "l10n-format:<id>" EXACTLY once per call (the FV3 closure
/// contract); the l10n id forwards VERBATIM (FV1); the seam result
/// rides VERBATIM — a PURE pass-through with NO falsy leg (an ""
/// answer rides as "" — FV4; the XUL-escaping family is
/// createValidXULText Q0820 — a DIFFERENT unit, FV6).
pub(in crate::host::equivalence) fn wire_urlbar_format_value_sync(spec: &TraceSpec) -> Verdict {
    let l10n_id: String = serde_json::from_value(spec.call["l10n_id"].clone())
        .expect("the urlbar traces carry the l10n_id");
    let l10n_answer: String = serde_json::from_value(spec.call["l10n_answer"].clone())
        .expect("the urlbar traces carry the l10n_answer");
    let mut legs: Vec<String> = Vec::new();
    let observed = Value::String(format_value_sync(&l10n_id, |id| {
        legs.push(format!("l10n-format:{}", id));
        l10n_answer.clone()
    }));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q3100 labelFor wiring: the cached label lookup (JS
/// ZenUBGlobalActions.sys.mjs:359-368). The module-level
/// `labels = new Map()` (:351) rides as the CALLER-OWNED map (the
/// B089/B040 convention — the trace's initial_labels; a FRESH map
/// starts empty — the miss formats, LF1; a PRE-POPULATED map hits
/// WITHOUT the format leg — LF6). The HIT rides the cached value
/// VERBATIM and the format leg does NOT run (zero legs — LF2/LF4);
/// the MISS composes format_value_sync IN-CRATE (the id rides
/// through BOTH hops verbatim — LF7); the QUIRK: ONLY the truthy
/// results cache (an "" answer is NOT cached — the next call runs
/// the format leg AGAIN, LF3 — the falsy retry). The cache state
/// rides the RESULT (the sorted pairs). The observer clear()-leg
/// (Services.obs — :353) is HOST-SIDE.
pub(in crate::host::equivalence) fn wire_urlbar_label_for(spec: &TraceSpec) -> Verdict {
    let l10n_id: String = serde_json::from_value(spec.call["l10n_id"].clone())
        .expect("the urlbar traces carry the l10n_id");
    let l10n_answer: String = serde_json::from_value(spec.call["l10n_answer"].clone())
        .expect("the urlbar traces carry the l10n_answer");
    let mut labels: HashMap<String, String> =
        serde_json::from_value(spec.call["initial_labels"].clone())
            .expect("the urlbar traces carry the initial_labels");
    let mut legs: Vec<String> = Vec::new();
    let label = label_for(
        &l10n_id,
        |id| {
            legs.push(format!("l10n-format:{}", id));
            l10n_answer.clone()
        },
        &mut labels,
    );
    let mut cache: Vec<(String, String)> = labels.into_iter().collect();
    cache.sort();
    let observed = serde_json::json!({
        "label": label,
        "cache": cache,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// One recorded attribute value — the JS `attributes` object leg
/// carries BOTH the string values (`src`, `dir`) AND the boolean
/// `hidden` truthiness (:177/:181), so the tag maps: Text -> the
/// JSON string, Bool -> the JSON boolean (the types distinguish
/// the legs).
fn urlbar_attr_to_json(value: &AttrValue) -> Value {
    match value {
        AttrValue::Text(text) => Value::String(text.clone()),
        AttrValue::Bool(flag) => Value::Bool(*flag),
    }
}

/// One recorded part of the view update — the textContent leg +
/// the attributes object in literal order (the mirror keeps the
/// INSERTION order — the JS literal order).
fn urlbar_part_to_json(part: &ViewPart) -> Value {
    serde_json::json!({
        "text_content": part.text_content,
        "attributes": part
            .attributes
            .iter()
            .map(|(name, value)| {
                serde_json::json!([name, urlbar_attr_to_json(value)])
            })
            .collect::<Vec<Value>>(),
    })
}

/// The Q3117 getViewUpdate wiring: the sidebar-result view update
/// (JS ZenUBSidebarProvider.sys.mjs:166-184). A PURE
/// literal-builder: the four parts IN THE JS KEY ORDER
/// icon/titleStrong/path/userIcon (VU1). Leg (1) — icon: the `src`
/// attr ONLY, NO textContent key (VU2/VU7). Leg (2) — titleStrong:
/// the textContent = format_value_sync on titleL10n (the AMBIENT
/// cross-file fn composed IN-CRATE — the seam leg records
/// "l10n-format:<title_l10n>" EXACTLY once, VU3) + the dir "ltr"
/// attr; the format-leg result rides VERBATIM even when EMPTY (the
/// leg is NOT re-checked — VU9). Leg (3) — path: the textContent
/// = the verbatim path + dir "ltr" + hidden = !path TRUTHINESS
/// (the EMPTY string is FALSY — VU6). Leg (4) — userIcon: the src
/// and the hidden = !userIcon truthiness (VU8). The parts build
/// INDEPENDENTLY (the icon src does NOT leak into the userIcon).
pub(in crate::host::equivalence) fn wire_urlbar_get_view_update(spec: &TraceSpec) -> Verdict {
    let icon: String = serde_json::from_value(spec.call["icon"].clone())
        .expect("the urlbar traces carry the icon");
    let title_l10n: String = serde_json::from_value(spec.call["title_l10n"].clone())
        .expect("the urlbar traces carry the title_l10n");
    let path: String = serde_json::from_value(spec.call["path"].clone())
        .expect("the urlbar traces carry the path");
    let user_icon: String = serde_json::from_value(spec.call["user_icon"].clone())
        .expect("the urlbar traces carry the user_icon");
    let l10n_answer: String = serde_json::from_value(spec.call["l10n_answer"].clone())
        .expect("the urlbar traces carry the l10n_answer");
    let payload = ViewUpdatePayload {
        icon: &icon,
        title_l10n: &title_l10n,
        path: &path,
        user_icon: &user_icon,
    };
    let mut legs: Vec<String> = Vec::new();
    let update = get_view_update(&payload, |id| {
        legs.push(format!("l10n-format:{}", id));
        l10n_answer.clone()
    });
    let observed = serde_json::json!({
        "icon": urlbar_part_to_json(&update.icon),
        "title_strong": urlbar_part_to_json(&update.title_strong),
        "path": urlbar_part_to_json(&update.path),
        "user_icon": urlbar_part_to_json(&update.user_icon),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
