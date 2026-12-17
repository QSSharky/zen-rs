// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#initMoveTabToFolder()` —
// `src/zen/folders/ZenFolders.mjs:252` (Q1119 — size 60): the
// move-to-folder menu wiring (the THREE listener registrations +
// the port-owned bodies: popupshowing / popuphidden / command).
// Pins from probe b159_probe.js M1–M9, P20–P21 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenFolders.mjs:252 — the queue row Q1119 (exact
// line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::init_move_tab_to_folder;

/// The scenario — all host-side state. (Clone — the boxed
/// listener closures carry 'static copies of the read-only
/// state.)
#[derive(Debug, Clone)]
struct Scen {
    menu: u64,
    separator: u64,
    context_tab: u64,
    multiselected: Vec<u64>,
    selected_tabs: Vec<u64>,
    tab_groups: Vec<u64>,
    zen_folders: Vec<u64>,
    live_folders: Vec<u64>,
    space_ids: Vec<(u64, Option<u64>)>,
    active_workspace: Option<u64>,
    tab_groups_of_tabs: Vec<(u64, Option<u64>)>,
    icon_urls: Vec<(u64, Option<String>)>,
    labels: Vec<(u64, String)>,
    items: Vec<u64>,
    item_class_set: Vec<u64>,
    target_groups: Vec<(u64, Option<u64>)>,
}

impl Scen {
    fn space_id(&self, g: u64) -> Option<u64> {
        self.space_ids
            .iter()
            .find(|(k, _)| *k == g)
            .and_then(|(_, v)| *v)
    }
    fn tab_group(&self, t: u64) -> Option<u64> {
        self.tab_groups_of_tabs
            .iter()
            .find(|(k, _)| *k == t)
            .and_then(|(_, v)| *v)
    }
    fn icon_url(&self, g: u64) -> Option<String> {
        self.icon_urls
            .iter()
            .find(|(k, _)| *k == g)
            .and_then(|(_, v)| v.clone())
    }
    fn label(&self, g: u64) -> String {
        self.labels
            .iter()
            .find(|(k, _)| *k == g)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }
    fn target_group(&self, t: u64) -> Option<u64> {
        self.target_groups
            .iter()
            .find(|(k, _)| *k == t)
            .and_then(|(_, v)| *v)
    }
}

/// The stored listener boxes (the host fires them).
struct Stored {
    popupshowing: Option<Box<dyn FnMut(u64)>>,
    popuphidden: Option<Box<dyn FnMut(u64)>>,
    command: Option<Box<dyn FnMut(u64)>>,
}

#[allow(clippy::too_many_arguments)]
fn run(
    s: &Scen,
    log: &Rc<RefCell<Vec<String>>>,
    stored: &Rc<RefCell<Stored>>,
    next_xule: &Rc<RefCell<u64>>,
) {
    // (one Rc clone per seam — the standard harness pattern.)
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    let l11 = Rc::clone(log);
    let l12 = Rc::clone(log);
    let l13 = Rc::clone(log);
    let l14 = Rc::clone(log);
    let l16 = Rc::clone(log);
    let l17 = Rc::clone(log);
    let l18 = Rc::clone(log);
    let l19 = Rc::clone(log);
    let l20 = Rc::clone(log);
    let l21 = Rc::clone(log);
    let l22 = Rc::clone(log);
    let l23 = Rc::clone(log);
    let l24 = Rc::clone(log);
    let l25 = Rc::clone(log);
    let l26 = Rc::clone(log);
    let l27 = Rc::clone(log);
    let l28 = Rc::clone(log);
    let l29 = Rc::clone(log);
    let l_create = Rc::clone(log);
    // (the boxed listener closures carry 'static copies of the
    // read-only state — the B149/B148 boxed-closure lesson.)
    let s1 = s.clone();
    let s3 = s.clone();
    let s4 = s.clone();
    let s5 = s.clone();
    let s6 = s.clone();
    let s7 = s.clone();
    let s8 = s.clone();
    let s9 = s.clone();
    let s10 = s.clone();
    let s11 = s.clone();
    let s12 = s.clone();
    let s14 = s.clone();
    let s16 = s.clone();
    let s21 = s.clone();
    let s24 = s.clone();
    let s25 = s.clone();
    let s26 = s.clone();
    let s27 = s.clone();
    let s28 = s.clone();
    let nx1 = Rc::clone(next_xule);
    let stored_showing = Rc::clone(stored);
    let stored_hidden = Rc::clone(stored);
    let stored_command = Rc::clone(stored);
    init_move_tab_to_folder(
        move |id| {
            l1.borrow_mut().push(format!("get-by-id:{id}:{}", s1.menu));
            s1.menu
        },
        move |menu, event, callback| {
            l2.borrow_mut().push(format!("register:{menu}:{event}"));
            match event {
                "popupshowing" => stored_showing.borrow_mut().popupshowing = Some(callback),
                "popuphidden" => stored_hidden.borrow_mut().popuphidden = Some(callback),
                "command" => stored_command.borrow_mut().command = Some(callback),
                _ => unreachable!(),
            }
        },
        move |menu, sel| {
            l3.borrow_mut()
                .push(format!("query-selector:{menu}:{sel}:{}", s3.separator));
            s3.separator
        },
        move || {
            l4.borrow_mut()
                .push(format!("context-tab-read:{}", s4.context_tab));
            s4.context_tab
        },
        move |ct| {
            l5.borrow_mut().push(format!("multiselected-probe:{ct}"));
            s5.multiselected.contains(&ct)
        },
        move || {
            l6.borrow_mut().push("selected-tabs".to_string());
            s6.selected_tabs.clone()
        },
        move || {
            l7.borrow_mut().push("tab-groups-read".to_string());
            s7.tab_groups.clone()
        },
        move |g| {
            l8.borrow_mut().push(format!("zen-probe:{g}"));
            s8.zen_folders.contains(&g)
        },
        move |g| {
            l9.borrow_mut().push(format!("live-probe:{g}"));
            s9.live_folders.contains(&g)
        },
        move |g, attr| {
            l10.borrow_mut().push(format!("space-id:{g}:{attr}"));
            s10.space_id(g)
        },
        move || {
            l11.borrow_mut().push("active-workspace".to_string());
            s11.active_workspace
        },
        move |t| {
            l12.borrow_mut().push(format!("tab-group:{t}"));
            s12.tab_group(t)
        },
        move |sep, hidden| {
            l13.borrow_mut().push(format!("set-hidden:{sep}:{hidden}"));
        },
        move |g| {
            l14.borrow_mut().push(format!("icon-url:{g}"));
            s14.icon_url(g)
        },
        move |tag| {
            let id = {
                let mut next = nx1.borrow_mut();
                let id = *next;
                *next += 1;
                id
            };
            l_create
                .borrow_mut()
                .push(format!("create-xule:{tag}:{id}"));
            id
        },
        move |g| {
            l16.borrow_mut().push(format!("label:{g}"));
            s16.label(g)
        },
        move |el, name, value| {
            l17.borrow_mut()
                .push(format!("set-attr:{el}:{name}:{value}"));
        },
        move |el, cls| {
            l18.borrow_mut().push(format!("class-add:{el}:{cls}"));
        },
        move |el, g| {
            l19.borrow_mut().push(format!("set-group:{el}:{g}"));
        },
        move |sep, el| {
            l20.borrow_mut().push(format!("before:{sep}:{el}"));
        },
        move |menu, sel| {
            l21.borrow_mut().push(format!(
                "query-all:{menu}:{sel}:{}",
                s21.items
                    .iter()
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            s21.items.clone()
        },
        move |item| {
            l22.borrow_mut().push(format!("delete-group:{item}"));
        },
        move |item| {
            l23.borrow_mut().push(format!("remove:{item}"));
        },
        move |t, cls| {
            let has = s24.item_class_set.contains(&t);
            l24.borrow_mut()
                .push(format!("class-contains:{t}:{cls}:{has}"));
            has
        },
        move |t| {
            l25.borrow_mut().push(format!("target-group-read:{t}"));
            s25.target_group(t)
        },
        move || {
            l26.borrow_mut()
                .push(format!("context-tab-read:{}", s26.context_tab));
            s26.context_tab
        },
        move |ct| {
            l27.borrow_mut().push(format!("multiselected-probe:{ct}"));
            s27.multiselected.contains(&ct)
        },
        move || {
            l28.borrow_mut().push("selected-tabs".to_string());
            s28.selected_tabs.clone()
        },
        move |g, tabs| {
            l29.borrow_mut().push(format!(
                "add-tabs:{g}:{}",
                tabs.iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
    );
}

fn scen() -> Scen {
    Scen {
        menu: 1,
        separator: 2,
        context_tab: 10,
        multiselected: vec![],
        selected_tabs: vec![20, 21],
        tab_groups: vec![],
        zen_folders: vec![],
        live_folders: vec![],
        space_ids: vec![],
        active_workspace: Some(100),
        tab_groups_of_tabs: vec![],
        icon_urls: vec![],
        labels: vec![],
        items: vec![],
        item_class_set: vec![],
        target_groups: vec![],
    }
}

fn stored() -> Rc<RefCell<Stored>> {
    Rc::new(RefCell::new(Stored {
        popupshowing: None,
        popuphidden: None,
        command: None,
    }))
}

/// The effect-order reference — a different shape (the kept-set
/// via partition; the per-group probe sequence mirrors the
/// filter's read order with the || short-circuit).
fn reference_showing(s: &Scen, next_xule_start: u64) -> Vec<String> {
    let mut log = Vec::new();
    // (the registration prefix — the by-id lookup + the THREE
    // registrations IN ORDER.)
    log.push(format!("get-by-id:context_zenMoveToFolder:{}", s.menu));
    log.push(format!("register:{}:popupshowing", s.menu));
    log.push(format!("register:{}:popuphidden", s.menu));
    log.push(format!("register:{}:command", s.menu));
    // (the separator query — FIRE-time.)
    log.push(format!(
        "query-selector:{}:menuseparator:{}",
        s.menu, s.separator
    ));
    // (the tabs ternary.)
    log.push(format!("context-tab-read:{}", s.context_tab));
    log.push(format!("multiselected-probe:{}", s.context_tab));
    let multiselected = s.multiselected.contains(&s.context_tab);
    let tabs: Vec<u64> = if multiselected {
        log.push("selected-tabs".to_string());
        s.selected_tabs.clone()
    } else {
        vec![s.context_tab]
    };
    // (the tab-groups read + the per-group filter probes.)
    log.push("tab-groups-read".to_string());
    let mut keep: Vec<u64> = Vec::new();
    for &g in &s.tab_groups {
        // (the THREE consts — read unconditionally.)
        log.push(format!("zen-probe:{g}"));
        log.push(format!("live-probe:{g}"));
        log.push(format!("space-id:{g}:zen-workspace-id"));
        let zen = s.zen_folders.contains(&g);
        let live = s.live_folders.contains(&g);
        let space_id = s.space_id(g);
        // (the || chain: !zen → short-circuit; zen && live →
        // short-circuit BEFORE the activeWorkspace read.)
        if !zen || live {
            continue;
        }
        log.push("active-workspace".to_string());
        if space_id != s.active_workspace {
            continue;
        }
        // (the some() — short-circuits on the first match.)
        let mut inside = false;
        for &t in &tabs {
            log.push(format!("tab-group:{t}"));
            if s.tab_group(t) == Some(g) {
                inside = true;
                break;
            }
        }
        if !inside {
            keep.push(g);
        }
    }
    // (the hidden write.)
    log.push(format!("set-hidden:{}:{}", s.separator, keep.is_empty()));
    // (the menu-item build per kept group.)
    for (i, &g) in keep.iter().enumerate() {
        let menu_item = next_xule_start + i as u64;
        log.push(format!("icon-url:{g}"));
        log.push(format!("create-xule:menuitem:{menu_item}"));
        log.push(format!("label:{g}"));
        log.push(format!("set-attr:{menu_item}:label:{}", s.label(g)));
        log.push(format!(
            "class-add:{menu_item}:context-zen-move-to-folder-item"
        ));
        if let Some(icon) = s.icon_url(g) {
            log.push(format!("set-attr:{menu_item}:image:{icon}"));
        }
        log.push(format!("set-group:{menu_item}:{g}"));
        log.push(format!("before:{}:{menu_item}", s.separator));
    }
    log
}

#[test]
fn unit_registration_order() {
    // M1+M2: the by-id literal + the THREE registrations IN
    // ORDER.
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    assert_eq!(
        *log.borrow(),
        vec![
            "get-by-id:context_zenMoveToFolder:1".to_string(),
            "register:1:popupshowing".to_string(),
            "register:1:popuphidden".to_string(),
            "register:1:command".to_string(),
        ]
    );
}

#[test]
fn unit_fire_time_semantics() {
    // M3: NOTHING runs at registration — the separator query is
    // FIRE-time («menuseparator» VERBATIM).
    let s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    assert!(
        !log.borrow()
            .iter()
            .any(|e| e.starts_with("query-selector:")),
        "log={:?}",
        log.borrow()
    );
    // (the host fires popupshowing.)
    let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
    callback(0);
    assert!(
        log.borrow()
            .contains(&"query-selector:1:menuseparator:2".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_tabs_ternary_selected() {
    // M4: multiselected → selectedTabs.
    let mut s = scen();
    s.multiselected = vec![10];
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
    callback(0);
    assert!(
        log.borrow().contains(&"selected-tabs".to_string()),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_tabs_ternary_singleton() {
    // M4b: NOT multiselected → [contextTab] (the singleton —
    // the some() check probes it).
    let mut s = scen();
    s.tab_groups = vec![5];
    s.zen_folders = vec![5];
    s.space_ids = vec![(5, Some(100))];
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
    callback(0);
    let rec = log.borrow().clone();
    // (the singleton [10] — the some() probe runs against tab 10.)
    assert!(rec.contains(&"tab-group:10".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"set-group:100:5".to_string()), "rec={rec:?}");
}

#[test]
fn unit_filter_composition_and_hidden() {
    // M5+M6: the Q1120 predicate composition (the five seams
    // forwarded) + hidden = (length === 0).
    let mut s = scen();
    s.tab_groups = vec![5, 6, 7];
    s.zen_folders = vec![5, 6]; // 7 NOT zen → out.
    s.space_ids = vec![(5, Some(100)), (6, Some(200))]; // 6 wrong workspace → out.
    s.tab_groups_of_tabs = vec![(10, Some(99))]; // 10's group ≠ 5 → 5 stays.
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
    callback(0);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"set-hidden:2:false".to_string()),
        "rec={rec:?}"
    );
    assert!(rec.contains(&"set-group:100:5".to_string()), "rec={rec:?}");
    // (6 and 7 produce NO menu items.)
    assert!(
        !rec.iter()
            .any(|e| e.starts_with("set-group:") && (e.ends_with(":6") || e.ends_with(":7"))),
        "rec={rec:?}"
    );
}

#[test]
fn unit_menuitem_build_order_and_conditional_image() {
    // M7+M7b: the build ORDER (create → label → class → image →
    // _group → before) + the falsy icon → NO image attribute.
    let mut s = scen();
    s.tab_groups = vec![5, 6];
    s.zen_folders = vec![5, 6];
    s.space_ids = vec![(5, Some(100)), (6, Some(100))];
    s.tab_groups_of_tabs = vec![(10, Some(99))];
    s.labels = vec![(5, "Folder A".to_string()), (6, "F".to_string())];
    s.icon_urls = vec![(5, Some("icon5".to_string()))]; // (6 → None → falsy.)
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
    callback(0);
    let rec = log.borrow().clone();
    let idx = |x: &str| rec.iter().position(|e| e == x).unwrap_or(usize::MAX);
    // (group 5 — the image present.)
    assert!(
        idx("create-xule:menuitem:100") < idx("set-attr:100:label:Folder A"),
        "rec={rec:?}"
    );
    assert!(
        idx("set-attr:100:label:Folder A") < idx("class-add:100:context-zen-move-to-folder-item"),
        "rec={rec:?}"
    );
    assert!(
        idx("class-add:100:context-zen-move-to-folder-item") < idx("set-attr:100:image:icon5"),
        "rec={rec:?}"
    );
    assert!(
        idx("set-attr:100:image:icon5") < idx("set-group:100:5"),
        "rec={rec:?}"
    );
    assert!(idx("set-group:100:5") < idx("before:2:100"), "rec={rec:?}");
    // (group 6 — the falsy icon → NO image.)
    assert!(
        !rec.iter()
            .any(|e| e.starts_with("set-attr:101:") && e.contains(":image:")),
        "rec={rec:?}"
    );
}

#[test]
fn unit_popuphidden_body() {
    // M8: queryAll literal; delete _group FIRST, then remove,
    // per item.
    let mut s = scen();
    s.items = vec![30, 31];
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().popuphidden.take().expect("popuphidden");
    callback(0);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"query-all:1:.context-zen-move-to-folder-item:30,31".to_string()),
        "rec={rec:?}"
    );
    let idx = |x: &str| rec.iter().position(|e| e == x).unwrap_or(usize::MAX);
    assert!(idx("delete-group:30") < idx("remove:30"), "rec={rec:?}");
    assert!(idx("remove:30") < idx("delete-group:31"), "rec={rec:?}");
}

#[test]
fn unit_command_guards() {
    // M9: classList miss → RETURN; _group falsy → RETURN.
    let mut s = scen();
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().command.take().expect("command");
    // (99 NOT in the class set.)
    callback(99);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"class-contains:99:context-zen-move-to-folder-item:false".to_string()),
        "rec={rec:?}"
    );
    assert!(
        !rec.iter().any(|e| e.starts_with("target-group-read:")),
        "rec={rec:?}"
    );
    // (_group falsy.)
    s.item_class_set = vec![30];
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let st2 = stored();
    let nx2 = Rc::new(RefCell::new(100));
    run(&s, &log2, &st2, &nx2);
    let mut callback2 = st2.borrow_mut().command.take().expect("command");
    callback2(30);
    let rec2 = log2.borrow().clone();
    assert!(
        rec2.contains(&"target-group-read:30".to_string()),
        "rec2={rec2:?}"
    );
    assert!(
        !rec2.iter().any(|e| e.starts_with("add-tabs:")),
        "rec2={rec2:?}"
    );
}

#[test]
fn unit_command_full_pass_second_ternary() {
    // M9d: the full pass — the tabs ternary recomputed (the
    // SECOND computation) + addTabs.
    let mut s = scen();
    s.item_class_set = vec![30];
    s.target_groups = vec![(30, Some(5))];
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    let mut callback = st.borrow_mut().command.take().expect("command");
    callback(30);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"add-tabs:5:10".to_string()), "rec={rec:?}");
    // (the context-tab read happens ONCE in the command body.)
    assert_eq!(
        rec.iter()
            .filter(|e| e.starts_with("context-tab-read:"))
            .count(),
        1,
        "rec={rec:?}"
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (group shapes × zen sets × workspace mismatch)
    // against the independent reference — the popupshowing body.
    let group_shapes = vec![vec![], vec![5u64], vec![5u64, 6u64], vec![5u64, 6u64, 7u64]];
    let zen_sets = vec![vec![], vec![5u64], vec![5u64, 6u64, 7u64]];
    for groups in group_shapes {
        for zen in zen_sets.clone() {
            let mut s = scen();
            s.tab_groups = groups.clone();
            s.zen_folders = zen.clone();
            // (6 gets the WRONG workspace — the mismatch path.)
            s.space_ids = groups
                .iter()
                .map(|&g| (g, if g == 6 { Some(999) } else { Some(100) }))
                .collect();
            s.tab_groups_of_tabs = vec![(10, Some(99))];
            s.labels = groups.iter().map(|&g| (g, format!("L{g}"))).collect();
            s.icon_urls = vec![(5, Some("i5".to_string()))];
            let log = Rc::new(RefCell::new(Vec::new()));
            let st = stored();
            let nx = Rc::new(RefCell::new(100));
            run(&s, &log, &st, &nx);
            let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
            callback(0);
            assert_eq!(
                *log.borrow(),
                reference_showing(&s, 100),
                "groups={groups:?} zen={zen:?}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let mut s = scen();
    s.tab_groups = vec![5];
    s.zen_folders = vec![5];
    s.space_ids = vec![(5, Some(100))];
    s.tab_groups_of_tabs = vec![(10, Some(99))];
    s.labels = vec![(5, "L5".to_string())];
    let want = reference_showing(&s, 100);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let st = stored();
        let nx = Rc::new(RefCell::new(100));
        run(&s, &log, &st, &nx);
        let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
        callback(0);
        assert_eq!(*log.borrow(), want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // P21-style: the handles are OPAQUE — u64::MAX menu/
    // separator/groups travel verbatim (identities, never
    // arithmetic).
    let mut s = scen();
    s.menu = u64::MAX;
    s.separator = u64::MAX - 1;
    s.context_tab = u64::MAX - 2;
    s.tab_groups = vec![u64::MAX - 3];
    s.zen_folders = vec![u64::MAX - 3];
    s.space_ids = vec![(u64::MAX - 3, Some(100))];
    s.tab_groups_of_tabs = vec![(u64::MAX - 2, Some(0))];
    s.labels = vec![(u64::MAX - 3, "X".to_string())];
    s.icon_urls = vec![(u64::MAX - 3, Some("icon".to_string()))];
    let log = Rc::new(RefCell::new(Vec::new()));
    let st = stored();
    let nx = Rc::new(RefCell::new(100));
    run(&s, &log, &st, &nx);
    assert_eq!(
        log.borrow()[0],
        format!("get-by-id:context_zenMoveToFolder:{}", u64::MAX)
    );
    let mut callback = st.borrow_mut().popupshowing.take().expect("popupshowing");
    callback(0);
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&"set-attr:100:image:icon".to_string()),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("before:{}:100", u64::MAX - 1)),
        "rec={rec:?}"
    );
}
