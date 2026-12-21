// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the query domain adapter
// (src/host/query_facts.rs): the actor-transport query facts +
// fire log. The adapter SERVES recorded oracle facts as the seams
// the ports take (the shapes VERIFIED at the call sites — the
// INTEGRATION-6 lesson); these tests witness the wiring
// END-TO-END: adapter -> DONE port -> recorded/expected
// observable. Witness fixtures ride the probe/batch records (the
// trace-gap role — the layer-4 oracle comparison is the
// authority).

use rewritten_rust::host::query_facts::{QueryAction, QueryFacts, QueryLog};
use rewritten_rust::zen::boosts::{
    get_zap_selectors, on_inspector_button_pressed, on_picker_button_pressed,
    on_update_picker_button_visual, on_update_zap_button_visual,
};

// --- A. THE FACT TABLES ------------------------------------------------------

#[test]
fn unit_mode_enabled_table() {
    // The (&str)-bool table: the recorded topic answers + the
    // MISS domain (false — the RECORDED default; a miss is a
    // trace gap).
    let mut facts = QueryFacts::new();
    facts.record_mode_enabled("ZenBoost:SelectorPickerModeEnabled", true);
    {
        let seam = facts.mode_enabled_seam();
        assert!(
            seam("ZenBoost:SelectorPickerModeEnabled"),
            "the recorded true"
        );
        assert!(
            !seam("ZenBoost:UnknownTopic"),
            "the MISS -> false (RECORDED)"
        );
    }
    // The re-record REPLACES.
    facts.record_mode_enabled("ZenBoost:SelectorPickerModeEnabled", false);
    assert!(
        !facts.mode_enabled_seam()("ZenBoost:SelectorPickerModeEnabled"),
        "the re-record REPLACES"
    );
}

#[test]
fn unit_zap_mode_table() {
    // The (str, str)-bool table: the (topic, mode) pairs + the
    // MISS domain (false).
    let mut facts = QueryFacts::new();
    facts.record_zap_mode("ZenBoost:ZapModeEnabled", "zap", true);
    facts.record_zap_mode("ZenBoost:ZapModeAny", "focus", true);
    let seam = facts.zap_mode_seam();
    assert!(seam("ZenBoost:ZapModeEnabled", "zap"), "the recorded pair");
    assert!(seam("ZenBoost:ZapModeAny", "focus"), "the recorded pair");
    assert!(
        !seam("ZenBoost:ZapModeEnabled", "focus"),
        "the cross MISS -> false"
    );
    assert!(
        !seam("ZenBoost:ZapModeAny", "zap"),
        "the cross MISS -> false"
    );
    assert!(
        !seam("ZenBoost:Unknown", "zap"),
        "the MISS -> false (RECORDED)"
    );
}

#[test]
fn unit_zap_selectors_table() {
    // The (str, str)-u64 table: the recorded handle answers + the
    // MISS domain (0 — the null-handle convention).
    let mut facts = QueryFacts::new();
    facts.record_zap_selectors("ZenBoost:GetZapSelectors", "zen.example", 77);
    let seam = facts.zap_selectors_seam();
    assert_eq!(
        seam("ZenBoost:GetZapSelectors", "zen.example"),
        77,
        "the recorded handle"
    );
    assert_eq!(
        seam("ZenBoost:GetZapSelectors", "other.example"),
        0,
        "the MISS -> 0"
    );
    assert_eq!(
        seam("ZenBoost:Unknown", "zen.example"),
        0,
        "the MISS -> 0 (RECORDED)"
    );
}

// --- B. THE FIRE LOG ----------------------------------------------------------

#[test]
fn unit_log_fire_forms_merge() {
    // The MERGE by the JS method: the ()-form BARE (topic None —
    // the port carries NO literal, the RECORDED trace gap) AND the
    // (&str)-form (the topic VERBATIM) -> the SAME QueryFired
    // action; the ORDER is the observable; the reset leg.
    let log = QueryLog::new();
    log.send_query_bare_seam()();
    log.send_query_seam()("ZenBoost:TogglePickerMode");
    assert_eq!(
        log.actions(),
        vec![
            QueryAction::QueryFired { topic: None },
            QueryAction::QueryFired {
                topic: Some("ZenBoost:TogglePickerMode".to_owned()),
            },
        ],
        "BOTH port shapes -> the SAME action; the bare leg -> None"
    );
    log.clear();
    assert!(log.actions().is_empty(), "the clear resets the log");
}

// --- C. THE END-TO-END COMPOSITIONS --------------------------------------------

#[test]
fn on_update_picker_button_visual_end_to_end() {
    // The END-TO-END composition (boosts/editor_ops.rs:307 —
    // onUpdatePickerButtonVisual, Q0477 DONE): the THREE legs —
    // the get leg (the id literal «zen-boost-css-picker» VERBATIM)
    // + the query leg (the topic «ZenBoost:SelectorPickerModeEnabled»
    // VERBATIM; the ANSWERED query) + the set leg (the attribute
    // «enabled» + the «true»/«false» STRINGS — NOT bools — probe
    // P2 typeof-string domain). The get/set legs ride the probe
    // recorders (the witness focus — the query adapter).
    let mut facts = QueryFacts::new();
    let log = QueryLog::new();

    // LEG 1 — the recorded TRUE answer -> the «true» STRING.
    facts.record_mode_enabled("ZenBoost:SelectorPickerModeEnabled", true);
    let ids = std::cell::RefCell::new(Vec::new());
    let sets = std::cell::RefCell::new(Vec::new());
    on_update_picker_button_visual(
        |id| {
            ids.borrow_mut().push(id.to_owned());
            42
        },
        facts.mode_enabled_seam(),
        |handle, name, value| {
            sets.borrow_mut()
                .push((handle, name.to_owned(), value.to_owned()));
        },
    );
    assert_eq!(*ids.borrow(), vec!["zen-boost-css-picker".to_owned()]);
    assert_eq!(
        *sets.borrow(),
        vec![(42, "enabled".to_owned(), "true".to_owned())],
        "the recorded true -> the «true» STRING"
    );
    assert!(
        log.actions().is_empty(),
        "the query is ANSWERED, not logged as a fire"
    );

    // LEG 2 — the re-recorded FALSE answer -> the «false» STRING.
    facts.record_mode_enabled("ZenBoost:SelectorPickerModeEnabled", false);
    let sets2 = std::cell::RefCell::new(Vec::new());
    on_update_picker_button_visual(
        |_| 42,
        facts.mode_enabled_seam(),
        |handle, name, value| {
            sets2
                .borrow_mut()
                .push((handle, name.to_owned(), value.to_owned()));
        },
    );
    assert_eq!(
        *sets2.borrow(),
        vec![(42, "enabled".to_owned(), "false".to_owned())],
        "the re-recorded false -> the «false» STRING"
    );
}

#[test]
fn on_update_zap_button_visual_end_to_end() {
    // The END-TO-END composition (boosts/editor_ops.rs:1287 —
    // onUpdateZapButtonVisual, Q0476 DONE): the MODE loop («zap»
    // FIRST, «focus» SECOND — probe Z1) x the TWO queries per mode
    // («ZenBoost:ZapModeEnabled» + «ZenBoost:ZapModeAny») + the
    // port-side truthiness (enabled || any) + the «true»/«false»
    // STRINGS. The get/set legs ride the probe recorders.
    let mut facts = QueryFacts::new();
    facts.record_zap_mode("ZenBoost:ZapModeEnabled", "zap", true);
    facts.record_zap_mode("ZenBoost:ZapModeAny", "zap", false);
    facts.record_zap_mode("ZenBoost:ZapModeEnabled", "focus", false);
    facts.record_zap_mode("ZenBoost:ZapModeAny", "focus", true);
    let ids = std::cell::RefCell::new(Vec::new());
    let sets = std::cell::RefCell::new(Vec::new());
    on_update_zap_button_visual(
        |id| {
            ids.borrow_mut().push(id.to_owned());
            if id == "zen-boost-zap" {
                41
            } else {
                42
            }
        },
        facts.zap_mode_seam(),
        |handle, name, value| {
            sets.borrow_mut()
                .push((handle, name.to_owned(), value.to_owned()));
        },
    );
    assert_eq!(
        *ids.borrow(),
        vec!["zen-boost-zap".to_owned(), "zen-boost-focus".to_owned()],
        "the «zen-boost-{{mode}}» template legs in the MODE order"
    );
    assert_eq!(
        *sets.borrow(),
        vec![
            (41, "enabled".to_owned(), "true".to_owned()),
            (42, "enabled".to_owned(), "true".to_owned()),
        ],
        "zap: true||false -> «true»; focus: false||true -> «true»"
    );

    // LEG 2 — the UNRECORDED domain: both queries MISS -> false||
    // false -> the «false» STRING (the miss domains CONVERGE).
    let facts2 = QueryFacts::new();
    let sets2 = std::cell::RefCell::new(Vec::new());
    on_update_zap_button_visual(
        |_| 42,
        facts2.zap_mode_seam(),
        |handle, name, value| {
            sets2
                .borrow_mut()
                .push((handle, name.to_owned(), value.to_owned()));
        },
    );
    assert_eq!(
        *sets2.borrow(),
        vec![
            (42, "enabled".to_owned(), "false".to_owned()),
            (42, "enabled".to_owned(), "false".to_owned()),
        ],
        "the MISS -> false||false -> «false» x2 modes"
    );
}

#[test]
fn get_zap_selectors_end_to_end() {
    // The END-TO-END composition (boosts/child_ops.rs:436 —
    // getZapSelectors, Q0669 DONE): the falsy guard (None/empty ->
    // None, ZERO query legs — QUIRK U3b/U3c) + the handle
    // passthrough (the recorded handle rides through the port —
    // QUIRK U3e).
    let mut facts = QueryFacts::new();
    facts.record_zap_selectors("ZenBoost:GetZapSelectors", "zen.example", 77);

    // LEG 1 — the recorded domain -> the handle passthrough.
    let fired = std::cell::RefCell::new(Vec::new());
    let result = get_zap_selectors(Some("zen.example"), |topic, domain| {
        fired
            .borrow_mut()
            .push((topic.to_owned(), domain.to_owned()));
        facts.zap_selectors_seam()(topic, domain)
    });
    assert_eq!(result, Some(77), "the handle passthrough");
    assert_eq!(
        *fired.borrow(),
        vec![(
            "ZenBoost:GetZapSelectors".to_owned(),
            "zen.example".to_owned()
        )],
        "the topic + the plain domain ride VERBATIM"
    );

    // LEG 2 — the None guard -> None, the query NEVER runs.
    let fired2 = std::cell::RefCell::new(Vec::new());
    let result2 = get_zap_selectors(None, |topic, domain| {
        fired2
            .borrow_mut()
            .push((topic.to_owned(), domain.to_owned()));
        0
    });
    assert_eq!(result2, None, "the falsy guard -> None");
    assert!(
        fired2.borrow().is_empty(),
        "ZERO query legs on the null path"
    );

    // LEG 3 — the EMPTY-string guard -> None (the falsy mirror).
    let fired3 = std::cell::RefCell::new(Vec::new());
    let result3 = get_zap_selectors(Some(""), |topic, domain| {
        fired3
            .borrow_mut()
            .push((topic.to_owned(), domain.to_owned()));
        0
    });
    assert_eq!(result3, None, "the empty-string falsy -> None");
    assert!(fired3.borrow().is_empty(), "ZERO query legs");
}

#[test]
fn on_inspector_button_pressed_end_to_end() {
    // The END-TO-END composition (boosts/editor_ops.rs:31 —
    // onInspectorButtonPressed, Q0475 DONE): the ()-form BARE —
    // the port carries NO literal -> the logged topic None (the
    // RECORDED trace gap — the JS literal «ZenBoost:OpenInspector»
    // is FINDINGS-recorded; the layer-4 oracle comparison is the
    // authority).
    let log = QueryLog::new();
    on_inspector_button_pressed(log.send_query_bare_seam());
    assert_eq!(
        log.actions(),
        vec![QueryAction::QueryFired { topic: None }],
        "the bare fire — the topic None (trace gap RECORDED)"
    );
}

#[test]
fn on_picker_button_pressed_end_to_end() {
    // The END-TO-END composition (boosts/editor_ops.rs:81 —
    // onPickerButtonPressed, Q0472 DONE): the (&str)-form — the
    // topic literal «ZenBoost:TogglePickerMode» rides the PORT
    // (the PICKER_MODE_TOGGLE_QUERY constant) + the
    // focus_opener_window SECOND leg (the port-side composition;
    // the probe recorder witnesses it).
    let log = QueryLog::new();
    let focused = std::cell::RefCell::new(false);
    on_picker_button_pressed(log.send_query_seam(), || *focused.borrow_mut() = true);
    assert_eq!(
        log.actions(),
        vec![QueryAction::QueryFired {
            topic: Some("ZenBoost:TogglePickerMode".to_owned()),
        }],
        "the topic literal rides the PORT VERBATIM"
    );
    assert!(*focused.borrow(), "the focus_opener_window SECOND leg ran");
}
