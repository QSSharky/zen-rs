// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the DOM group 1 adapters
// (src/host/dom_facts.rs): the element/attribute fact tables + the
// write log. The adapters SERVE recorded oracle facts as the seams
// the ports take (the shapes VERIFIED at the call sites — the
// INTEGRATION-6 lesson); these tests witness the wiring END-TO-END:
// adapter -> DONE port -> recorded/expected observable. Witness
// pins: get_element_by_id the miss -> 0 (the null-handle convention
// of the opaque u64 domain — the serialize_seam precedent);
// has_attribute the PRESENCE read (the empty-value attribute is
// PRESENT — the JS distinction); get_attribute the SS7 null-survives
// (absent -> None, NEVER ""); the re-record-null leg REMOVES the
// key; the write log the ORDER + the VERBATIM args (the Option
// value rides — None = the JS null leg); the END-TO-END legs:
// welcome_ops::text_container (the single-seam composition) and
// zen_window_sync::maybe_flush_tab_state (the THREE-leg
// composition — the linked_browser/flush stubs are the harness
// role, the has_attribute leg is the adapter's).

use rewritten_rust::host::dom_facts::{ElementAction, ElementFacts, ElementLog};
use rewritten_rust::zen::sessionstore::zen_window_sync::{
    maybe_flush_tab_state, FlushTabStateOutcome,
};
use rewritten_rust::zen::welcome::text_container;

// --- A. THE READ TABLES ----------------------------------------------------

#[test]
fn element_by_id_hit_and_miss() {
    // The hit leg: the recorded id -> the opaque handle; the MISS
    // leg: 0 (the RECORDED default — the null-handle convention).
    let mut facts = ElementFacts::new();
    facts.record_element_id("zen-welcome-back", 42);
    let seam = facts.get_element_by_id_seam();
    assert_eq!(seam("zen-welcome-back"), 42, "the hit leg");
    assert_eq!(seam("unknown-id"), 0, "the miss leg — 0 RECORDED");
}

#[test]
fn created_element_hit_and_miss() {
    // The createElement domain: the tag -> handle; the miss -> 0.
    let mut facts = ElementFacts::new();
    facts.record_created_element("div", 7);
    let seam = facts.create_element_seam();
    assert_eq!(seam("div"), 7, "the hit leg");
    assert_eq!(seam("span"), 0, "the miss leg — RECORDED");
}

#[test]
fn has_attribute_presence_and_miss() {
    // The PRESENCE read: recorded -> true; absent -> false; the
    // UNRECORDED pair -> false (RECORDED default).
    let mut facts = ElementFacts::new();
    facts.record_attribute(1, "pending", Some("yes"));
    let seam = facts.has_attribute_seam();
    assert!(seam(1, "pending"), "the recorded presence");
    assert!(!seam(1, "other"), "the absent key");
    assert!(!seam(999, "pending"), "the unrecorded handle — false");
}

#[test]
fn attribute_empty_value_is_present() {
    // The JS distinction: present-with-"" is PRESENT (has true,
    // get Some("")) — the table keeps the empty value (the key
    // EXISTS; it is NOT the absent leg).
    let mut facts = ElementFacts::new();
    facts.record_attribute(2, "data-x", Some(""));
    let has = facts.has_attribute_seam();
    let get = facts.get_attribute_seam();
    assert!(has(2, "data-x"), "the empty value IS present");
    assert_eq!(get(2, "data-x").as_deref(), Some(""), "the value rides");
}

#[test]
fn get_attribute_null_survives() {
    // The SS7 precedent: the ABSENT attribute -> None — the JS
    // getAttribute null SURVIVES as None, NEVER "".
    let facts = ElementFacts::new();
    let get = facts.get_attribute_seam();
    assert_eq!(get(5, "missing"), None, "the miss -> None");
    let mut facts2 = ElementFacts::new();
    facts2.record_attribute(5, "present", Some("v"));
    assert_eq!(
        facts2.get_attribute_seam()(5, "absent"),
        None,
        "the sibling absent key -> None"
    );
}

#[test]
fn attribute_rerecord_null_removes() {
    // The re-record semantics: Some REPLACES; None (the oracle
    // null) REMOVES the key — the absence leg.
    let mut facts = ElementFacts::new();
    facts.record_attribute(3, "a", Some("one"));
    facts.record_attribute(3, "a", Some("two"));
    assert_eq!(
        facts.get_attribute_seam()(3, "a").as_deref(),
        Some("two"),
        "the re-record REPLACES"
    );
    facts.record_attribute(3, "a", None);
    assert_eq!(
        facts.get_attribute_seam()(3, "a"),
        None,
        "the null leg REMOVES"
    );
    assert!(!facts.has_attribute_seam()(3, "a"), "the presence gone");
}

#[test]
fn facts_clear_resets() {
    // The reset leg (the next run starts empty).
    let mut facts = ElementFacts::new();
    facts.record_element_id("x", 1);
    facts.record_created_element("div", 2);
    facts.record_attribute(1, "a", Some("v"));
    facts.facts_clear();
    assert_eq!(facts.get_element_by_id_seam()("x"), 0);
    assert_eq!(facts.create_element_seam()("div"), 0);
    assert!(!facts.has_attribute_seam()(1, "a"));
}

// --- B. THE WRITE LOG -------------------------------------------------------

#[test]
fn set_attribute_log_verbatim() {
    // The set leg: the handle + the VERBATIM name + the Option
    // value (None = the JS null leg — the SS7 precedent).
    let log = ElementLog::new();
    let seam = log.set_attribute_seam();
    seam(10, "hidden", Some("true"));
    seam(10, "removed-attr", None);
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::SetAttribute {
                handle: 10,
                name: "hidden".to_owned(),
                value: Some("true".to_owned()),
            },
            ElementAction::SetAttribute {
                handle: 10,
                name: "removed-attr".to_owned(),
                value: None,
            },
        ],
        "the Option value rides; None survives as None"
    );
}

#[test]
fn remove_and_append_child_log_order() {
    // The ORDER is the observable: set, remove, append — the
    // sequence IS what the layer-4 report compares.
    let log = ElementLog::new();
    let set = log.set_attribute_seam();
    let rem = log.remove_attribute_seam();
    let app = log.append_child_seam();
    set(1, "a", Some("b"));
    rem(1, "a");
    app(2, 3);
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::SetAttribute {
                handle: 1,
                name: "a".to_owned(),
                value: Some("b".to_owned()),
            },
            ElementAction::RemoveAttribute {
                handle: 1,
                name: "a".to_owned(),
            },
            ElementAction::AppendChild {
                parent: 2,
                child: 3
            },
        ],
        "the call order IS the observable"
    );
}

#[test]
fn log_clear_resets() {
    let log = ElementLog::new();
    log.append_child_seam()(1, 2);
    assert_eq!(log.actions().len(), 1);
    log.clear();
    assert!(log.actions().is_empty());
}

// --- C. THE END-TO-END COMPOSITIONS -----------------------------------------

#[test]
fn welcome_text_container_end_to_end() {
    // The single-seam composition: the DONE welcome port consumes
    // the adapter seam; the VERBATIM id ("zen-welcome-page-sidebar-
    // content" — the P5b quirk domain rides the PORT) hits the
    // recorded handle.
    let mut facts = ElementFacts::new();
    facts.record_element_id("zen-welcome-page-sidebar-content", 88);
    assert_eq!(text_container(facts.get_element_by_id_seam()), 88);
}

#[test]
fn maybe_flush_tab_state_three_leg_composition() {
    // The THREE-leg composition (zen_window_sync.rs:463): the
    // linked_browser/flush stubs are the harness role (the other
    // domains); the has_attribute leg IS the adapter. Leg 1: the
    // recorded "pending" -> Resolved (the guard); leg 2: the
    // absent attribute -> the flush leg with the stub handle.
    let mut facts = ElementFacts::new();
    facts.record_attribute(9, "pending", Some(""));
    let has = facts.has_attribute_seam();
    let outcome = maybe_flush_tab_state(9, |_tab| Some(555), has, |browser| browser + 1);
    assert_eq!(
        outcome,
        FlushTabStateOutcome::Resolved,
        "the recorded pending -> the guard leg"
    );
    let outcome2 = maybe_flush_tab_state(
        7,
        |_tab| Some(555),
        facts.has_attribute_seam(),
        |browser| browser + 1,
    );
    assert_eq!(
        outcome2,
        FlushTabStateOutcome::Flushed(556),
        "the absent attribute -> the flush leg"
    );
}
