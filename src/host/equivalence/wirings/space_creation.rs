// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SPACE-CREATION family wirings —
//! src/zen/spaces/ZenSpaceCreation.mjs (470 lines): the
//! workspace-creation custom element (nsZenWorkspaceCreation).
//! Slice 1 (INTEGRATION-179): the EIGHT pub ports of the family
//! DONE-tier (elementsToDisable Q2593 / workspaceId Q2595 /
//! previousWorkspaceId Q2596 / connectedMoveCallback Q2601 /
//! currentProfile setter Q2609 + getter Q2610 / onProfileCommand
//! Q2611 / onProfilePopupCommand Q2613). The SIXTEEN NS rows stay
//! layer 5, UNTOUCHED (markup Q2594 / elementsToAnimate Q2597 /
//! spaceSwitchDuration Q2598 / dimUrlbar Q2599 / restoreUrlbar
//! Q2600 / connectedCallback Q2602 / addEventListener Q2603 +
//! Q2604 / disconnectedCallback Q2605 / onCreateButtonCommand
//! Q2606 / onCancelButtonCommand Q2607 / onIconCommand Q2608 /
//! onProfilePopupShowing Q2612 / finishSetup Q2614 /
//! handleZenWorkspacesChange Q2615 / cleanup Q2616). The ports
//! live in src/zen/spaces/space_creation.rs (:26/:62/:75/:99/
//! :127/:144/:171 — 196 lines; B362 + B373) +
//! src/zen/spaces/workspace_creation.rs (:17 — 19 lines; the
//! ElementMoveDisposition empty contract). The wire prefix
//! space_creation_* is FREE (verified against the registry — no
//! collision; the second verification ran against the dispatch
//! table — 0 keys).
//!
//! The leg conventions per port:
//! - elements_to_disable: PURE builder — legs EMPTY (the result
//!   array IS the observable; the fresh-Vec per call + uniqueness
//!   + prefix composition ride the witness bin — probes E1-E9).
//! - workspace_id / previous_workspace_id: the get_attribute seam
//!   records "get:<name>" — the name the PORT supplies (VERBATIM
//!   in the port — probes A1/A1b/A3/A3c); the seam looks the name
//!   up in the host attribute table (a WRONG name MISSES — the
//!   observable diverges); the seam fires EXACTLY once (the
//!   single getAttribute — A5-shape).
//! - set_current_profile: the set_input_label seam records
//!   "label:<name>" — the label write FIRES FIRST (probe P1) and
//!   fires EXACTLY once (the id write is the RETURN — no seam).
//! - current_profile: the stored-value read (identity) — legs
//!   EMPTY (no seams — the B128 honest shape).
//! - on_profile_command: the open_popup seam records
//!   "open-popup:<anchor>|<position>" — the position «after_start»
//!   lives VERBATIM in the port (probe C1); the anchor rides
//!   byte-identical (C1b/C2/C2b — the 0 and u64::MAX edges).
//! - on_profile_popup_command: the THREE-seam chain records
//!   "get:data-usercontextid" -> "parse:<raw>" -> "label:<item>"
//!   (probe C11 order); the parse seam NEVER fires on the absent
//!   attribute (C6 — the early return); the parse FIRES on the
//!   empty string but NaN-guards (C8 — the C6 contrast); «0» -> 0
//!   FIRES the setter (C9 — the falsy trap).
//! - connected_move_callback: the EMPTY method (:154 — no base
//!   behavior, nothing performed) — the disposition leg
//!   "disposition:no-base-behavior" records the observed contract
//!   (the repeated-stability pin — the x5 loop).
//!
//! The RESULT conventions: the value ports answer their Rust
//! return (the array / the Option<String> / the written-state id /
//! the stored id / the parsed id); the VOID ports (the JS answers
//! undefined) compare against Value::Null (on_profile_command /
//! connected_move_callback — the about.rs compare_result precedent).
//!
//! The HOST-SIDE stands: the element attributes (the
//! get_attribute table), the inputProfile label element, the
//! profilesPopup receiver (the B372 gBrowser.* precedent), the
//! stored _profileId field and the parseInt host parser (the
//! js_parse_int_seam helper — the tab_switch.rs js_parse_int
//! sibling domain; the radix-less «0x»-hex sniff and the f64-range
//! digit strings recorded, NOT modelled — the decimal trace
//! domain).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use crate::zen::spaces::{
    connected_move_callback, current_profile, elements_to_disable, on_profile_command,
    on_profile_popup_command, previous_workspace_id, set_current_profile, workspace_id,
    ElementMoveDisposition,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The parseInt mirror — the HOST-side JS-faithful decimal parser
/// for the popup-command seam (the B371 parse_float-seam
/// precedent; the popup-bin parse_seam is the witness contract
/// model). Leading-whitespace skip, the optional sign, the decimal
/// digit body; None = the JS NaN (no digits — or the digit string
/// beyond the i64 range). The tab_switch.rs js_parse_int sibling
/// records the SAME domain divergences: the radix-less «0x»-hex
/// sniff and the f64-range digit strings are NOT modelled (the
/// realistic user-context ids are far below i64::MAX — the decimal
/// trace domain).
fn js_parse_int_seam(raw: &str) -> Option<i64> {
    let trimmed = raw.trim_start();
    let bytes = trimmed.as_bytes();
    let mut index = 0;
    let mut negative = false;
    if bytes.first() == Some(&b'+') {
        index = 1;
    } else if bytes.first() == Some(&b'-') {
        negative = true;
        index = 1;
    }
    let start = index;
    while let Some(&byte) = bytes.get(index) {
        if !byte.is_ascii_digit() {
            break;
        }
        index += 1;
    }
    if index == start {
        return None;
    }
    let digits = &trimmed[start..index];
    let parsed: i64 = digits.parse().ok()?;
    Some(if negative { -parsed } else { parsed })
}

/// The Q2593 elements_to_disable wiring: the static command-ID
/// list (JS :27-36 — the static getter). PURE builder — legs
/// EMPTY (the result array IS the observable: the SIX VERBATIM
/// command IDs in the original order — probe E2; the fresh-Vec
/// per call + uniqueness + prefix composition ride the witness
/// bin — probes E1-E9). The static convention is DROPPED (the
/// B171 free-fn precedent).
pub(in crate::host::equivalence) fn wire_space_creation_elements_to_disable(
    spec: &TraceSpec,
) -> Verdict {
    // JS: return [ the six VERBATIM IDs ]; — the port answers the
    // fresh caller-owned Vec; the wire renders it as the JSON array.
    let ids = elements_to_disable();
    let observed: Value = ids
        .into_iter()
        .map(|id| Value::String(id.to_string()))
        .collect();
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, observed),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2595 workspace_id wiring: the element attribute probe
/// (JS :79-81 — `this.getAttribute("workspace-id")`). The
/// attribute name is VERBATIM and lives IN the port (the B115
/// literal precedent); the wire's get_attribute seam records
/// "get:<name>" (the name capture — probe A1/A1b) and looks it up
/// in the host attribute table (a wrong name MISSES — the
/// observable diverges). The EMPTY-STRING value is VALID (the
/// presence distinction keeps — probe A4); the absent attribute
/// answers null (A2). The seam fires EXACTLY once (the single
/// getAttribute).
pub(in crate::host::equivalence) fn wire_space_creation_workspace_id(spec: &TraceSpec) -> Verdict {
    let attrs: BTreeMap<String, String> = serde_json::from_value(spec.call["attributes"].clone())
        .expect("the space_creation traces carry the attributes table");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let observed = workspace_id(move |name: &str| {
        // JS: return this.getAttribute("workspace-id"); — the name
        // VERBATIM rides into the leg (probe A1 capture); the host
        // table answers null when absent (A2).
        l.borrow_mut().push(format!("get:{name}"));
        attrs.get(name).cloned()
    });
    let result = observed.map_or(Value::Null, Value::String);
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2596 previous_workspace_id wiring: the HOMOGENEOUS
/// sibling attribute probe (JS :83-85 — the SAME getAttribute
/// shape, name-only). The name «previous-workspace-id» VERBATIM
/// (probe A3/A3c); the sibling leg: this port does NOT read
/// «workspace-id» (the independence pin — the name log carries
/// the single read). The legs and the result rules match the
/// workspace_id wiring one-for-one (the family-pair precedent —
/// the accessors bin shares both).
pub(in crate::host::equivalence) fn wire_space_creation_previous_workspace_id(
    spec: &TraceSpec,
) -> Verdict {
    let attrs: BTreeMap<String, String> = serde_json::from_value(spec.call["attributes"].clone())
        .expect("the space_creation traces carry the attributes table");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let observed = previous_workspace_id(move |name: &str| {
        // JS: return this.getAttribute("previous-workspace-id"); —
        // the name VERBATIM (probe A3 name-capture).
        l.borrow_mut().push(format!("get:{name}"));
        attrs.get(name).cloned()
    });
    let result = observed.map_or(Value::Null, Value::String);
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2609 set_current_profile wiring: the profile setter
/// (JS :329-332). The label write FIRES FIRST (:330 — the
/// set_input_label seam records "label:<name>", EXACTLY once —
/// probe P1/P1b); the id write (:331) is the INTERNAL state — the
/// WRITTEN-STATE return: the port answers the id (the B361
/// convention — the host stores it). The id domain i64: 0 is a
/// VALID write (the falsy trap — probe P2); the empty name is
/// valid (P4 — :330 unconditional).
pub(in crate::host::equivalence) fn wire_space_creation_set_current_profile(
    spec: &TraceSpec,
) -> Verdict {
    let profile_name = spec.call["profile_name"]
        .as_str()
        .expect("the space_creation traces carry the profile_name operand");
    let profile_id: i64 = serde_json::from_value(spec.call["profile_id"].clone())
        .expect("the space_creation traces carry the profile_id operand");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let observed = set_current_profile(profile_name, profile_id, move |label: &str| {
        // JS: this.inputProfile.label = profile.name; — the write
        // fires FIRST (probe P1); the name rides VERBATIM (P1b).
        l.borrow_mut().push(format!("label:{label}"));
    });
    let result = Value::from(observed);
    let observed_legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2610 current_profile wiring: the profile getter (JS
/// :334-336 — the _profileId read). The honest Rust shape is the
/// STORED-VALUE read (identity — the element state is host-side;
/// the B128 attribution note: the getter-port attribution is the
/// cosmetic artifact, the DONE honest). Legs EMPTY (no seams —
/// the port touches nothing). The Option<i64> shape records the
/// UNDEFINED-INITIALIZATION quirk (probe P5 — the field has NO
/// class initializer); 0 is a VALID stored id (P6b — the falsy
/// trap).
pub(in crate::host::equivalence) fn wire_space_creation_current_profile(
    spec: &TraceSpec,
) -> Verdict {
    let stored: Option<i64> = serde_json::from_value(spec.call["stored_profile_id"].clone())
        .expect("the space_creation traces carry the stored_profile_id operand");
    let observed = current_profile(stored);
    let result = observed.map_or(Value::Null, Value::from);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q2611 on_profile_command wiring: the popup opener (JS
/// :338-340 — `this.profilesPopup.openPopup(event.target,
/// "after_start")`). The anchor (event.target — host-extract)
/// rides as u64 byte-identical (probe C1b/C2/C2b — the 0 and the
/// u64::MAX edges); the position «after_start» is VERBATIM and
/// lives IN the port (the B115 literal precedent — probe C1); the
/// receiver (this.profilesPopup) is implicit in the host closure
/// (the B372 gBrowser.* precedent). The seam records
/// "open-popup:<anchor>|<position>" — EXACTLY once per call
/// (C1c/C3 — the single openPopup). The VOID result compares
/// against Value::Null (the JS method answers undefined).
pub(in crate::host::equivalence) fn wire_space_creation_on_profile_command(
    spec: &TraceSpec,
) -> Verdict {
    let anchor: u64 = serde_json::from_value(spec.call["anchor"].clone())
        .expect("the space_creation traces carry the anchor operand");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    on_profile_command(anchor, move |a: u64, position: &str| {
        // JS: this.profilesPopup.openPopup(event.target,
        // "after_start"); — the anchor + the VERBATIM position ride
        // into the leg (probe C1).
        l.borrow_mut().push(format!("open-popup:{a}|{position}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2613 on_profile_popup_command wiring: the menu-item
/// profile chooser (JS :358-369). The THREE-seam chain: the get
/// «data-usercontextid» (:359-361 — the name VERBATIM) -> the
/// parseInt seam (the host js_parse_int_seam — the B371
/// parse_float-seam precedent) -> the isNaN guard (:362-364 — the
/// EARLY return, the setter SILENT) -> the INTERNAL delegation to
/// set_current_profile (:365-368 — the B367 precedent; the
/// written-state return propagates). The leg order
/// get -> parse -> label (probe C11). The absent attribute: the
/// parse NEVER fires (C6 — parseInt(null) = NaN; the observable
/// identical). The empty string: the parse FIRES but NaN-guards
/// (C8 — the C6 contrast). «0» -> 0 FIRES the setter (C9 — the
/// falsy trap; isNaN(0) = false). The item label
/// (event.target.label) rides as item_label (host-extract).
pub(in crate::host::equivalence) fn wire_space_creation_on_profile_popup_command(
    spec: &TraceSpec,
) -> Verdict {
    let item_label = spec.call["item_label"]
        .as_str()
        .expect("the space_creation traces carry the item_label operand");
    let attribute_value: Option<String> =
        serde_json::from_value(spec.call["attribute_value"].clone())
            .expect("the space_creation traces carry the attribute_value operand");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let l = legs.clone();
    let l2 = legs.clone();
    let l3 = legs.clone();
    let observed = on_profile_popup_command(
        item_label,
        move |name: &str| {
            // JS: event.target.getAttribute("data-usercontextid") —
            // the name VERBATIM rides into the leg (probe C11); the
            // host table answers the recorded value (null = absent
            // — the C6 early-return leg).
            l.borrow_mut().push(format!("get:{name}"));
            attribute_value.clone()
        },
        move |raw: &str| {
            // The parse seam — the HOST runs the JS-faithful parser
            // (js_parse_int_seam); the leg records the parse FIRING
            // with the raw string (the C6/C8 contrast — the absent
            // attribute never reaches this seam).
            l2.borrow_mut().push(format!("parse:{raw}"));
            js_parse_int_seam(raw)
        },
        move |label: &str| {
            // JS: this.currentProfile = { id, name: event.target.
            // label }; — the INTERNAL delegation fires the label
            // write (probe C11 — the third leg).
            l3.borrow_mut().push(format!("label:{label}"));
        },
    );
    let result = observed.map_or(Value::Null, Value::from);
    let observed_legs: Vec<String> = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed_legs),
    ]))
}

/// The Q2601 connected_move_callback wiring: the EMPTY lifecycle
/// method (JS :154 — `connectedMoveCallback() {}`: no base
/// behavior, no state change, nothing performed). The port
/// (workspace_creation.rs :17 — the ElementMoveDisposition empty
/// contract) answers NoBaseBehavior; the wire records the
/// observed disposition as the leg "disposition:no-base-behavior"
/// (the repeated-stability pin — the x5 loop) and the result
/// compares against Value::Null (the JS method answers undefined).
/// No parameters — no injection surface (the type-level guarantee
/// — the security pin).
pub(in crate::host::equivalence) fn wire_space_creation_connected_move_callback(
    spec: &TraceSpec,
) -> Verdict {
    let calls: u64 = serde_json::from_value(spec.call["calls"].clone())
        .expect("the space_creation traces carry the calls count");
    let mut observed: Vec<String> = Vec::new();
    for _ in 0..calls {
        // JS: connectedMoveCallback() {} — the empty method; the
        // disposition leg records the observed contract value (the
        // single-variant enum — no other behavior can masquerade).
        match connected_move_callback() {
            ElementMoveDisposition::NoBaseBehavior => {
                observed.push("disposition:no-base-behavior".to_string());
            }
        }
    }
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
