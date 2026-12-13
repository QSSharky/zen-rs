// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::{import_themes, FileImportEvent};

type Log = Rc<RefCell<Vec<String>>>;
type Callback = Box<dyn FnMut()>;

const TIMEOUT_WARN: &str = "[ZenSettings:ZenMods]: Import timeout reached, aborting.";
const CANCEL_WARN: &str = "[ZenSettings:ZenMods]: Import cancelled by user.";
const IMPORT_ERROR: &str = "[ZenSettings:ZenMods]: Error while importing mods:";

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn new_store() -> Rc<RefCell<Vec<(String, Callback)>>> {
    Rc::new(RefCell::new(Vec::new()))
}

fn get_element_handle(
    log: &Log,
    error_box: Option<String>,
    success_box: Option<String>,
) -> impl FnMut(&str) -> Option<String> {
    let l = log.clone();
    move |id: &str| {
        l.borrow_mut().push(format!("get:{id}"));
        if id == "zenThemeMarketplaceImportFailure" {
            error_box.clone()
        } else {
            success_box.clone()
        }
    }
}

fn set_box_hidden_handle(log: &Log) -> impl Fn(&String, bool) {
    let l = log.clone();
    move |tag: &String, hidden: bool| {
        l.borrow_mut().push(format!("hidden:{tag}:{hidden}"));
    }
}

fn create_input_handle(log: &Log) -> impl FnMut(&str) -> String {
    let l = log.clone();
    move |tag: &str| {
        l.borrow_mut().push(format!("create:{tag}"));
        "file-input".to_string()
    }
}

fn set_input_type_handle(log: &Log) -> impl FnMut(&String, &str) {
    let l = log.clone();
    move |input: &String, value: &str| {
        l.borrow_mut().push(format!("type:{input}:{value}"));
    }
}

fn set_input_accept_handle(log: &Log) -> impl FnMut(&String, &str) {
    let l = log.clone();
    move |input: &String, value: &str| {
        l.borrow_mut().push(format!("accept:{input}:{value}"));
    }
}

fn set_input_display_handle(log: &Log) -> impl FnMut(&String, &str) {
    let l = log.clone();
    move |input: &String, value: &str| {
        l.borrow_mut().push(format!("display:{input}:{value}"));
    }
}

fn set_input_attribute_handle(log: &Log) -> impl FnMut(&String, &str, &str) {
    let l = log.clone();
    move |input: &String, name: &str, value: &str| {
        l.borrow_mut().push(format!("attr:{input}:{name}:{value}"));
    }
}

fn add_listener_handle(
    log: &Log,
    out: &Rc<RefCell<Vec<(String, Callback)>>>,
) -> impl FnMut(&String, &str, Callback) {
    let l = log.clone();
    let o = out.clone();
    move |input: &String, event: &str, cb: Callback| {
        l.borrow_mut().push(format!("listen:{event}:{input}"));
        o.borrow_mut().push((event.to_string(), cb));
    }
}

fn arm_timeout_handle(
    log: &Log,
    out: &Rc<RefCell<Vec<(String, Callback)>>>,
    counter: &Rc<RefCell<u64>>,
) -> impl FnMut(u64, Callback) -> u64 {
    let l = log.clone();
    let o = out.clone();
    let c = counter.clone();
    move |ms: u64, cb: Callback| {
        l.borrow_mut().push(format!("arm_timeout:{ms}"));
        o.borrow_mut().push(("timeout".to_string(), cb));
        let mut n = c.borrow_mut();
        *n += 1;
        *n
    }
}

fn clear_timeout_handle(log: &Log) -> impl Fn(&u64) {
    let l = log.clone();
    move |handle: &u64| {
        l.borrow_mut().push(format!("clear_timeout:{handle}"));
    }
}

fn click_handle(log: &Log) -> impl FnMut(&String) {
    let l = log.clone();
    move |input: &String| {
        l.borrow_mut().push(format!("click:{input}"));
    }
}

fn warn_handle(log: &Log) -> impl Fn(&str) {
    let l = log.clone();
    move |message: &str| {
        l.borrow_mut().push(format!("warn:{message}"));
    }
}

fn error_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |message: &str| {
        l.borrow_mut().push(format!("error:{message}"));
    }
}

fn remove_handle(log: &Log) -> impl FnMut(&String) {
    let l = log.clone();
    move |input: &String| {
        l.borrow_mut().push(format!("remove:{input}"));
    }
}

fn run_import_handle(log: &Log, outcome: Result<(), ()>) -> impl FnOnce() -> Result<(), ()> {
    let l = log.clone();
    move || {
        l.borrow_mut().push("run_import".to_string());
        outcome
    }
}

fn fire_by_name(store: &Rc<RefCell<Vec<(String, Callback)>>>, wanted: &str) {
    let count = store.borrow().len();
    for i in 0..count {
        if store.borrow()[i].0 == wanted {
            (store.borrow_mut()[i].1)();
        }
    }
}

fn reference_import_themes(
    log: &mut Vec<String>,
    event: FileImportEvent,
    outcome: Result<(), ()>,
    fire: bool,
    error_box: Option<&str>,
    success_box: Option<&str>,
) {
    // Independent test reference for the observed contract
    // `_importThemes()` (zen-settings.js:185-257): error-box lookup
    // FIRST, success-box SECOND, then the reversed hidden reset
    // (success then error), input creation with the five verbatim
    // configs, executor wiring (change listener, 60000 ms timeout,
    // cancel listener), click; the promise resolution (existing
    // promise() machinery): FileSelected proceeds through the import
    // body (Err -> error write + error box shown) then removes the
    // input; TimeoutReached/Cancelled abort BEFORE the removal
    // (recorded early-return quirk).
    log.push("get:zenThemeMarketplaceImportFailure".to_string());
    log.push("get:zenThemeMarketplaceImportSuccess".to_string());
    if let Some(success) = success_box {
        log.push(format!("hidden:{success}:true"));
    }
    if let Some(error) = error_box {
        log.push(format!("hidden:{error}:true"));
    }
    log.push("create:input".to_string());
    log.push("type:file-input:file".to_string());
    log.push("accept:file-input:.json".to_string());
    log.push("display:file-input:none".to_string());
    log.push("attr:file-input:moz-accept:.json".to_string());
    log.push("attr:file-input:accept:.json".to_string());
    log.push("listen:change:file-input".to_string());
    log.push("arm_timeout:60000".to_string());
    log.push("listen:cancel:file-input".to_string());
    log.push("click:file-input".to_string());
    if matches!(event, FileImportEvent::FileSelected) {
        log.push("run_import".to_string());
        if outcome.is_err() {
            log.push(format!("error:{IMPORT_ERROR}"));
            if let Some(error) = error_box {
                log.push(format!("hidden:{error}:false"));
            }
        }
        log.push("remove:file-input".to_string());
    }
    if fire {
        match event {
            FileImportEvent::FileSelected => {
                log.push("clear_timeout:1".to_string());
            }
            FileImportEvent::TimeoutReached => {
                log.push(format!("warn:{TIMEOUT_WARN}"));
            }
            FileImportEvent::Cancelled => {
                log.push(format!("warn:{CANCEL_WARN}"));
                log.push("clear_timeout:1".to_string());
            }
        }
    }
}

#[test]
fn unit_file_selected_happy_path() {
    // Observed contract (zen-settings.js:185-257, Q0012): the full
    // skeleton for the FileSelected resolution — boxes reset, input
    // configured, executor wired, click, import body succeeds (Ok),
    // input removed. The event token is host-timing injected; the
    // resolution flows through the existing promise() machinery.
    let log = new_log();
    let store = new_store();
    let counter = Rc::new(RefCell::new(0));
    import_themes(
        get_element_handle(
            &log,
            Some("error-box".to_string()),
            Some("success-box".to_string()),
        ),
        set_box_hidden_handle(&log),
        create_input_handle(&log),
        set_input_type_handle(&log),
        set_input_accept_handle(&log),
        set_input_display_handle(&log),
        set_input_attribute_handle(&log),
        add_listener_handle(&log, &store),
        arm_timeout_handle(&log, &store, &counter),
        clear_timeout_handle(&log),
        click_handle(&log),
        warn_handle(&log),
        error_handle(&log),
        remove_handle(&log),
        FileImportEvent::FileSelected,
        run_import_handle(&log, Ok(())),
    );
    let mut expected = Vec::new();
    reference_import_themes(
        &mut expected,
        FileImportEvent::FileSelected,
        Ok(()),
        false,
        Some("error-box"),
        Some("success-box"),
    );
    assert_eq!(log.borrow().as_slice(), expected.as_slice());
}

#[test]
fn unit_null_file_and_cancel_skip_removal() {
    // Recorded early-return quirk (:234-236): a falsy resolution
    // (TimeoutReached -> resolve(null), Cancelled -> PendingForever)
    // returns BEFORE the trailing `if (input) input.remove()` — the
    // input element leaks in the DOM; the log ends at the click.
    for event in [FileImportEvent::TimeoutReached, FileImportEvent::Cancelled] {
        let log = new_log();
        let store = new_store();
        let counter = Rc::new(RefCell::new(0));
        import_themes(
            get_element_handle(&log, Some("error-box".to_string()), None),
            set_box_hidden_handle(&log),
            create_input_handle(&log),
            set_input_type_handle(&log),
            set_input_accept_handle(&log),
            set_input_display_handle(&log),
            set_input_attribute_handle(&log),
            add_listener_handle(&log, &store),
            arm_timeout_handle(&log, &store, &counter),
            clear_timeout_handle(&log),
            click_handle(&log),
            warn_handle(&log),
            error_handle(&log),
            remove_handle(&log),
            event,
            run_import_handle(&log, Ok(())),
        );
        let mut expected = Vec::new();
        reference_import_themes(&mut expected, event, Ok(()), false, Some("error-box"), None);
        assert_eq!(log.borrow().as_slice(), expected.as_slice());
        assert!(!log.borrow().iter().any(|e| e.starts_with("remove:")));
        assert!(!log.borrow().iter().any(|e| e.starts_with("run_import")));
    }
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pin the verbatim strings the unit owns: the two box ids (failure
    // looked up FIRST :186-188, success SECOND :189-191), the hidden
    // reset order (success :193 BEFORE error :194 — reversed), the
    // input tag + five configs (type/accept/display/moz-accept/accept
    // :198-202), the listener names "change"/"cancel" (:207/:224), the
    // timeout 60000 (:221 — IMPORT_TIMEOUT_MS), both warn messages
    // (:218/:225) and the error message (:248).
    let log = new_log();
    let store = new_store();
    let counter = Rc::new(RefCell::new(0));
    import_themes(
        get_element_handle(
            &log,
            Some("error-box".to_string()),
            Some("success-box".to_string()),
        ),
        set_box_hidden_handle(&log),
        create_input_handle(&log),
        set_input_type_handle(&log),
        set_input_accept_handle(&log),
        set_input_display_handle(&log),
        set_input_attribute_handle(&log),
        add_listener_handle(&log, &store),
        arm_timeout_handle(&log, &store, &counter),
        clear_timeout_handle(&log),
        click_handle(&log),
        warn_handle(&log),
        error_handle(&log),
        remove_handle(&log),
        FileImportEvent::FileSelected,
        run_import_handle(&log, Ok(())),
    );
    let entries = log.borrow();
    assert_eq!(entries[0], "get:zenThemeMarketplaceImportFailure");
    assert_eq!(entries[1], "get:zenThemeMarketplaceImportSuccess");
    assert_eq!(entries[2], "hidden:success-box:true");
    assert_eq!(entries[3], "hidden:error-box:true");
    assert_eq!(entries[4], "create:input");
    assert_eq!(entries[5], "type:file-input:file");
    assert_eq!(entries[6], "accept:file-input:.json");
    assert_eq!(entries[7], "display:file-input:none");
    assert_eq!(entries[8], "attr:file-input:moz-accept:.json");
    assert_eq!(entries[9], "attr:file-input:accept:.json");
    assert_eq!(entries[10], "listen:change:file-input");
    assert_eq!(entries[11], "arm_timeout:60000");
    assert_eq!(entries[12], "listen:cancel:file-input");
    assert_eq!(entries[13], "click:file-input");
    assert_eq!(entries[14], "run_import");
    assert_eq!(entries[15], "remove:file-input");
}

#[test]
fn edge_case_domain_vs_reference() {
    // Witness domain: event (3) x run outcome (2) x callback firing
    // (2) = 12 combinations compared against the independent reference
    // model (the outcome matters only for FileSelected; firing appends
    // the callback effects after the sync skeleton — port artifact:
    // the host fires on the real event timing).
    for event in [
        FileImportEvent::FileSelected,
        FileImportEvent::TimeoutReached,
        FileImportEvent::Cancelled,
    ] {
        for outcome in [Ok(()), Err(())] {
            for fire in [true, false] {
                let log = new_log();
                let store = new_store();
                let counter = Rc::new(RefCell::new(0));
                import_themes(
                    get_element_handle(
                        &log,
                        Some("error-box".to_string()),
                        Some("success-box".to_string()),
                    ),
                    set_box_hidden_handle(&log),
                    create_input_handle(&log),
                    set_input_type_handle(&log),
                    set_input_accept_handle(&log),
                    set_input_display_handle(&log),
                    set_input_attribute_handle(&log),
                    add_listener_handle(&log, &store),
                    arm_timeout_handle(&log, &store, &counter),
                    clear_timeout_handle(&log),
                    click_handle(&log),
                    warn_handle(&log),
                    error_handle(&log),
                    remove_handle(&log),
                    event,
                    run_import_handle(&log, outcome),
                );
                if fire {
                    let wanted = match event {
                        FileImportEvent::FileSelected => "change",
                        FileImportEvent::TimeoutReached => "timeout",
                        FileImportEvent::Cancelled => "cancel",
                    };
                    fire_by_name(&store, wanted);
                }
                let mut expected = Vec::new();
                reference_import_themes(
                    &mut expected,
                    event,
                    outcome,
                    fire,
                    Some("error-box"),
                    Some("success-box"),
                );
                assert_eq!(
                    log.borrow().as_slice(),
                    expected.as_slice(),
                    "domain ({event:?}, {fire})"
                );
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: two calls produce two identical skeletons; each
    // call arms its OWN timeout (the handle counter distinguishes
    // 1 vs 2) — firing call 1's change callback clears handle 1 only
    // (no cross-call carry-over through the timeout slot).
    let log = new_log();
    let store = new_store();
    let counter = Rc::new(RefCell::new(0));
    for _ in 0..2 {
        import_themes(
            get_element_handle(
                &log,
                Some("error-box".to_string()),
                Some("success-box".to_string()),
            ),
            set_box_hidden_handle(&log),
            create_input_handle(&log),
            set_input_type_handle(&log),
            set_input_accept_handle(&log),
            set_input_display_handle(&log),
            set_input_attribute_handle(&log),
            add_listener_handle(&log, &store),
            arm_timeout_handle(&log, &store, &counter),
            clear_timeout_handle(&log),
            click_handle(&log),
            warn_handle(&log),
            error_handle(&log),
            remove_handle(&log),
            FileImportEvent::FileSelected,
            run_import_handle(&log, Ok(())),
        );
    }
    let mut one = Vec::new();
    reference_import_themes(
        &mut one,
        FileImportEvent::FileSelected,
        Ok(()),
        false,
        Some("error-box"),
        Some("success-box"),
    );
    let mut two = one.clone();
    two.extend_from_slice(&one);
    assert_eq!(log.borrow().as_slice(), two.as_slice());
    assert_eq!(store.borrow().len(), 6);
    fire_by_name(&store, "change");
    let entries = log.borrow();
    assert_eq!(entries[32], "clear_timeout:1");
    assert_eq!(entries[33], "clear_timeout:2");
}

#[test]
fn behavioral_consumer_click_listener_witness() {
    // Independent witness (distinct code path): the init consumer
    // registers this._importThemes on the import button's click
    // (:101 — ported in B063 init_import_export); the member itself
    // is invoked host-side. Callback effects: the change callback
    // clears the armed timeout (the `if (timeout)` dead-guard at
    // :208 is always true when the event fires — recorded quirk);
    // the timeout callback warns the verbatim abort message; the
    // cancel callback warns and clears without resolving
    // (PendingForever quirk, :224-227).
    let log = new_log();
    let store = new_store();
    let counter = Rc::new(RefCell::new(0));
    import_themes(
        get_element_handle(
            &log,
            Some("error-box".to_string()),
            Some("success-box".to_string()),
        ),
        set_box_hidden_handle(&log),
        create_input_handle(&log),
        set_input_type_handle(&log),
        set_input_accept_handle(&log),
        set_input_display_handle(&log),
        set_input_attribute_handle(&log),
        add_listener_handle(&log, &store),
        arm_timeout_handle(&log, &store, &counter),
        clear_timeout_handle(&log),
        click_handle(&log),
        warn_handle(&log),
        error_handle(&log),
        remove_handle(&log),
        FileImportEvent::FileSelected,
        run_import_handle(&log, Ok(())),
    );
    fire_by_name(&store, "change");
    let entries = log.borrow();
    assert_eq!(entries[16], "clear_timeout:1");
    drop(entries);
    fire_by_name(&store, "timeout");
    let entries = log.borrow();
    assert_eq!(
        entries[17],
        format!("warn:{TIMEOUT_WARN}"),
        "timeout callback warns the verbatim abort message"
    );
    drop(entries);
    fire_by_name(&store, "cancel");
    let entries = log.borrow();
    assert_eq!(entries[18], format!("warn:{CANCEL_WARN}"));
    assert_eq!(entries[19], "clear_timeout:1");
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial box/input tokens are DATA recorded
    // verbatim — the unit performs no parsing, escaping or
    // normalization; the literals (ids, configs, messages, 60000)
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
        let counter = Rc::new(RefCell::new(0));
        import_themes(
            get_element_handle(&log, Some(payload.to_string()), Some(payload.to_string())),
            set_box_hidden_handle(&log),
            create_input_handle(&log),
            set_input_type_handle(&log),
            set_input_accept_handle(&log),
            set_input_display_handle(&log),
            set_input_attribute_handle(&log),
            add_listener_handle(&log, &store),
            arm_timeout_handle(&log, &store, &counter),
            clear_timeout_handle(&log),
            click_handle(&log),
            warn_handle(&log),
            error_handle(&log),
            remove_handle(&log),
            FileImportEvent::FileSelected,
            run_import_handle(&log, Ok(())),
        );
        let entries = log.borrow();
        assert_eq!(entries[2], format!("hidden:{payload}:true"));
        assert_eq!(entries[3], format!("hidden:{payload}:true"));
        assert_eq!(entries[10], format!("listen:change:file-input"));
        assert_eq!(entries[11], "arm_timeout:60000");
    }
}
