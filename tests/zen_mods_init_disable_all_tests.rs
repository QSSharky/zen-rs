// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::init_disable_all;

type Log = Rc<RefCell<Vec<String>>>;
type ToggleListener = Box<dyn FnMut(bool)>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn new_store() -> Rc<RefCell<Vec<ToggleListener>>> {
    Rc::new(RefCell::new(Vec::new()))
}

fn get_bool_pref_handle(log: &Log, are_disabled: bool) -> impl FnMut(&str, bool) -> bool {
    let l = log.clone();
    move |key: &str, default: bool| {
        l.borrow_mut().push(format!("get_pref:{key}:{default}"));
        are_disabled
    }
}

fn create_toggle_handle(log: &Log, token: String) -> impl FnMut(&str) -> String {
    let l = log.clone();
    move |tag: &str| {
        l.borrow_mut().push(format!("create:{tag}"));
        token.clone()
    }
}

fn set_class_name_handle(log: &Log) -> impl FnMut(&String, &str) {
    let l = log.clone();
    move |element: &String, value: &str| {
        l.borrow_mut().push(format!("class:{element}:{value}"));
    }
}

fn set_pressed_handle(log: &Log) -> impl FnMut(&String, bool) {
    let l = log.clone();
    move |element: &String, pressed: bool| {
        l.borrow_mut().push(format!("pressed:{element}:{pressed}"));
    }
}

fn set_l10n_handle(log: &Log) -> impl Fn(&String, &str) {
    let l = log.clone();
    move |element: &String, attr: &str| {
        l.borrow_mut().push(format!("l10n:{element}:{attr}"));
    }
}

fn add_toggle_listener_handle(
    log: &Log,
    out: &Rc<RefCell<Vec<ToggleListener>>>,
) -> impl FnMut(&String, ToggleListener) {
    let l = log.clone();
    let o = out.clone();
    move |element: &String, cb: ToggleListener| {
        l.borrow_mut().push(format!("listen_toggle:{element}"));
        o.borrow_mut().push(cb);
    }
}

fn fire_toggle_listener(out: &Rc<RefCell<Vec<ToggleListener>>>, pressed: bool) {
    let count = out.borrow().len();
    for i in 0..count {
        out.borrow_mut()[i](pressed);
    }
}

fn set_mods_display_handle(log: &Log) -> impl Fn(&str) {
    let l = log.clone();
    move |value: &str| {
        l.borrow_mut().push(format!("mods_display:{value}"));
    }
}

fn set_bool_pref_handle(log: &Log) -> impl Fn(&str, bool) {
    let l = log.clone();
    move |key: &str, value: bool| {
        l.borrow_mut().push(format!("set_pref:{key}:{value}"));
    }
}

fn reference_init_disable_all(
    log: &mut Vec<String>,
    are_disabled: bool,
    fire: bool,
    pressed: bool,
) {
    // Independent test reference for the observed contract
    // `_initDisableAll()` (zen-settings.js:109-142): getBoolPref of the
    // verbatim key with literal default false, create "moz-toggle",
    // className/pressed/l10n writes with the two ternary suffixes,
    // toggle listener (display ternary + setBoolPref negation + l10n),
    // tail guard display "none" when disabled, return the toggle.
    log.push("get_pref:zen.themes.disable-all:false".to_string());
    log.push("create:moz-toggle".to_string());
    log.push(
        "class:toggle-token:zenThemeMarketplaceItemPreferenceToggle zenThemeMarketplaceDisableAllToggle"
            .to_string(),
    );
    log.push(format!("pressed:toggle-token:{}", !are_disabled));
    log.push(format!(
        "l10n:toggle-token:zen-theme-disable-all-{}",
        if !are_disabled { "enabled" } else { "disabled" }
    ));
    log.push("listen_toggle:toggle-token".to_string());
    if are_disabled {
        log.push("mods_display:none".to_string());
    }
    if fire {
        log.push(format!(
            "mods_display:{}",
            if pressed { "" } else { "none" }
        ));
        log.push(format!("set_pref:zen.themes.disable-all:{}", !pressed));
        log.push(format!(
            "l10n:toggle-token:zen-theme-disable-all-{}",
            if pressed { "enabled" } else { "disabled" }
        ));
    }
}

#[test]
fn unit_are_disabled_false_flow_with_listener_fire() {
    // Observed contract (zen-settings.js:109-142, Q0004): pref read
    // ("zen.themes.disable-all", false) -> toggle creation -> className/
    // pressed/l10n writes -> listener registration -> tail guard. With
    // the pref false: pressed true, l10n suffix "enabled", NO tail
    // display write; the fired listener writes display "" (pressed true),
    // setBoolPref false (!pressed) and l10n suffix "enabled".
    let log = new_log();
    let store = new_store();
    let returned = init_disable_all(
        get_bool_pref_handle(&log, false),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    assert_eq!(returned, "toggle-token");
    fire_toggle_listener(&store, true);
    let mut expected = Vec::new();
    reference_init_disable_all(&mut expected, false, true, true);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn unit_are_disabled_true_tail_and_listener_mirror() {
    // Mirror flow (pref true): pressed false, l10n suffix "disabled",
    // tail guard writes display "none" (:137-139); the fired listener
    // with pressed false writes display "none", setBoolPref true
    // (!false) and l10n suffix "disabled".
    let log = new_log();
    let store = new_store();
    init_disable_all(
        get_bool_pref_handle(&log, true),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    fire_toggle_listener(&store, false);
    let mut expected = Vec::new();
    reference_init_disable_all(&mut expected, true, true, false);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pin the verbatim strings the unit owns: pref key
    // "zen.themes.disable-all" read AND written (:111/:130), default
    // literal false (:112), "moz-toggle" (:115), the className pair
    // (:117-118), the l10n prefix "zen-theme-disable-all-" with the two
    // ternary suffixes "enabled"/"disabled" (:123/:133), display values
    // ""/"none" (:129/:138), and the negations (!areModsDisabled,
    // !pressed); order: read -> create -> class -> pressed -> l10n ->
    // listener -> tail.
    let log = new_log();
    let store = new_store();
    init_disable_all(
        get_bool_pref_handle(&log, false),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    fire_toggle_listener(&store, true);
    let entries = log.borrow();
    assert_eq!(
        entries[0], "get_pref:zen.themes.disable-all:false",
        "pref read pins key + default literal"
    );
    assert_eq!(entries[1], "create:moz-toggle");
    assert!(entries[2]
        .ends_with(":zenThemeMarketplaceItemPreferenceToggle zenThemeMarketplaceDisableAllToggle"));
    assert_eq!(entries[3], "pressed:toggle-token:true");
    assert_eq!(
        entries[4],
        "l10n:toggle-token:zen-theme-disable-all-enabled"
    );
    assert_eq!(entries[5], "listen_toggle:toggle-token");
    assert_eq!(entries[6], "mods_display:");
    assert_eq!(entries[7], "set_pref:zen.themes.disable-all:false");
    assert_eq!(
        entries[8],
        "l10n:toggle-token:zen-theme-disable-all-enabled"
    );
}

#[test]
fn edge_case_domain_vs_reference() {
    // Witness domain: areModsDisabled x fire x pressed = 8 combinations
    // compared against the independent reference model on the full log
    // (init sequence + optional tail + optional fired listener).
    for are_disabled in [true, false] {
        for fire in [true, false] {
            for pressed in [true, false] {
                let log = new_log();
                let store = new_store();
                init_disable_all(
                    get_bool_pref_handle(&log, are_disabled),
                    create_toggle_handle(&log, "toggle-token".to_string()),
                    set_class_name_handle(&log),
                    set_pressed_handle(&log),
                    set_l10n_handle(&log),
                    add_toggle_listener_handle(&log, &store),
                    set_mods_display_handle(&log),
                    set_bool_pref_handle(&log),
                );
                if fire {
                    fire_toggle_listener(&store, pressed);
                }
                let mut expected = Vec::new();
                reference_init_disable_all(&mut expected, are_disabled, fire, pressed);
                assert_eq!(
                    log.borrow().as_slice(),
                    expected.as_slice(),
                    "domain ({are_disabled}, {fire}, {pressed})"
                );
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: two calls produce two independent init sequences
    // (create called twice); each listener registration is stored
    // separately — firing the FIRST call's listener appends exactly one
    // listener sequence (no cross-call carry-over).
    let log = new_log();
    let store = new_store();
    for _ in 0..2 {
        init_disable_all(
            get_bool_pref_handle(&log, false),
            create_toggle_handle(&log, "toggle-token".to_string()),
            set_class_name_handle(&log),
            set_pressed_handle(&log),
            set_l10n_handle(&log),
            add_toggle_listener_handle(&log, &store),
            set_mods_display_handle(&log),
            set_bool_pref_handle(&log),
        );
    }
    let mut two_inits = Vec::new();
    reference_init_disable_all(&mut two_inits, false, false, false);
    let doubled = two_inits.clone();
    two_inits.extend_from_slice(&doubled);
    assert_eq!(log.borrow().as_slice(), two_inits.as_slice());
    assert_eq!(store.borrow().len(), 2);
    fire_toggle_listener(&store, true);
    let mut listener_seq = Vec::new();
    reference_init_disable_all(&mut listener_seq, false, true, true);
    listener_seq.drain(..6);
    let mut with_fire = two_inits.clone();
    with_fire.extend_from_slice(&listener_seq);
    with_fire.extend_from_slice(&listener_seq);
    assert_eq!(log.borrow().as_slice(), with_fire.as_slice());
}

#[test]
fn behavioral_consumer_append_child_witness() {
    // Independent witness (distinct code path): the init() consumer
    // `header.appendChild(this._initDisableAll())` (:30) appends the
    // RETURNED token — the unit returns the very token create_toggle
    // produced (identity witness); the DOM append and the browser
    // capture (nsZenMultiWindowFeature.currentBrowser, :114) are
    // host-side (the l10n handle resolves them).
    let log = new_log();
    let store = new_store();
    let returned = init_disable_all(
        get_bool_pref_handle(&log, false),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    assert_eq!(returned, "toggle-token");
    let mut expected = Vec::new();
    reference_init_disable_all(&mut expected, false, false, false);
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial toggle tokens are DATA passed verbatim
    // through every seam (class/pressed/l10n/listener); the unit
    // performs no parsing, escaping or normalization; the literals
    // never vary; no panic on any token.
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
        "\" OR 1=1 --",
        "../../etc/passwd",
        "\u{0}nul\u{0}",
        "\u{200B}zwsp",
    ];
    for payload in payloads {
        let log = new_log();
        let store = new_store();
        let returned = init_disable_all(
            get_bool_pref_handle(&log, false),
            create_toggle_handle(&log, payload.to_string()),
            set_class_name_handle(&log),
            set_pressed_handle(&log),
            set_l10n_handle(&log),
            add_toggle_listener_handle(&log, &store),
            set_mods_display_handle(&log),
            set_bool_pref_handle(&log),
        );
        assert_eq!(returned, payload);
        fire_toggle_listener(&store, true);
        let entries = log.borrow();
        assert!(entries[2].contains(payload), "className token verbatim");
        assert!(entries[4].contains(payload), "l10n token verbatim");
        assert_eq!(entries[5], format!("listen_toggle:{payload}"));
        assert_eq!(
            entries[8],
            format!("l10n:{payload}:zen-theme-disable-all-enabled")
        );
    }
}

// ---- P4 RETRO browser/components: per-branch tests for _initDisableAll ----
// Host: marketplace.rs :202 (Q0004, zen-settings.js:109-142). Branches:
// the pref read drives pressed + the initial l10n suffix (both ternary
// arms :119/:123), the tail guard writes display "none" only when mods
// are disabled (:137-139), and the toggle listener mirrors `pressed`
// through the display ternary, the setBoolPref negation and the l10n
// suffix (:126-135).

// Branch: pref false -> pressed true, l10n "enabled", NO tail display
// write (the :137-139 guard stays silent).
#[test]
fn branch_pref_false_no_tail_write() {
    let log = new_log();
    let store = new_store();
    let returned = init_disable_all(
        get_bool_pref_handle(&log, false),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    assert_eq!(returned, "toggle-token");
    assert_eq!(store.borrow().len(), 1, "listener registered");
    let entries = log.borrow();
    assert!(entries.contains(&"pressed:toggle-token:true".to_string()));
    assert!(entries.contains(&"l10n:toggle-token:zen-theme-disable-all-enabled".to_string()));
    assert!(
        !entries.iter().any(|e| e.starts_with("mods_display")),
        "no tail write when mods enabled"
    );
}

// Branch: pref true -> pressed false, l10n "disabled" AND the tail guard
// writes display "none" (:137-139).
#[test]
fn branch_pref_true_tail_display_none() {
    let log = new_log();
    let store = new_store();
    init_disable_all(
        get_bool_pref_handle(&log, true),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    let entries = log.borrow();
    assert!(entries.contains(&"pressed:toggle-token:false".to_string()));
    assert!(entries.contains(&"l10n:toggle-token:zen-theme-disable-all-disabled".to_string()));
    assert_eq!(
        entries.last().map(String::as_str),
        Some("mods_display:none"),
        "tail guard is the last write"
    );
}

// Branch: listener fired with pressed=true (:126-135) -> display "",
// setBoolPref(false) = !pressed, l10n "enabled". Run with pref true so
// the tail write stays distinguishable from the listener writes.
#[test]
fn branch_listener_pressed_true_mirror() {
    let log = new_log();
    let store = new_store();
    init_disable_all(
        get_bool_pref_handle(&log, true),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    let before = log.borrow().len();
    fire_toggle_listener(&store, true);
    assert_eq!(
        log.borrow()[before..],
        [
            "mods_display:",
            "set_pref:zen.themes.disable-all:false",
            "l10n:toggle-token:zen-theme-disable-all-enabled",
        ]
        .map(String::from)
    );
}

// Branch: listener fired with pressed=false (:126-135) -> display
// "none", setBoolPref(true) = !pressed, l10n "disabled".
#[test]
fn branch_listener_pressed_false_mirror() {
    let log = new_log();
    let store = new_store();
    init_disable_all(
        get_bool_pref_handle(&log, false),
        create_toggle_handle(&log, "toggle-token".to_string()),
        set_class_name_handle(&log),
        set_pressed_handle(&log),
        set_l10n_handle(&log),
        add_toggle_listener_handle(&log, &store),
        set_mods_display_handle(&log),
        set_bool_pref_handle(&log),
    );
    let before = log.borrow().len();
    fire_toggle_listener(&store, false);
    assert_eq!(
        log.borrow()[before..],
        [
            "mods_display:none",
            "set_pref:zen.themes.disable-all:true",
            "l10n:toggle-token:zen-theme-disable-all-disabled",
        ]
        .map(String::from)
    );
}
