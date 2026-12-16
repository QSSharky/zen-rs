// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::init;

type Log = Rc<RefCell<Vec<String>>>;
type UnloadListener = Box<dyn FnMut()>;
type ClickListener = Box<dyn FnMut(&String)>;
type DocListener = Box<dyn FnMut(bool)>;

const CHECK_ID: &str = "zenThemeMarketplaceCheckForUpdates";
const HEADER_ID: &str = "zenMarketplaceHeader";
const SUCCESS_ID: &str = "zenThemeMarketplaceUpdatesSuccess";
const FAILURE_ID: &str = "zenThemeMarketplaceUpdatesFailure";
const FINISHED_EVENT: &str = "ZenModsMarketplace:CheckForUpdatesFinished";

#[derive(Clone)]
struct Stores {
    unload: Rc<RefCell<Vec<(bool, UnloadListener)>>>,
    click: Rc<RefCell<Vec<ClickListener>>>,
    doc: Rc<RefCell<Vec<DocListener>>>,
}

impl Stores {
    fn new() -> Stores {
        Stores {
            unload: Rc::new(RefCell::new(Vec::new())),
            click: Rc::new(RefCell::new(Vec::new())),
            doc: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn get_element_handle(
    log: &Log,
    check: Option<String>,
    header: Option<String>,
    success: Option<String>,
    error: Option<String>,
) -> impl FnMut(&str) -> Option<String> + 'static {
    let l = log.clone();
    move |id: &str| {
        l.borrow_mut().push(format!("get:{id}"));
        match id {
            CHECK_ID => check.clone(),
            HEADER_ID => header.clone(),
            SUCCESS_ID => success.clone(),
            _ => error.clone(),
        }
    }
}

fn bootstrap_handle(log: &Log) -> impl FnMut() {
    let l = log.clone();
    move || {
        l.borrow_mut().push("bootstrap".to_string());
    }
}

fn build_toggle_handle(log: &Log) -> impl FnMut() -> String {
    let l = log.clone();
    move || {
        l.borrow_mut().push("build_toggle".to_string());
        "toggle-token".to_string()
    }
}

fn append_header_handle(log: &Log) -> impl FnMut(&String, &String) {
    let l = log.clone();
    move |header: &String, toggle: &String| {
        l.borrow_mut().push(format!("append:{header}:{toggle}"));
    }
}

fn init_import_export_handle(log: &Log) -> impl FnMut() {
    let l = log.clone();
    move || {
        l.borrow_mut().push("init_import_export".to_string());
    }
}

fn set_latch_handle(log: &Log) -> impl Fn(bool) {
    let l = log.clone();
    move |value: bool| {
        l.borrow_mut().push(format!("latch:{value}"));
    }
}

fn add_observer_handle(log: &Log) -> impl FnMut() {
    let l = log.clone();
    move || {
        l.borrow_mut().push("add_observer".to_string());
    }
}

fn remove_observer_handle(log: &Log) -> impl Fn() {
    let l = log.clone();
    move || {
        l.borrow_mut().push("remove_observer".to_string());
    }
}

fn add_unload_handle(log: &Log, stores: &Stores) -> impl FnMut(&str, bool, UnloadListener) {
    let l = log.clone();
    let u = stores.unload.clone();
    move |event: &str, once: bool, cb: UnloadListener| {
        l.borrow_mut().push(format!("unload:{event}:{once}"));
        u.borrow_mut().push((once, cb));
    }
}

fn build_mods_list_handle(log: &Log, outcome: Result<(), ()>) -> impl FnMut() -> Result<(), ()> {
    let l = log.clone();
    move || {
        l.borrow_mut().push("build_mods_list".to_string());
        outcome
    }
}

fn target_is_handle(log: &Log, matches: bool) -> impl Fn(&String) -> bool {
    let l = log.clone();
    move |event: &String| {
        l.borrow_mut().push(format!("target_is:{event}:{matches}"));
        matches
    }
}

fn prevent_default_handle(log: &Log) -> impl Fn() {
    let l = log.clone();
    move || {
        l.borrow_mut().push("prevent_default".to_string());
    }
}

fn event_disabled_handle(log: &Log) -> impl Fn(&String, bool) {
    let l = log.clone();
    move |event: &String, value: bool| {
        l.borrow_mut()
            .push(format!("event_disabled:{event}:{value}"));
    }
}

fn dispatch_handle(log: &Log) -> impl Fn(&str) {
    let l = log.clone();
    move |name: &str| {
        l.borrow_mut().push(format!("dispatch:{name}"));
    }
}

fn add_click_handle(log: &Log, stores: &Stores) -> impl FnMut(&String, &str, ClickListener) {
    let l = log.clone();
    let c = stores.click.clone();
    move |element: &String, event: &str, cb: ClickListener| {
        l.borrow_mut()
            .push(format!("click_register:{element}:{event}"));
        c.borrow_mut().push(cb);
    }
}

fn add_doc_handle(log: &Log, stores: &Stores) -> impl FnMut(&str, DocListener) {
    let l = log.clone();
    let d = stores.doc.clone();
    move |event: &str, cb: DocListener| {
        l.borrow_mut().push(format!("doc_listen:{event}"));
        d.borrow_mut().push(cb);
    }
}

fn updates_disabled_handle(log: &Log) -> impl Fn(&String, bool) {
    let l = log.clone();
    move |element: &String, value: bool| {
        l.borrow_mut()
            .push(format!("updates_disabled:{element}:{value}"));
    }
}

fn set_box_hidden_handle(log: &Log) -> impl Fn(&String, bool) {
    let l = log.clone();
    move |tag: &String, hidden: bool| {
        l.borrow_mut().push(format!("hidden:{tag}:{hidden}"));
    }
}

fn remove_doc_handle(log: &Log) -> impl Fn(&str) {
    let l = log.clone();
    move |event: &str| {
        l.borrow_mut().push(format!("remove_doc:{event}"));
    }
}

fn remove_click_handle(log: &Log) -> impl Fn(&String, &str) {
    let l = log.clone();
    move |element: &String, event: &str| {
        l.borrow_mut()
            .push(format!("remove_click:{element}:{event}"));
    }
}

fn mods_html_handle(log: &Log) -> impl Fn(&str) {
    let l = log.clone();
    move |value: &str| {
        l.borrow_mut().push(format!("mods_html:{value}"));
    }
}

fn do_not_rebuild_handle(log: &Log) -> impl Fn(bool) {
    let l = log.clone();
    move |value: bool| {
        l.borrow_mut().push(format!("do_not_rebuild:{value}"));
    }
}

#[allow(clippy::too_many_arguments)]
fn reference_init(
    log: &mut Vec<String>,
    check: Option<&str>,
    header: Option<&str>,
    latch: bool,
    gzen_missing: bool,
    build_err: bool,
) {
    // Independent test reference for the observed contract `init()`
    // (zen-settings.js:12-94): both lookups first (check-button,
    // header), combined falsy guard (:18-20), latch guard (:22-24),
    // conditional gZenMods bootstrap (:26-28), toggle build+append
    // (:30), init_import_export (:32), latch true (:34), prefs
    // observer + unload-once (:36-43), awaited build (:45 — Err
    // stops the sequence), click registration (:55), finished
    // listener (:57-78), unload cleanup (:80-93).
    log.push(format!("get:{CHECK_ID}"));
    log.push(format!("get:{HEADER_ID}"));
    if check.is_none() || header.is_none() {
        return;
    }
    if latch {
        return;
    }
    if gzen_missing {
        log.push("bootstrap".to_string());
    }
    log.push("build_toggle".to_string());
    log.push("append:header-token:toggle-token".to_string());
    log.push("init_import_export".to_string());
    log.push("latch:true".to_string());
    log.push("add_observer".to_string());
    log.push("unload:unload:true".to_string());
    log.push("build_mods_list".to_string());
    if build_err {
        return;
    }
    log.push("click_register:check-button:click".to_string());
    log.push(format!("doc_listen:{FINISHED_EVENT}"));
    log.push("unload:unload:false".to_string());
}

#[allow(clippy::too_many_arguments)]
fn run_init(
    log: &Log,
    stores: &Stores,
    check: Option<String>,
    header: Option<String>,
    success: Option<String>,
    error: Option<String>,
    latch: bool,
    gzen_missing: bool,
    build_outcome: Result<(), ()>,
    target_matches: bool,
) {
    init(
        get_element_handle(log, check, header, success, error),
        latch,
        gzen_missing,
        bootstrap_handle(log),
        build_toggle_handle(log),
        append_header_handle(log),
        init_import_export_handle(log),
        set_latch_handle(log),
        add_observer_handle(log),
        remove_observer_handle(log),
        add_unload_handle(log, stores),
        build_mods_list_handle(log, build_outcome),
        target_is_handle(log, target_matches),
        prevent_default_handle(log),
        event_disabled_handle(log),
        dispatch_handle(log),
        add_click_handle(log, stores),
        add_doc_handle(log, stores),
        updates_disabled_handle(log),
        set_box_hidden_handle(log),
        remove_doc_handle(log),
        remove_click_handle(log),
        mods_html_handle(log),
        do_not_rebuild_handle(log),
    );
}

#[test]
fn unit_full_skeleton_sequence() {
    // Observed contract (zen-settings.js:12-94, Q0001): the full
    // skeleton — lookups, guards passed, bootstrap (missing), toggle
    // build+append, init_import_export, latch true, observer +
    // unload-once, awaited build (Ok), click registration, finished
    // listener, unload cleanup registration.
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        true,
        Ok(()),
        true,
    );
    let mut expected = Vec::new();
    reference_init(
        &mut expected,
        Some("check-button"),
        Some("header-token"),
        false,
        true,
        false,
    );
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn unit_guards_shapes() {
    // Guard shapes: (:18-20) either lookup falsy -> BOTH lookups
    // already happened, then return (no further effects); (:22-24)
    // latch already set -> return after the lookups; the gZenMods
    // bootstrap (:26-28) fires only while window.gZenMods is
    // missing.
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        None,
        Some("header-token".to_string()),
        None,
        None,
        false,
        true,
        Ok(()),
        true,
    );
    assert_eq!(
        log.borrow().as_slice(),
        [format!("get:{CHECK_ID}"), format!("get:{HEADER_ID}")].as_slice()
    );
    let log2 = new_log();
    let stores2 = Stores::new();
    run_init(
        &log2,
        &stores2,
        Some("check-button".to_string()),
        None,
        None,
        None,
        false,
        true,
        Ok(()),
        true,
    );
    assert_eq!(
        log2.borrow().as_slice(),
        [format!("get:{CHECK_ID}"), format!("get:{HEADER_ID}")].as_slice()
    );
    let log3 = new_log();
    let stores3 = Stores::new();
    run_init(
        &log3,
        &stores3,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        None,
        None,
        true,
        false,
        Ok(()),
        true,
    );
    assert_eq!(
        log3.borrow().as_slice(),
        [format!("get:{CHECK_ID}"), format!("get:{HEADER_ID}")].as_slice()
    );
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pin the verbatim strings the unit owns: the four element ids
    // (:14/:16/:64/:67), the unload event name with the once-flags
    // (:38/:42 true, :80 no options), "click" (:55), the finished
    // event name (:58/:84), "ZenCheckForModUpdates" (:87), the
    // innerHTML "" value (:91) and the false literals (:60/:92).
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        true,
    );
    let entries = log.borrow();
    assert_eq!(entries[0], format!("get:{CHECK_ID}"));
    assert_eq!(entries[1], format!("get:{HEADER_ID}"));
    assert_eq!(entries.len(), 12, "no bootstrap when gZenMods present");
    assert_eq!(entries[2], "build_toggle");
    assert_eq!(entries[3], "append:header-token:toggle-token");
    assert_eq!(entries[4], "init_import_export");
    assert_eq!(entries[5], "latch:true");
    assert_eq!(entries[6], "add_observer");
    assert_eq!(entries[7], "unload:unload:true");
    assert_eq!(entries[8], "build_mods_list");
    assert_eq!(entries[9], "click_register:check-button:click");
    assert_eq!(entries[10], format!("doc_listen:{FINISHED_EVENT}"));
    assert_eq!(entries[11], "unload:unload:false");
}

#[test]
fn edge_case_domain_vs_reference() {
    // Witness domain: check-presence x header-presence x latch x
    // gZenMods-missing x build-outcome = 32 combinations compared
    // against the independent reference model (guards, bootstrap and
    // the awaited-build stop all re-derived).
    for check in [Some("check-button".to_string()), None] {
        for header in [Some("header-token".to_string()), None] {
            for latch in [true, false] {
                for gzen_missing in [true, false] {
                    for build_outcome in [Ok(()), Err(())] {
                        let log = new_log();
                        let stores = Stores::new();
                        run_init(
                            &log,
                            &stores,
                            check.clone(),
                            header.clone(),
                            Some("success-box".to_string()),
                            Some("error-box".to_string()),
                            latch,
                            gzen_missing,
                            build_outcome,
                            true,
                        );
                        let mut expected = Vec::new();
                        reference_init(
                            &mut expected,
                            check.as_deref(),
                            header.as_deref(),
                            latch,
                            gzen_missing,
                            build_outcome.is_err(),
                        );
                        assert_eq!(
                            log.borrow().as_slice(),
                            expected.as_slice(),
                            "domain (check={}, header={}, latch={}, missing={}, err={})",
                            check.is_some(),
                            header.is_some(),
                            latch,
                            gzen_missing,
                            build_outcome.is_err()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: two calls with identical inputs produce two
    // identical skeletons; the stores keep per-call listeners —
    // firing call 1's unload-once appends exactly one observer
    // removal (no cross-call carry-over).
    let log = new_log();
    let stores = Stores::new();
    for _ in 0..2 {
        run_init(
            &log,
            &stores,
            Some("check-button".to_string()),
            Some("header-token".to_string()),
            Some("success-box".to_string()),
            Some("error-box".to_string()),
            false,
            true,
            Ok(()),
            true,
        );
    }
    let mut one = Vec::new();
    reference_init(
        &mut one,
        Some("check-button"),
        Some("header-token"),
        false,
        true,
        false,
    );
    let mut two = one.clone();
    two.extend_from_slice(&one);
    assert_eq!(log.borrow().as_slice(), two.as_slice());
    assert_eq!(stores.unload.borrow().len(), 4);
    assert_eq!(stores.click.borrow().len(), 2);
    assert_eq!(stores.doc.borrow().len(), 2);
    (stores.unload.borrow_mut()[0].1)();
    assert_eq!(log.borrow().len(), two.len() + 1);
    assert_eq!(log.borrow()[two.len()], "remove_observer");
}

#[test]
fn behavioral_consumer_listeners_witness() {
    // Independent witness (distinct code path): the DOM elements
    // exist in the marketplace UI include (zenMarketplace.inc.xhtml
    // :24 button, :28-29 success/failure descriptions); the call
    // site of init() is host-side wiring (no src grep hit). Fired
    // listeners: the click closure (B062+B063 composition — target
    // identity is a host-side comparison seam), the finished
    // handler (both updates branches) and the unload cleanup (:80-93
    // — latch false, both removals, innerHTML "", flag false).
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        true,
    );
    let click_event = "click-event".to_string();
    (stores.click.borrow_mut()[0])(&click_event);
    {
        let entries = log.borrow();
        assert_eq!(entries[12], "target_is:click-event:true");
        assert_eq!(entries[13], "prevent_default");
        assert_eq!(entries[14], "event_disabled:click-event:true");
        assert_eq!(entries[15], "dispatch:ZenCheckForModUpdates");
    }
    (stores.doc.borrow_mut()[0])(true);
    (stores.doc.borrow_mut()[0])(false);
    {
        let entries = log.borrow();
        assert_eq!(entries[16], "updates_disabled:check-button:false");
        assert_eq!(entries[17], format!("get:{SUCCESS_ID}"));
        assert_eq!(entries[18], format!("get:{FAILURE_ID}"));
        assert_eq!(entries[19], "hidden:success-box:false");
        assert_eq!(entries[20], "hidden:error-box:true");
        assert_eq!(entries[21], "updates_disabled:check-button:false");
        assert_eq!(entries[22], format!("get:{SUCCESS_ID}"));
        assert_eq!(entries[23], format!("get:{FAILURE_ID}"));
        assert_eq!(entries[24], "hidden:success-box:true");
        assert_eq!(entries[25], "hidden:error-box:false");
    }
    (stores.unload.borrow_mut()[0].1)();
    (stores.unload.borrow_mut()[1].1)();
    {
        let entries = log.borrow();
        assert_eq!(entries[26], "remove_observer");
        assert_eq!(entries[27], "latch:false");
        assert_eq!(entries[28], format!("remove_doc:{FINISHED_EVENT}"));
        assert_eq!(entries[29], "remove_doc:ZenCheckForModUpdates");
        assert_eq!(entries[30], "remove_click:check-button:click");
        assert_eq!(entries[31], "mods_html:");
        assert_eq!(entries[32], "do_not_rebuild:false");
    }
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial element tokens are DATA recorded
    // verbatim — the unit performs no parsing, escaping or
    // normalization; the literals never vary; no panic on any
    // token, including through the fired finished handler.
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
        let stores = Stores::new();
        run_init(
            &log,
            &stores,
            Some(payload.to_string()),
            Some(payload.to_string()),
            Some(payload.to_string()),
            Some(payload.to_string()),
            false,
            false,
            Ok(()),
            true,
        );
        (stores.doc.borrow_mut()[0])(true);
        let entries = log.borrow();
        assert_eq!(entries[0], format!("get:{CHECK_ID}"));
        assert_eq!(entries[3], format!("append:{payload}:toggle-token"));
        assert_eq!(entries[15], format!("hidden:{payload}:false"));
        assert_eq!(entries[16], format!("hidden:{payload}:true"));
    }
}

// ---- P4 RETRO browser/components: per-branch tests for init() ----
// Host: marketplace.rs :313 (Q0001, zen-settings.js:12-94). Branches:
// the combined falsy guard (:18-20), the latch guard (:22-24), the
// gZenMods bootstrap condition (:26-28), the awaited-build stop (:45 —
// Err ends the sequence before the listeners), the click target
// identity (:48-52), the finished-handler updates branch (:70-76), the
// unload cleanup (:80-93), and the defensive Option guards on the
// success/failure boxes (JS `null.hidden` would throw — :71-75 sit
// INSIDE the listener but unguarded).

// Branch: either lookup falsy -> both lookups already happened, then
// return (:18-20) — two runs, one guard arm each side of the `||`.
#[test]
fn branch_guard_either_lookup_missing() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        None,
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        true,
        Ok(()),
        true,
    );
    assert_eq!(
        log.borrow().as_slice(),
        [format!("get:{CHECK_ID}"), format!("get:{HEADER_ID}")].as_slice()
    );

    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        None,
        None,
        None,
        false,
        true,
        Ok(()),
        true,
    );
    assert_eq!(
        log.borrow().as_slice(),
        [format!("get:{CHECK_ID}"), format!("get:{HEADER_ID}")].as_slice()
    );
}

// Branch: latch already set -> return after the lookups (:22-24); no
// bootstrap, no toggle, no listeners.
#[test]
fn branch_latch_set_returns() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        true,
        true,
        Ok(()),
        true,
    );
    assert_eq!(
        log.borrow().as_slice(),
        [format!("get:{CHECK_ID}"), format!("get:{HEADER_ID}")].as_slice()
    );
}

// Branch: the gZenMods bootstrap (:26-28) fires only while window
// .gZenMods is missing — two runs pin both arms.
#[test]
fn branch_gzen_bootstrap_conditional() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        true,
        Ok(()),
        true,
    );
    {
        let entries = log.borrow();
        assert_eq!(entries[2], "bootstrap", "missing -> bootstrap first");
        assert_eq!(entries.len(), 13);
    }

    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        true,
    );
    {
        let entries = log.borrow();
        assert!(!entries.iter().any(|e| e == "bootstrap"));
        assert_eq!(entries[2], "build_toggle");
        assert_eq!(entries.len(), 12);
    }
}

// Branch: the awaited build fails (:45) -> the sequence stops BEFORE
// the click registration, the finished listener and the cleanup
// listener (the latch/observer writes already happened).
#[test]
fn branch_build_err_stops_before_listeners() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Err(()),
        true,
    );
    assert_eq!(
        log.borrow().clone(),
        [
            format!("get:{CHECK_ID}"),
            format!("get:{HEADER_ID}"),
            "build_toggle".to_string(),
            "append:header-token:toggle-token".to_string(),
            "init_import_export".to_string(),
            "latch:true".to_string(),
            "add_observer".to_string(),
            "unload:unload:true".to_string(),
            "build_mods_list".to_string(),
        ]
    );
    assert!(stores.click.borrow().is_empty());
    assert!(stores.doc.borrow().is_empty());
    assert_eq!(stores.unload.borrow().len(), 1, "only the once-listener");
}

// Branch: the click target identity (:48-52) — match: preventDefault +
// disable + dispatch (Q0002+Q0006 composition); miss: nothing beyond
// the identity check itself.
#[test]
fn branch_click_target_match_and_miss() {
    let click_event = "click-event".to_string();

    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        true,
    );
    let before = log.borrow().len();
    (stores.click.borrow_mut()[0])(&click_event);
    assert_eq!(
        log.borrow()[before..],
        [
            "target_is:click-event:true",
            "prevent_default",
            "event_disabled:click-event:true",
            "dispatch:ZenCheckForModUpdates",
        ]
        .map(String::from)
    );

    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        false,
    );
    let before = log.borrow().len();
    (stores.click.borrow_mut()[0])(&click_event);
    assert_eq!(
        log.borrow()[before..],
        ["target_is:click-event:false".to_string()],
        "miss -> nothing beyond the identity check"
    );
}

// Branch: the finished handler (:57-78) — updates truthy: success
// shown, error hidden; falsy: the mirror. Both firings through ONE
// registered listener.
#[test]
fn branch_finished_updates_branches() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        true,
    );
    let before = log.borrow().len();
    (stores.doc.borrow_mut()[0])(true);
    assert_eq!(
        log.borrow()[before..],
        [
            "updates_disabled:check-button:false",
            format!("get:{SUCCESS_ID}").as_str(),
            format!("get:{FAILURE_ID}").as_str(),
            "hidden:success-box:false",
            "hidden:error-box:true",
        ]
    );
    let before = log.borrow().len();
    (stores.doc.borrow_mut()[0])(false);
    assert_eq!(
        log.borrow()[before..],
        [
            "updates_disabled:check-button:false",
            format!("get:{SUCCESS_ID}").as_str(),
            format!("get:{FAILURE_ID}").as_str(),
            "hidden:success-box:true",
            "hidden:error-box:false",
        ]
    );
}

// Branch: the unload cleanup (:80-93) — the once-listener removes the
// prefs observer; the cleanup listener resets the latch, removes both
// document listeners + the click listener, clears the mods list HTML
// and resets the rebuild flag.
#[test]
fn branch_unload_cleanup_sequence() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        Some("success-box".to_string()),
        Some("error-box".to_string()),
        false,
        false,
        Ok(()),
        true,
    );
    let before = log.borrow().len();
    (stores.unload.borrow_mut()[0].1)();
    assert_eq!(log.borrow()[before..], ["remove_observer".to_string()]);
    let before = log.borrow().len();
    (stores.unload.borrow_mut()[1].1)();
    assert_eq!(
        log.borrow()[before..],
        [
            "latch:false",
            format!("remove_doc:{FINISHED_EVENT}").as_str(),
            "remove_doc:ZenCheckForModUpdates",
            "remove_click:check-button:click",
            "mods_html:",
            "do_not_rebuild:false",
        ]
    );
}

// Branch (defensive divergence, pinned): the success/failure boxes
// missing -> the finished handler still re-enables the button and does
// the lookups, but writes no hidden state; JS `success.hidden` (:71)
// would throw a TypeError on null.
#[test]
fn branch_missing_update_boxes_skip_hidden_writes() {
    let log = new_log();
    let stores = Stores::new();
    run_init(
        &log,
        &stores,
        Some("check-button".to_string()),
        Some("header-token".to_string()),
        None,
        None,
        false,
        false,
        Ok(()),
        true,
    );
    let before = log.borrow().len();
    (stores.doc.borrow_mut()[0])(true);
    assert_eq!(
        log.borrow()[before..],
        [
            "updates_disabled:check-button:false",
            format!("get:{SUCCESS_ID}").as_str(),
            format!("get:{FAILURE_ID}").as_str(),
        ]
    );
}
