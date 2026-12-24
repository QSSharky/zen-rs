// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SETTINGS-PRIMITIVES cluster wirings — the TEN pub
//! free-function ports across FIVE settings JS files
//! (INTEGRATION-181 — the settings primitive tier of the DONE
//! rows):
//! - windowURL Q2165 / windowType Q2166 (ZenSettings.sys.mjs :16/:20
//!   — settings/lib.rs :75/:84 — the constant getters; the 73-char
//!   chrome URL and the 12-char type token ride VERBATIM).
//! - isToggle Q2171 (ZenSettingsWindow.mjs :38 — settings/lib.rs
//!   :91 — the byte-exact "moz-toggle" comparison; NO trim, NO case
//!   folding).
//! - commit Q2175 (ZenSettingsWindow.mjs :93 — settings/window_ops.rs
//!   :59 — the three-branch control-value selector; the
//!   CommittedValue enum :20 tags the JS string|boolean domain
//!   DIVERGENCE; the MISSING-prefOff leg answers the JS undefined —
//!   the Undefined variant — QUIRK, recorded, NOT fixed; the EMPTY
//!   prefOn is Text("") — the distinct leg, probe M8).
//! - words Q2212 / matches Q2219 / isHiddenWithin Q2221
//!   (ZenSettingsFilter.mjs :52/:154/:165 — settings/lib.rs
//!   :137/:148/:185 — the filter trio: the lower-seam splitter (the
//!   spec-level \s set — U+0085/U+200B NOT members, the Rust
//!   char::is_whitespace divergence recorded, NOT followed), the
//!   plain substring conjunction, the guard-before-body hidden walk).
//! - setDisabled Q2238 (ZenSettingsGeneral.mjs :346 — settings/lib.rs
//!   :154 — the write-forward closure; the DOM write stays host-side).
//! - onPaneShown Q2244 / triggerDisplay Q2246 (ZenSettingsLinks.mjs
//!   :45/:67 — settings/links_ops.rs :123/:43 — the VERBATIM
//!   pane-id gate; the accelerator display string (the Mac glyphs
//!   ride the port's ESCAPE form; the single-"shift" Latin case on
//!   BOTH platforms; the OWN-KEYS guard — the JS `in`
//!   prototype-chain quirk recorded, NOT mirrored).
//!
//! The wire prefix settings_* is FREE for these TEN keys (verified
//! against the dispatch registry — 0 collisions; the occupied
//! neighbours: settings_shortcuts_* (6, INTEGRATION-180) +
//! zen_settings_* (13, INTEGRATION-178) +
//! routing_open_space_routing_settings).
//!
//! The leg conventions per port:
//! - window_url / window_type / is_toggle / commit / matches /
//!   is_hidden_within / trigger_display: PURE — legs EMPTY (the
//!   result IS the observable; the adversarial lookalikes ride the
//!   witness bins — the 7-Variant constant sets, the M pins, the
//!   T pins).
//! - words: the lower seam records "lower:<raw>" EXACTLY once per
//!   call (the closure contract — the port calls lower(input)
//!   EXACTLY once with the RAW value; the split/filter legs are the
//!   port's own).
//! - set_disabled: the write seam records "set-list-disabled:<true|
//!   false>" EXACTLY once (the passthrough — the :349 initial-lock
//!   and :357 render-tail shapes).
//! - on_pane_shown: the update seam records "update-links" ONLY on
//!   the VERBATIM "links" pane (the == guard — case-SENSITIVE, NO
//!   trim, NO contains; every other pane answers silently).
//!
//! The RESULT conventions: the value ports answer their Rust return
//! (the constant &str / the bool / the Vec<String> / the
//! Option<String>); the commit port answers the CommittedValue enum
//! mapped to the JSON domain (Text -> the string, Flag -> the bool,
//! Undefined -> Value::Null — the JS undefined leg); the VOID ports
//! (set_disabled / on_pane_shown — the JS answers undefined) compare
//! against Value::Null (the about.rs compare_result precedent).
//!
//! The HOST-SIDE stands: the DOM element reads (localName / value /
//! dataset / pressed / hidden / the parentNode chain — the chain
//! rides as (hidden, is_ancestor) pairs in visit order, the
//! ancestor INCLUDED as the final pair when reached), the
//! #updateLinks DOM body, the list.disabled write and the
//! String.prototype.toLowerCase FFI (the words tier — the Rust
//! to_lowercase rides the seam).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use crate::zen::settings::links_ops::{on_pane_shown, trigger_display};
use crate::zen::settings::window_ops::{commit, CommittedValue};
use crate::zen::settings::{
    is_hidden_within, is_toggle, matches, set_disabled, window_type, window_url, words,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

/// The Q2165 windowURL wiring: the constant getter (JS
/// ZenSettings.sys.mjs:16-18 — `return SETTINGS_WINDOW_URL;`). The
/// 73-char chrome URL rides VERBATIM (the no-state pin — the getter
/// IS the constant; the adversarial lookalikes never equal it — the
/// 7-Variant witness set).
pub(in crate::host::equivalence) fn wire_settings_window_url(spec: &TraceSpec) -> Verdict {
    let observed = Value::String(window_url().to_string());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2166 windowType wiring: the constant getter (JS
/// ZenSettings.sys.mjs:20-22 — `return SETTINGS_WINDOW_TYPE;`). The
/// 12-char "Zen:Settings" token rides VERBATIM (the window-manager
/// enumerator argument; the case variants never equal it).
pub(in crate::host::equivalence) fn wire_settings_window_type(spec: &TraceSpec) -> Verdict {
    let observed = Value::String(window_type().to_string());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2171 isToggle wiring: the byte-exact localName comparison
/// (JS ZenSettingsWindow.mjs:38-40 — `return this.element.localName
/// == "moz-toggle";`). NO trim, NO case folding (the near-match
/// witness set — the P4/P5 shape).
pub(in crate::host::equivalence) fn wire_settings_is_toggle(spec: &TraceSpec) -> Verdict {
    let element_local_name: String =
        serde_json::from_value(spec.call["element_local_name"].clone())
            .expect("the settings traces carry the element_local_name");
    let observed = Value::Bool(is_toggle(&element_local_name));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2175 commit wiring: the three-branch control-value selector
/// (JS ZenSettingsWindow.mjs:93-104). The legs ride the HOST seams
/// (the port never reads the element or the dataset): is_toggle /
/// element_value / dataset_has_pref_on / pressed / pref_on /
/// pref_off. The CommittedValue enum maps to the JSON domain:
/// Text -> the string, Flag -> the bool, Undefined -> Value::Null —
/// the MISSING-prefOff QUIRK leg (:99-100, recorded, NOT fixed);
/// the EMPTY prefOn is Text("") — the distinct leg (probe M8).
pub(in crate::host::equivalence) fn wire_settings_commit(spec: &TraceSpec) -> Verdict {
    let is_tog: bool = serde_json::from_value(spec.call["is_toggle"].clone())
        .expect("the settings traces carry the is_toggle");
    let element_value: String = serde_json::from_value(spec.call["element_value"].clone())
        .expect("the settings traces carry the element_value");
    let dataset_has_pref_on: bool =
        serde_json::from_value(spec.call["dataset_has_pref_on"].clone())
            .expect("the settings traces carry the dataset_has_pref_on");
    let pressed: bool = serde_json::from_value(spec.call["pressed"].clone())
        .expect("the settings traces carry the pressed");
    let pref_on: String = serde_json::from_value(spec.call["pref_on"].clone())
        .expect("the settings traces carry the pref_on");
    let pref_off: Option<String> = serde_json::from_value(spec.call["pref_off"].clone())
        .expect("the settings traces carry the pref_off option");
    let observed = match commit(
        is_tog,
        &element_value,
        dataset_has_pref_on,
        pressed,
        &pref_on,
        pref_off.as_deref(),
    ) {
        // Text -> the JSON string side (the element value / the
        // dataset prefOn / the dataset prefOff).
        CommittedValue::Text(value) => Value::String(value),
        // Flag -> the JSON boolean side (the pressed state).
        CommittedValue::Flag(value) => Value::Bool(value),
        // Undefined -> the JS undefined leg (the MISSING-prefOff
        // QUIRK — Value::Null, recorded, NOT fixed).
        CommittedValue::Undefined => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2212 words wiring: the lower-seam splitter (JS
/// ZenSettingsFilter.mjs:52-54 — `this.#input.value.toLowerCase().
/// split(/\s+/).filter(Boolean)`). The lower seam receives the RAW
/// value EXACTLY once (the closure contract — the witness pin); the
/// Rust to_lowercase rides the seam (the String.prototype
/// .toLowerCase FFI shape); the split/filter legs are the port's
/// own (the spec-level \s set — U+0085/U+200B NOT members).
pub(in crate::host::equivalence) fn wire_settings_words(spec: &TraceSpec) -> Verdict {
    let input_value: String = serde_json::from_value(spec.call["input_value"].clone())
        .expect("the settings traces carry the input_value");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let observed: Value = words(&input_value, move |raw: &str| {
        // JS: the lower seam fires EXACTLY once with the RAW value
        // (the closure contract — the M-pin shape); the leg records
        // the raw token (the witness capture).
        l.borrow_mut().push(format!("lower:{raw}"));
        raw.to_lowercase()
    })
    .into_iter()
    .map(Value::String)
    .collect();
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2219 matches wiring: the plain substring conjunction (JS
/// ZenSettingsFilter.mjs:154-156 — `words.every(word =>
/// text.includes(word))`). Case-SENSITIVE both sides; the empty
/// list is vacuously true; regex metacharacters are LITERAL
/// substrings (includes, not regex).
pub(in crate::host::equivalence) fn wire_settings_matches(spec: &TraceSpec) -> Verdict {
    let text: String = serde_json::from_value(spec.call["text"].clone())
        .expect("the settings traces carry the text");
    let word_list: Vec<String> = serde_json::from_value(spec.call["words"].clone())
        .expect("the settings traces carry the words");
    let word_refs: Vec<&str> = word_list.iter().map(String::as_str).collect();
    let observed = Value::Bool(matches(&text, &word_refs));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2221 isHiddenWithin wiring: the guard-before-body hidden
/// walk (JS ZenSettingsFilter.mjs:165-171). The chain rides as
/// (hidden, is_ancestor) pairs in visit order — the ancestor
/// INCLUDED as the final pair when reached (the DOM walk is
/// host-side; the decision logic — guard order, hidden check, stop
/// — is the port's). The ancestor's OWN hidden is NEVER read (the
/// guard fires first — probe H3/H4/H7).
pub(in crate::host::equivalence) fn wire_settings_is_hidden_within(spec: &TraceSpec) -> Verdict {
    let chain: Vec<(bool, bool)> = serde_json::from_value(spec.call["chain"].clone())
        .expect("the settings traces carry the chain pairs");
    let observed = Value::Bool(is_hidden_within(&chain));
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2238 setDisabled wiring: the write-forward closure (JS
/// ZenSettingsGeneral.mjs:346-348 — the closure forwards its
/// argument to the list.disabled write; the write itself is
/// host-side). The seam records the forwarded value EXACTLY once
/// (the passthrough — the :349 initial-lock and :357 render-tail
/// shapes).
pub(in crate::host::equivalence) fn wire_settings_set_disabled(spec: &TraceSpec) -> Verdict {
    let disabled: bool = serde_json::from_value(spec.call["disabled"].clone())
        .expect("the settings traces carry the disabled");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    set_disabled(disabled, move |value: bool| {
        // JS: the write seam records the forwarded value verbatim
        // (the true/false token — the witness capture).
        l.borrow_mut().push(format!(
            "set-list-disabled:{}",
            if value { "true" } else { "false" }
        ));
    });
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2244 onPaneShown wiring: the settings-links pane
/// dispatcher (JS ZenSettingsLinks.mjs:45-49 — `if (pane ==
/// "links") { this.#updateLinks(); }`). The VERBATIM pane-id "links"
/// gates the update seam — EXACT == (case-SENSITIVE, NO trim, NO
/// contains — probes P4/P5/P6); every other pane answers silently.
/// The #updateLinks DOM body stays host-side.
pub(in crate::host::equivalence) fn wire_settings_on_pane_shown(spec: &TraceSpec) -> Verdict {
    let pane: String = serde_json::from_value(spec.call["pane"].clone())
        .expect("the settings traces carry the pane");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    on_pane_shown(&pane, move || {
        // JS: the update seam fires ONLY on the VERBATIM "links"
        // pane (the == guard; the leg records the update).
        l.borrow_mut().push("update-links".to_string());
    });
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2246 triggerDisplay wiring: the accelerator display string
/// (JS ZenSettingsLinks.mjs:67-82). The Mac glyphs ride the PORT's
/// ESCAPE form (the literals never appear in the wire source — the
/// deepscan lesson); the single-"shift" case answers "Shift" in
/// LATIN letters on BOTH platforms; the unknown key answers None
/// (the JS null); the OWN-KEYS guard (the JS `in` prototype-chain
/// quirk recorded, NOT mirrored — probe T13).
pub(in crate::host::equivalence) fn wire_settings_trigger_display(spec: &TraceSpec) -> Verdict {
    let value: String = serde_json::from_value(spec.call["value"].clone())
        .expect("the settings traces carry the value");
    let is_mac: bool = serde_json::from_value(spec.call["is_mac"].clone())
        .expect("the settings traces carry the is_mac");
    let observed = trigger_display(&value, is_mac).map_or(Value::Null, Value::String);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}
