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
    maybe_flush_tab_state, sync_tab_subtitle, FlushTabStateOutcome,
};
use rewritten_rust::zen::spaces::add_swipe::destroy_element;
use rewritten_rust::zen::welcome::{clear_browser_elements, text_container};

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

// --- B2. DOM GROUP 2 (the write styles) -------------------------------------

#[test]
fn style_display_log_verbatim() {
    // The owned-value leg: the "none" literal rides the PORT
    // VERBATIM (welcome_ops.rs:102 — clear_browser_elements).
    let log = ElementLog::new();
    log.set_style_display_seam()(5, "none".to_owned());
    assert_eq!(
        log.actions(),
        vec![ElementAction::SetStyleDisplay {
            handle: 5,
            value: "none".to_owned(),
        }],
        "the owned value rides VERBATIM"
    );
}

#[test]
fn toggle_attribute_log_both_directions() {
    // The bool rides: on=true (add) and on=false (remove) legs.
    let log = ElementLog::new();
    let seam = log.toggle_attribute_seam();
    seam(3, "open", true);
    seam(3, "open", false);
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::ToggleAttribute {
                handle: 3,
                name: "open".to_owned(),
                on: true,
            },
            ElementAction::ToggleAttribute {
                handle: 3,
                name: "open".to_owned(),
                on: false,
            },
        ],
        "the both-directions legs"
    );
}

#[test]
fn class_list_add_and_property_logs() {
    // The class + the property legs (the VERBATIM names).
    let log = ElementLog::new();
    log.class_list_add_seam()(4, "zen-active");
    log.set_property_seam()(4, "role", "button".to_owned());
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::ClassListAdd {
                handle: 4,
                class: "zen-active".to_owned(),
            },
            ElementAction::SetProperty {
                handle: 4,
                name: "role".to_owned(),
                value: "button".to_owned(),
            },
        ],
        "the class + property legs"
    );
}

#[test]
fn text_content_both_shapes_same_action() {
    // The TWO argument domains (owned String / borrowed &str) log
    // the SAME action — the shape difference is the PORT side,
    // the observable is the text.
    let log = ElementLog::new();
    log.set_text_content_seam()(6, "owned".to_owned());
    log.set_text_content_ref_seam()(7, "borrowed");
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::SetTextContent {
                handle: 6,
                text: "owned".to_owned(),
            },
            ElementAction::SetTextContent {
                handle: 7,
                text: "borrowed".to_owned(),
            },
        ],
        "the same logged action from both shapes"
    );
}

#[test]
fn mixed_write_order_is_the_observable() {
    // The ORDER across the action types (the layer-4 report
    // compares the sequence).
    let log = ElementLog::new();
    log.set_style_display_seam()(1, "none".to_owned());
    log.toggle_attribute_seam()(1, "pending", true);
    log.class_list_add_seam()(2, "x");
    assert!(matches!(
        log.actions().as_slice(),
        [
            ElementAction::SetStyleDisplay { .. },
            ElementAction::ToggleAttribute { .. },
            ElementAction::ClassListAdd { .. },
        ]
    ));
}

// --- B3. DOM GROUP 3 (the event legs) ---------------------------------------

#[test]
fn add_event_listener_handles_and_bare() {
    // The TWO shapes: the THREE-arg leg (the listener handle
    // rides — Some) and the TWO-arg B224 leg (the host-wired
    // lambda — the logged listener rides None).
    let log = ElementLog::new();
    log.add_event_listener_seam()(5, "TabGrouped", 5);
    log.add_event_listener_bare_seam()(9, "click");
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::AddEventListener {
                target: 5,
                name: "TabGrouped".to_owned(),
                listener: Some(5),
            },
            ElementAction::AddEventListener {
                target: 9,
                name: "click".to_owned(),
                listener: None,
            },
        ],
        "the listener handle rides; the B224 leg None"
    );
}

#[test]
fn dispatch_event_bubbles_log() {
    // The bubbles flag rides (manager_lifecycle.rs:1540 —
    // dispatch_event(current_tab, "GlanceOpen", true)).
    let log = ElementLog::new();
    log.dispatch_event_seam()(7, "GlanceOpen", true);
    assert_eq!(
        log.actions(),
        vec![ElementAction::DispatchEvent {
            handle: 7,
            event_type: "GlanceOpen".to_owned(),
            bubbles: true,
        }],
        "the handle + type + bubbles"
    );
}

#[test]
fn set_attribute_flag_coercion() {
    // The BOOL form coerces through the JS DOM String()
    // semantics ("true"/"false") — the SAME SetAttribute action
    // as the Option-value shape (the DOM semantics mirrored,
    // NOT a quirk fixed).
    let log = ElementLog::new();
    log.set_attribute_flag_seam()(3, "has-finished-animation", true);
    log.set_attribute_flag_seam()(3, "off-flag", false);
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::SetAttribute {
                handle: 3,
                name: "has-finished-animation".to_owned(),
                value: Some("true".to_owned()),
            },
            ElementAction::SetAttribute {
                handle: 3,
                name: "off-flag".to_owned(),
                value: Some("false".to_owned()),
            },
        ],
        "the String() coercion rides the SAME action"
    );
}

#[test]
fn init_event_listeners_end_to_end() {
    // The ELEVEN-call witness (folders/zen_folder.rs:841 —
    // init_event_listeners, the 10-arg too-many precedent): the
    // window legs ride the ElementLog seam in the VERBATIM
    // ORDER; the bind ONCE leg — the SAME bound handle travels
    // to BOTH element registrations; the promise_initialized_
    // then leg REGISTERS the boxed closure (the B150 convention
    // — the body runs ONLY at FIRE time: the bind + the
    // container read + the dragstart registration happen THEN).
    // The 'static constraint on the container leg (the port
    // requires Fn + 'static) makes it a test-local collector —
    // the harness role; the log keeps the 13 immediate legs.
    use rewritten_rust::zen::folders::init_event_listeners;
    use std::cell::RefCell;
    use std::rc::Rc;

    let log = ElementLog::new();
    let window_seam = log.add_event_listener_seam();
    let element_seam = log.add_event_listener_seam();
    let fired = Rc::new(RefCell::new(Vec::<(u64, String, u64)>::new()));
    let mut deferred: Option<Box<dyn FnOnce()>> = None;
    {
        let f = Rc::clone(&fired);
        init_event_listeners(
            5,
            window_seam,
            |manager| manager + 1000,
            |id| match id {
                "zen-context-menu-new-folder" => 10,
                "zen-context-menu-new-folder-toolbar" => 11,
                _ => 0,
            },
            element_seam,
            |_manager| {},
            |boxed| deferred = Some(boxed),
            |manager| manager + 2000,
            || 3000,
            move |target: u64, name: &str, listener: u64| {
                f.borrow_mut().push((target, name.to_owned(), listener));
            },
        );
    }
    assert_eq!(
        log.actions().len(),
        13,
        "the 11 window + 2 element legs registered"
    );
    assert!(
        matches!(
            log.actions().first(),
            Some(ElementAction::AddEventListener {
                target: 5,
                name,
                listener: Some(5),
            }) if name == "TabGrouped"
        ),
        "the FIRST window leg — VERBATIM"
    );
    let actions = log.actions();
    let names: Vec<&str> = actions
        .iter()
        .take(11)
        .filter_map(|a| match a {
            ElementAction::AddEventListener { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "TabGrouped",
            "TabUngrouped",
            "TabGroupCreate",
            "TabPinned",
            "TabUnpinned",
            "TabGroupExpand",
            "TabGroupCollapse",
            "FolderGrouped",
            "FolderUngrouped",
            "TabSelect",
            "TabOpen",
        ],
        "the ELEVEN literals VERBATIM, IN ORDER"
    );
    assert_eq!(
        &log.actions()[11..],
        &[
            ElementAction::AddEventListener {
                target: 10,
                name: "command".to_owned(),
                listener: Some(1005),
            },
            ElementAction::AddEventListener {
                target: 11,
                name: "command".to_owned(),
                listener: Some(1005),
            },
        ],
        "the bind ONCE — the SAME bound handle to BOTH elements"
    );
    assert!(fired.borrow().is_empty(), "the B150 — registered, NOT run");
    // The FIRE leg (the host fires the promise):
    if let Some(f) = deferred.take() {
        f();
    }
    assert_eq!(
        *fired.borrow(),
        vec![(3000, "dragstart".to_owned(), 2005)],
        "the FIRE-time registration — the bind + the container read"
    );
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

#[test]
fn clear_browser_elements_four_leg_composition() {
    // The FOUR-leg composition (welcome_ops.rs:97 —
    // clearBrowserElements): the get_element_by_id leg IS the
    // adapter (the VERBATIM "browser" id, the P1a pin); the
    // get_children/get_element_id legs are the harness role
    // (the DOM collection domain); the ignore_list is the
    // HOST-SIDE param data (the P6a/P6b pins — the port pins the
    // guard STRUCTURE, the contents ride the param); the
    // set_style_display leg IS the adapter log (the "none"
    // VERBATIM, the P1d pin).
    let mut facts = ElementFacts::new();
    facts.record_element_id("browser", 100);
    let log = ElementLog::new();
    clear_browser_elements(
        facts.get_element_by_id_seam(),
        |_browser| vec![11u64, 12, 13],
        |element| match element {
            12 => "keep-me".to_owned(),
            _ => format!("el-{element}"),
        },
        &["keep-me".to_owned()],
        log.set_style_display_seam(),
    );
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::SetStyleDisplay {
                handle: 11,
                value: "none".to_owned(),
            },
            ElementAction::SetStyleDisplay {
                handle: 13,
                value: "none".to_owned(),
            },
        ],
        "the ignored child 12 SKIPPED; the rest hidden in order"
    );
}

// --- D. DOM GROUP 7 (the query legs) -----------------------------------------

#[test]
fn query_selector_scoped_option_hit_and_miss() {
    // The SCOPED + OPTION shape (the dominant leg —
    // zen_window_sync.rs:347 sync_tab_subtitle): the JS
    // `el.querySelector(sel)` first-match-or-null. The VERBATIM
    // selector «.zen-tab-sublabel» rides the PORT; the match
    // handle rides the recorded table.
    let mut facts = ElementFacts::new();
    facts.record_query(Some(300), ".zen-tab-sublabel", vec![400, 401]);
    let seam = facts.query_selector_option_seam();
    assert_eq!(
        seam(300, ".zen-tab-sublabel"),
        Some(400),
        "the FIRST match (DOM order)"
    );
    assert_eq!(
        seam(300, ".zen-other"),
        None,
        "the UNMATCHED -> None (the JS null / TRUTHINESS guard)"
    );
}

#[test]
fn query_selector_scoped_null_handle() {
    // The SCOPED null-handle shape: the UNMATCHED -> 0 (the
    // null-handle convention — the same leg as get_element_by_id).
    let mut facts = ElementFacts::new();
    facts.record_query(Some(5), ".x", vec![7]);
    let seam = facts.query_selector_seam();
    assert_eq!(seam(5, ".x"), 7, "the hit");
    assert_eq!(seam(5, ".missing"), 0, "the miss -> 0");
}

#[test]
fn query_selector_root_shapes() {
    // The ROOT shapes (document.querySelector — scope None): the
    // OPTION leg (None on miss) + the null-handle leg (0).
    let mut facts = ElementFacts::new();
    facts.record_query(None, ".root", vec![9]);
    assert_eq!(
        facts.query_selector_root_option_seam()(".root"),
        Some(9),
        "the root hit"
    );
    assert_eq!(
        facts.query_selector_root_option_seam()(".absent"),
        None,
        "the root miss -> None"
    );
    assert_eq!(
        facts.query_selector_root_seam()(".root"),
        9,
        "the root null-handle hit"
    );
    assert_eq!(
        facts.query_selector_root_seam()(".absent"),
        0,
        "the root miss -> 0"
    );
}

#[test]
fn query_selector_all_dom_order_and_miss() {
    // The query_selector_all shapes: the matches ride IN DOM
    // ORDER (the querySelectorAll semantics); the UNMATCHED ->
    // the EMPTY vec. BOTH the scoped and the root legs.
    let mut facts = ElementFacts::new();
    facts.record_query(Some(2), ".items", vec![10, 11, 12]);
    facts.record_query(None, ".root-items", vec![20, 21]);
    assert_eq!(
        facts.query_selector_all_seam()(2, ".items"),
        vec![10, 11, 12],
        "the scoped all — DOM order"
    );
    assert_eq!(
        facts.query_selector_all_seam()(2, ".none"),
        Vec::<u64>::new(),
        "the scoped miss -> EMPTY vec"
    );
    assert_eq!(
        facts.query_selector_all_root_seam()(".root-items"),
        vec![20, 21],
        "the root all"
    );
}

#[test]
fn query_selector_count_leg() {
    // The COUNT shape (impl Fn(u64,&str)->usize): the match
    // COUNT; the UNMATCHED -> 0.
    let mut facts = ElementFacts::new();
    facts.record_query(Some(1), ".many", vec![3, 4, 5]);
    let seam = facts.query_selector_count_seam();
    assert_eq!(seam(1, ".many"), 3, "the count");
    assert_eq!(seam(1, ".none"), 0, "the miss -> 0");
}

#[test]
fn query_miss_converges_and_rerecord_replaces() {
    // The MISS domains CONVERGE — the unrecorded pair reads the
    // SAME as the recorded-empty one (the all leg: empty vec; the
    // single leg: None/0). The re-record REPLACES (the oracle
    // re-answer).
    let mut facts = ElementFacts::new();
    // unrecorded vs recorded-empty CONVERGE:
    assert_eq!(facts.query_selector_all_seam()(9, ".x"), Vec::<u64>::new());
    facts.record_query(Some(9), ".x", vec![]);
    assert_eq!(
        facts.query_selector_all_seam()(9, ".x"),
        Vec::<u64>::new(),
        "the recorded-empty == unrecorded"
    );
    // the re-record REPLACES:
    facts.record_query(Some(9), ".x", vec![1]);
    facts.record_query(Some(9), ".x", vec![2, 3]);
    assert_eq!(
        facts.query_selector_all_seam()(9, ".x"),
        vec![2, 3],
        "the re-record REPLACES"
    );
}

#[test]
fn facts_clear_resets_queries() {
    // The reset leg covers the queries table too.
    let mut facts = ElementFacts::new();
    facts.record_query(Some(1), ".x", vec![2]);
    facts.record_element_id("a", 3);
    facts.facts_clear();
    assert_eq!(facts.query_selector_all_seam()(1, ".x"), Vec::<u64>::new());
    assert_eq!(facts.get_element_by_id_seam()("a"), 0, "the by_id reset");
}

#[test]
fn sync_tab_subtitle_end_to_end() {
    // The END-TO-END composition (sessionstore/zen_window_sync.rs
    // :342 — sync_tab_subtitle, Q2115 DONE): the get_attribute leg
    // (GROUP 1) + the query_selector leg (GROUP 7) + the
    // set_l10n_args stub (the harness role — the l10n domain). The
    // VERBATIM literals ride the PORT («zen-show-sublabel»,
    // «.zen-tab-sublabel», «tabSubtitle», «zen-default-pinned»).
    // THREE legs: the HIT (sub_label present), the TRUTHINESS
    // GUARD miss (no query match -> NO set_l10n_args), the
    // FALLBACK (empty sub_label -> «zen-default-pinned»).
    use std::cell::RefCell;
    let l10n = RefCell::new(Vec::<(u64, u64, String, String)>::new());
    let collect = |window: u64, target: u64, key: &str, value: &str| {
        l10n.borrow_mut()
            .push((window, target, key.to_owned(), value.to_owned()))
    };

    // LEG 1 — the HIT: sub_label «My Tab» + the query match.
    let mut facts = ElementFacts::new();
    facts.record_attribute(200, "zen-show-sublabel", Some("My Tab"));
    facts.record_query(Some(300), ".zen-tab-sublabel", vec![400]);
    sync_tab_subtitle(
        100,
        200,
        300,
        facts.get_attribute_seam(),
        facts.query_selector_option_seam(),
        collect,
    );
    assert_eq!(
        *l10n.borrow(),
        vec![(100, 400, "tabSubtitle".to_owned(), "My Tab".to_owned())],
        "the HIT leg — the window + target + key + value"
    );

    // LEG 2 — the TRUTHINESS GUARD miss: NO query match -> the
    // set_l10n_args leg is SKIPPED (the port never reaches it).
    l10n.borrow_mut().clear();
    let mut facts2 = ElementFacts::new();
    facts2.record_attribute(200, "zen-show-sublabel", Some("x"));
    // no record_query -> query_selector -> None -> guard skips.
    sync_tab_subtitle(
        100,
        200,
        300,
        facts2.get_attribute_seam(),
        facts2.query_selector_option_seam(),
        collect,
    );
    assert!(l10n.borrow().is_empty(), "the TRUTHINESS GUARD — SKIPPED");

    // LEG 3 — the FALLBACK: empty sub_label -> «zen-default-
    // pinned» (the JS truthiness fallback).
    l10n.borrow_mut().clear();
    let mut facts3 = ElementFacts::new();
    facts3.record_attribute(200, "zen-show-sublabel", Some(""));
    facts3.record_query(Some(300), ".zen-tab-sublabel", vec![400]);
    sync_tab_subtitle(
        100,
        200,
        300,
        facts3.get_attribute_seam(),
        facts3.query_selector_option_seam(),
        collect,
    );
    assert_eq!(
        *l10n.borrow(),
        vec![(
            100,
            400,
            "tabSubtitle".to_owned(),
            "zen-default-pinned".to_owned()
        )],
        "the FALLBACK — the empty sub_label -> the default"
    );
}

// --- E. DOM GROUP 8 (the remove/event long-tail legs) -------------------------

#[test]
fn class_list_remove_both_names_one_action() {
    // The MERGE by JS method (the console precedent): the
    // `class_list_remove` AND the `class_remove` port names are
    // BOTH the `el.classList.remove(name)` leg -> the SAME
    // ClassListRemove action; the ORDER is the observable.
    let log = ElementLog::new();
    log.class_list_remove_seam()(7, "zen-glance-background");
    log.class_remove_seam()(9, "zen-glance-overlay");
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::ClassListRemove {
                handle: 7,
                class: "zen-glance-background".to_owned(),
            },
            ElementAction::ClassListRemove {
                handle: 9,
                class: "zen-glance-overlay".to_owned(),
            },
        ],
        "BOTH port names -> the SAME action, in call order"
    );
}

#[test]
fn element_remove_and_gradient_remove_merge() {
    // The Node.remove() MERGE: element_remove + gradient_remove
    // (destroy_element, Q2583) -> the SAME ElementRemove action.
    let log = ElementLog::new();
    log.element_remove_seam()(11);
    log.gradient_remove_seam()(12);
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::ElementRemove { handle: 11 },
            ElementAction::ElementRemove { handle: 12 },
        ],
        "the TWO port names -> the SAME action"
    );
}

#[test]
fn remove_style_property_log_verbatim() {
    // The style.removeProperty leg — the literals ride the PORT
    // VERBATIM («overflow», «--zen-folder-indent»).
    let log = ElementLog::new();
    log.remove_style_property_seam()(3, "overflow");
    log.remove_style_property_seam()(4, "--zen-folder-indent");
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::RemoveStyleProperty {
                handle: 3,
                name: "overflow".to_owned(),
            },
            ElementAction::RemoveStyleProperty {
                handle: 4,
                name: "--zen-folder-indent".to_owned(),
            },
        ],
        "the VERBATIM names"
    );
}

#[test]
fn remove_event_listener_log_verbatim() {
    // The removeEventListener leg (folders_ops — the
    // AddEventListener sibling; target + name logged, the
    // listener is host-side).
    let log = ElementLog::new();
    log.remove_event_listener_seam()(21, "TabGroupAnimationComplete");
    assert_eq!(
        log.actions(),
        vec![ElementAction::RemoveEventListener {
            target: 21,
            name: "TabGroupAnimationComplete".to_owned(),
        }],
        "the VERBATIM event name"
    );
}

#[test]
fn destroy_element_end_to_end() {
    // The END-TO-END composition (spaces/add_swipe.rs:357 —
    // destroy_element, Q2583 DONE): BOTH merge seams ride the
    // SAME ElementLog + the FOUR nullify stubs (the harness role
    // — the #field = null writes are host-side, NOT the DOM
    // log). The observable: the ElementRemove ORDER (element
    // FIRST, gradient SECOND — the JS order) + the nullify
    // sequence AFTER the removes.
    use std::cell::RefCell;
    let nullified = RefCell::new(Vec::<&'static str>::new());
    let mark = |which: &'static str| nullified.borrow_mut().push(which);

    let log = ElementLog::new();
    destroy_element(
        31,
        32,
        log.element_remove_seam(),
        log.gradient_remove_seam(),
        || mark("element"),
        || mark("progress_badge"),
        || mark("progress_arc"),
        || mark("background_gradient"),
    );
    assert_eq!(
        log.actions(),
        vec![
            ElementAction::ElementRemove { handle: 31 },
            ElementAction::ElementRemove { handle: 32 },
        ],
        "the element FIRST, the gradient SECOND (the JS order)"
    );
    assert_eq!(
        *nullified.borrow(),
        vec![
            "element",
            "progress_badge",
            "progress_arc",
            "background_gradient"
        ],
        "the nullify writes AFTER the removes"
    );
}
