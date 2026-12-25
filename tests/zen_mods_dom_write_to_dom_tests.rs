// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#writeToDom` —
// `src/zen/mods/ZenMods.mjs:177` (Q2011 — size 78, DOM-heavy; the
// name is UNIQUE on the original side — the name-match confirms the
// row; the citation rides along). The inner map lambda at :185 is
// its OWN queue row (Q2012) — covered by zen_mods_dom_map_tests.rs
// (the R4 citation path). Complexity 78 > 20 — the PER-BRANCH
// witness set (the GOAL §3 rule): the probe's 12 P2 legs map onto
// the W1-W12 tests 1:1. Citations: ZenMods.mjs:177 — the queue row
// Q2011 (own line, exact, no range). Pins from probe b208_probe.js
// P2 (Node host-language reimplementation; NOT original-code runs).
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rewritten_rust::zen::mods::dom::{
    write_to_dom, DomModInput, DomPrefInput, ZenBrowserDom, ZenDomElement,
};

/// The DOM operation log — the fake records EVERY seam call in
/// order (the probe's makeDom log mirror; the order is the P2.5
/// witness).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    GetElementById(String),
    CreateElement(String),
    Display(String),
    SetAttribute(String, String, String),
    AppendChild,
    Remove(String),
    RootRemove(String),
    RootSet(String, String),
}

#[derive(Clone)]
struct Log(Rc<RefCell<Vec<Op>>>);

impl Log {
    fn new() -> Self {
        Log(Rc::new(RefCell::new(Vec::new())))
    }
    fn push(&self, op: Op) {
        self.0.borrow_mut().push(op);
    }
    fn ops(&self) -> Vec<Op> {
        self.0.borrow().clone()
    }
}

struct FakeElement {
    id: String,
    log: Log,
}

impl ZenDomElement for FakeElement {
    fn remove(&mut self) {
        self.log.push(Op::Remove(self.id.clone()));
    }
    fn set_display(&mut self, value: &str) {
        self.log.push(Op::Display(value.to_string()));
    }
    fn set_attribute(&mut self, name: &str, value: &str) {
        self.log.push(Op::SetAttribute(
            self.id.clone(),
            name.to_string(),
            value.to_string(),
        ));
    }
}

struct FakeBrowser {
    ids: RefCell<Vec<String>>,
    log: Log,
}

impl FakeBrowser {
    fn new() -> (Self, Log) {
        let log = Log::new();
        (
            FakeBrowser {
                ids: RefCell::new(Vec::new()),
                log: log.clone(),
            },
            log,
        )
    }
    fn add_element(&self, id: &str) {
        self.ids.borrow_mut().push(id.to_string());
    }
}

impl ZenBrowserDom for FakeBrowser {
    fn get_element_by_id(&mut self, id: &str) -> Option<Box<dyn ZenDomElement>> {
        self.log.push(Op::GetElementById(id.to_string()));
        if self.ids.borrow().iter().any(|v| v == id) {
            Some(Box::new(FakeElement {
                id: id.to_string(),
                log: self.log.clone(),
            }))
        } else {
            None
        }
    }
    fn create_element(&mut self, tag: &str) -> Box<dyn ZenDomElement> {
        self.log.push(Op::CreateElement(tag.to_string()));
        Box::new(FakeElement {
            id: String::new(),
            log: self.log.clone(),
        })
    }
    fn append_child(&mut self, _element: &dyn ZenDomElement) {
        self.log.push(Op::AppendChild);
    }
    fn remove_root_property(&mut self, name: &str) {
        self.log.push(Op::RootRemove(name.to_string()));
    }
    fn set_root_property(&mut self, name: &str, value: &str) {
        self.log
            .push(Op::RootSet(name.to_string(), value.to_string()));
    }
}

/// The pref rig (the map-test mirror): call log + typed store; the
/// None key renders "<undefined>".
struct Store {
    calls: Vec<String>,
    bools: HashMap<String, bool>,
    strings: HashMap<String, String>,
}

fn rig() -> (
    Rc<RefCell<Store>>,
    impl Fn(Option<&str>, bool) -> bool,
    impl Fn(Option<&str>, &str) -> String,
) {
    let store = Rc::new(RefCell::new(Store {
        calls: Vec::new(),
        bools: HashMap::new(),
        strings: HashMap::new(),
    }));
    let s1 = Rc::clone(&store);
    let get_bool = move |key: Option<&str>, def: bool| -> bool {
        let mut s = s1.borrow_mut();
        s.calls
            .push(format!("bool|{}", key.unwrap_or("<undefined>")));
        match key.and_then(|k| s.bools.get(k)) {
            Some(v) => *v,
            None => def,
        }
    };
    let s2 = Rc::clone(&store);
    let get_string = move |key: Option<&str>, def: &str| -> String {
        let mut s = s2.borrow_mut();
        s.calls
            .push(format!("string|{}", key.unwrap_or("<undefined>")));
        match key.and_then(|k| s.strings.get(k)) {
            Some(v) => v.clone(),
            None => def.to_string(),
        }
    };
    (store, get_bool, get_string)
}

fn pref(property: Option<&str>, pref_type: &str) -> DomPrefInput {
    DomPrefInput {
        property: property.map(|s| s.to_string()),
        pref_type: pref_type.to_string(),
    }
}

fn dom_mod(enabled: Option<bool>, name: Option<&str>, prefs: &[DomPrefInput]) -> DomModInput {
    DomModInput {
        enabled,
        name: name.map(|s| s.to_string()),
        preferences: prefs.to_vec(),
    }
}

/// The RootRemove args in order (the leg witness helper).
fn root_removes(ops: &[Op]) -> Vec<String> {
    ops.iter()
        .filter_map(|o| match o {
            Op::RootRemove(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// The RootSet (name, value) pairs in order.
fn root_sets(ops: &[Op]) -> Vec<(String, String)> {
    ops.iter()
        .filter_map(|o| match o {
            Op::RootSet(n, v) => Some((n.clone(), v.clone())),
            _ => None,
        })
        .collect()
}

// P2.1: the HOIST quirk — 2 browsers, 1 mod: the pref reads ONCE
// (the :178-179 precompute), both windows get the attribute.
#[test]
fn w1_the_precompute_hoists_the_pref_reads() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("zen.d".to_string(), "dv".to_string());
    let (b1, l1) = FakeBrowser::new();
    let (b2, l2) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b1), Box::new(b2)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[pref(Some("zen.d"), "dropdown")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    assert_eq!(store.borrow().calls, ["string|zen.d"]);
    let attr_count = |log: &Log| {
        log.ops()
            .iter()
            .filter(|o| matches!(o, Op::SetAttribute(_, n, _) if n != "id"))
            .count()
    };
    assert_eq!(attr_count(&l1), 1);
    assert_eq!(attr_count(&l2), 1);
}

// P2.2: disabled + element exists -> remove + rootRemove; the
// checkbox pref SKIPS the rootRemove loop (:215-217).
#[test]
fn w2_disabled_removes_the_element_and_strips_non_checkbox_props() {
    let (store, mut get_bool, mut get_string) = rig();
    let (b, log) = FakeBrowser::new();
    b.add_element("theme-M");
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(false),
            Some("M"),
            &[
                pref(Some("zen.p1"), "text"),
                pref(Some("zen.p2"), "checkbox"),
            ],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    let ops = log.ops();
    assert!(ops.contains(&Op::Remove("theme-M".to_string())));
    assert_eq!(root_removes(&ops), ["--zen-p1"]);
    // the disabled mod never reads the prefs (the fallback domain).
    assert!(store.borrow().calls.is_empty());
}

// P2.3: disabled + element ABSENT -> NO remove; rootRemove still
// fires.
#[test]
fn w3_disabled_with_absent_element_skips_the_remove() {
    let (store, mut get_bool, mut get_string) = rig();
    let (b, log2) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(false),
            Some("Ghost"),
            &[pref(Some("zen.p"), "text")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    let ops = log2.ops();
    assert!(!ops.iter().any(|o| matches!(o, Op::Remove(_))));
    assert_eq!(root_removes(&ops), ["--zen-p"]);
    // the disabled domain never reads the prefs.
    assert!(store.borrow().calls.is_empty());
}

// P2.4: dropdown value "" -> NOTHING — not even a getElementById
// (:227 guards the whole leg).
#[test]
fn w4_empty_dropdown_value_rides_nothing() {
    let (store, mut get_bool, mut get_string) = rig();
    let (b, log) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[pref(Some("zen.d"), "dropdown")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    assert!(log.ops().is_empty());
    // the precompute DID read the pref (the hoist ran) — only the
    // DOM leg skipped on the "" value.
    assert_eq!(store.borrow().calls, ["string|zen.d"]);
}

// P2.5: dropdown non-empty + element absent -> the CREATE-FLOW
// ORDER (:231-234 + :237): createElement | display none |
// setAttribute id | appendChild, THEN setAttribute prop/value
// AFTER the append. The literals VERBATIM.
#[test]
fn w5_dropdown_create_flow_order() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("zen.d".to_string(), "dv".to_string());
    let (b, log) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[pref(Some("zen.d"), "dropdown")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    let ops = log.ops();
    assert_eq!(ops[0], Op::GetElementById("theme-M".to_string()));
    assert_eq!(
        &ops[1..],
        &[
            Op::CreateElement("div".to_string()),
            Op::Display("none".to_string()),
            Op::SetAttribute(String::new(), "id".to_string(), "theme-M".to_string()),
            Op::AppendChild,
            Op::SetAttribute(String::new(), "zen-d".to_string(), "dv".to_string()),
        ]
    );
}

// P2.6: dropdown non-empty + element EXISTS -> no create; the
// setAttribute only.
#[test]
fn w6_existing_dropdown_element_skips_the_create() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("zen.d".to_string(), "dv".to_string());
    let (b, log) = FakeBrowser::new();
    b.add_element("theme-M");
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[pref(Some("zen.d"), "dropdown")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    let ops = log.ops();
    assert!(!ops.iter().any(|o| matches!(o, Op::CreateElement(_))));
    assert_eq!(
        ops.iter()
            .filter(|o| matches!(o, Op::SetAttribute(_, n, _) if n != "id"))
            .count(),
        1
    );
}

// P2.7/P2.8: the string leg — "" -> rootRemove; non-empty ->
// rootSet (the :243-247 split).
#[test]
fn w7_string_leg_splits_on_the_empty_value() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("zen.full".to_string(), "full-val".to_string());
    let (b, log) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[
                pref(Some("zen.empty"), "string"),
                pref(Some("zen.full"), "string"),
            ],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    let ops = log.ops();
    assert!(ops.contains(&Op::RootRemove("--zen-empty".to_string())));
    assert!(ops.contains(&Op::RootSet(
        "--zen-full".to_string(),
        "full-val".to_string()
    )));
}

// P2.9: checkbox in the ENABLED branch -> the switch has NO case —
// it rides NO DOM op.
#[test]
fn w8_checkbox_rides_no_dom_op_in_the_enabled_branch() {
    let (store, mut get_bool, mut get_string) = rig();
    store.borrow_mut().bools.insert("zen.c".to_string(), true);
    let (b, log) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[pref(Some("zen.c"), "checkbox")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    assert!(log.ops().is_empty());
}

// P2.10: an unknown type -> the switch default (NONE) — nothing.
#[test]
fn w9_unknown_type_rides_nothing() {
    let (store, mut get_bool, mut get_string) = rig();
    let (b, log) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(
            Some(true),
            Some("M"),
            &[pref(Some("zen.x"), "slider")],
        )],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    assert!(log.ops().is_empty());
    // the non-checkbox type still READS the string leg (the miss).
    assert_eq!(store.borrow().calls, ["string|zen.x"]);
}

// P2.11: the iteration order — browser-major (the :203 for-of),
// mod-minor: browser1 gets (mod1, mod2) then browser2 the same.
#[test]
fn w10_browser_major_mod_minor_order() {
    let (store, mut get_bool, mut get_string) = rig();
    store
        .borrow_mut()
        .strings
        .insert("zen.a".to_string(), "va".to_string());
    store
        .borrow_mut()
        .strings
        .insert("zen.b".to_string(), "vb".to_string());
    let (b1, l1) = FakeBrowser::new();
    let (b2, l2) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b1), Box::new(b2)];
    write_to_dom(
        &[
            dom_mod(Some(true), Some("A"), &[pref(Some("zen.a"), "string")]),
            dom_mod(Some(true), Some("B"), &[pref(Some("zen.b"), "string")]),
        ],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    let expect = [
        ("--zen-a".to_string(), "va".to_string()),
        ("--zen-b".to_string(), "vb".to_string()),
    ];
    assert_eq!(root_sets(&l1.ops()), expect);
    assert_eq!(root_sets(&l2.ops()), expect);
}

// P2.12: property undefined -> the template coerces None to
// "undefined" — "--undefined" (the quirk 3 mirror).
#[test]
fn w11_undefined_property_coerces_to_undefined_in_the_template() {
    let (store, mut get_bool, mut get_string) = rig();
    let (b, log) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b)];
    write_to_dom(
        &[dom_mod(Some(true), Some("M"), &[pref(None, "string")])],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    assert_eq!(root_removes(&log.ops()), ["--undefined"]);
    // the None key reached the seam as-is (quirk 3 boundary).
    assert_eq!(store.borrow().calls, ["string|<undefined>"]);
}

// P1.8 via the DOM: the sanitizeModName leg (:184) — the element
// id is the SANITIZED name; the undefined name -> "theme-undefined"
// (the lib.rs port domain).
#[test]
fn w12_the_sanitize_leg_feeds_the_element_id() {
    let (store, mut get_bool, mut get_string) = rig();
    let (b1, l1) = FakeBrowser::new();
    b1.add_element("theme-My-Mod");
    let (b2, l2) = FakeBrowser::new();
    let browser_list: Vec<Box<dyn ZenBrowserDom>> = vec![Box::new(b1), Box::new(b2)];
    write_to_dom(
        &[
            dom_mod(Some(false), Some("My Mod"), &[pref(Some("zen.p"), "text")]),
            dom_mod(Some(false), None, &[pref(Some("zen.p"), "text")]),
        ],
        &mut get_bool,
        &mut get_string,
        move || browser_list,
    );
    // "My Mod" -> "theme-My-Mod" (whitespace -> hyphen): the
    // element EXISTS -> removed.
    assert!(l1.ops().contains(&Op::Remove("theme-My-Mod".to_string())));
    // undefined -> "theme-undefined": ABSENT -> no remove; the
    // rootRemove still fires for both mods.
    assert!(!l2.ops().iter().any(|o| matches!(o, Op::Remove(_))));
    assert_eq!(root_removes(&l2.ops()), ["--zen-p", "--zen-p"]);
    assert!(l2
        .ops()
        .contains(&Op::GetElementById("theme-undefined".to_string())));
    // both mods are disabled — the pref reads never run.
    assert!(store.borrow().calls.is_empty());
}
