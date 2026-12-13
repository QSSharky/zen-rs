// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `#initUpdater` (Q0408). Original
// `src/zen/about/zen-about.js:180-194`: !MOZ_UPDATER guard hides the update
// section and returns (:181-184); button click listener calling
// this.#buttonAction?.() (:185-187); new AppUpdater() (:189); update listener
// wrapping onUpdateStatus (:190-191); addListener (:192); check() (:193).
// Consumer: constructor (:37). The updater object, listener objects and DOM
// elements are unported dependencies -> seams; Some(updater) mirrors the
// #updater assignment consumed later by stop_update_checks (B067, :196-203).
use rewritten_rust::zen::about::init_updater;

struct Updater {
    id: usize,
    log: Rc<RefCell<Vec<String>>>,
}

type ClickSlot = Rc<RefCell<Option<Box<dyn FnMut()>>>>;
type ListenerSlot = Rc<RefCell<Option<Box<dyn FnMut()>>>>;
type ModeSlot = Rc<RefCell<Option<usize>>>;

struct Wiring {
    log: Rc<RefCell<Vec<String>>>,
    click_slot: ClickSlot,
    listener_slot: ListenerSlot,
    action_mode: ModeSlot,
    created: Rc<RefCell<usize>>,
}

fn wiring() -> Wiring {
    Wiring {
        log: Rc::new(RefCell::new(Vec::<String>::new())),
        click_slot: Rc::new(RefCell::new(None)),
        listener_slot: Rc::new(RefCell::new(None)),
        action_mode: Rc::new(RefCell::new(None)),
        created: Rc::new(RefCell::new(0)),
    }
}

fn section_hidden_seam(log: &Rc<RefCell<Vec<String>>>) -> impl FnOnce(&mut (), bool) + 'static {
    let log = log.clone();
    move |_: &mut (), hidden: bool| log.borrow_mut().push(format!("section_hidden:{hidden}"))
}

fn click_seam(w: &Wiring) -> impl FnOnce(&mut (), Box<dyn FnMut() + 'static>) {
    let log = w.log.clone();
    let slot = w.click_slot.clone();
    move |_: &mut (), callback: Box<dyn FnMut()>| {
        log.borrow_mut().push("click_listener_added".to_string());
        *slot.borrow_mut() = Some(callback);
    }
}

fn action_seam(w: &Wiring) -> impl Fn() -> Option<Box<dyn FnMut() + 'static>> {
    let log = w.log.clone();
    let mode = w.action_mode.clone();
    move || match *mode.borrow() {
        None => None,
        Some(n) => {
            let log = log.clone();
            Some(Box::new(move || {
                log.borrow_mut().push(format!("action_fired:{n}"))
            }))
        }
    }
}

fn create_seam(w: &Wiring) -> impl FnOnce() -> Updater {
    let log = w.log.clone();
    let created = w.created.clone();
    move || {
        log.borrow_mut().push("updater_created".to_string());
        *created.borrow_mut() += 1;
        Updater {
            id: *created.borrow(),
            log: log.clone(),
        }
    }
}

fn make_seam(w: &Wiring) -> impl FnOnce() -> Box<dyn FnMut()> {
    let log = w.log.clone();
    move || {
        log.borrow_mut().push("listener_made".to_string());
        let log = log.clone();
        Box::new(move || log.borrow_mut().push("listener_fired".to_string()))
    }
}

fn add_seam(w: &Wiring) -> impl FnOnce(&mut Updater, Box<dyn FnMut()>) {
    let log = w.log.clone();
    let slot = w.listener_slot.clone();
    move |_: &mut Updater, callback: Box<dyn FnMut()>| {
        log.borrow_mut().push("listener_added".to_string());
        *slot.borrow_mut() = Some(callback);
    }
}

fn check_seam(w: &Wiring) -> impl FnOnce(&mut Updater) {
    let log = w.log.clone();
    move |_: &mut Updater| log.borrow_mut().push("check".to_string())
}

fn fire_click(w: &Wiring) {
    // Invoke the registered click listener in place (the slot stays owned by
    // the wiring; repeated clicks mirror repeated DOM events).
    if let Some(click) = w.click_slot.borrow_mut().as_mut() {
        click();
    }
}

fn reference_sequence() -> Vec<String> {
    // Independent reference (:185-193 order): click listener added ->
    // updater created -> listener made -> listener added -> check.
    vec![
        "click_listener_added".to_string(),
        "updater_created".to_string(),
        "listener_made".to_string(),
        "listener_added".to_string(),
        "check".to_string(),
    ]
}

fn run(w: &Wiring) -> Option<Updater> {
    let mut section = ();
    let mut button = ();
    init_updater(
        true,
        &mut section,
        section_hidden_seam(&w.log),
        &mut button,
        click_seam(w),
        action_seam(w),
        create_seam(w),
        make_seam(w),
        add_seam(w),
        check_seam(w),
    )
}

#[test]
fn unit_no_moz_updater_hides_and_returns_none() {
    // Guard (:181-184): section hidden = true; nothing else runs; None.
    let w = wiring();
    let mut section = ();
    let mut button = ();
    let result = init_updater(
        false,
        &mut section,
        section_hidden_seam(&w.log),
        &mut button,
        click_seam(&w),
        action_seam(&w),
        create_seam(&w),
        make_seam(&w),
        add_seam(&w),
        check_seam(&w),
    );
    assert!(result.is_none());
    assert_eq!(*w.log.borrow(), vec!["section_hidden:true".to_string()]);
}

#[test]
fn unit_moz_updater_full_registration() {
    let w = wiring();
    let updater = run(&w).expect("updater created when MOZ_UPDATER");
    assert_eq!(updater.id, 1); // the created object is the one returned.
    assert_eq!(*w.log.borrow(), reference_sequence());
    // The section stays visible: no hidden transition logged.
    assert!(!w
        .log
        .borrow()
        .iter()
        .any(|entry| entry.starts_with("section_hidden")));
}

#[test]
fn contract_pinned_order_and_literals() {
    // Pinned: statement order :185 -> :189 -> :190 -> :192 -> :193; the
    // click listener calls the CURRENT #buttonAction at click time (?.());
    // a nullish action is a silent no-op (:187).
    let w = wiring();
    run(&w);
    assert_eq!(*w.log.borrow(), reference_sequence());
    // Click with a nullish action: no-op, no witness appended.
    fire_click(&w);
    assert_eq!(w.log.borrow().len(), 5);
    // Click with an action present: it fires exactly once.
    *w.action_mode.borrow_mut() = Some(1);
    fire_click(&w);
    let mut expected = reference_sequence();
    expected.push("action_fired:1".to_string());
    assert_eq!(*w.log.borrow(), expected);
}

#[test]
fn edge_case_button_action_nullish_domain() {
    // Domain: action availability toggles between clicks; each click reads
    // the CURRENT action (?.() at :187 evaluates at click time, not at
    // registration time); repeated clicks with the same action fire each time.
    let w = wiring();
    run(&w);
    let modes: Vec<Option<usize>> = vec![None, None, Some(1), Some(1), Some(2)];
    let mut expected = reference_sequence();
    for mode in &modes {
        *w.action_mode.borrow_mut() = *mode; // set BEFORE the click.
        fire_click(&w);
        if let Some(n) = mode {
            expected.push(format!("action_fired:{n}"));
        }
        assert_eq!(*w.log.borrow(), expected);
    }
}

#[test]
fn no_state_deterministic() {
    // The function keeps no state: 20 independent wirings produce identical
    // sequences; the created updater id is 1 in each.
    for _ in 0..20 {
        let w = wiring();
        let updater = run(&w).expect("updater");
        assert_eq!(updater.id, 1);
        assert_eq!(*w.log.borrow(), reference_sequence());
    }
}

#[test]
fn behavioral_update_listener_family() {
    // Family: the boxed listener created at :190-191 (the object wrapping
    // onUpdateStatus) is the SAME object handed to addListener at :192 —
    // firing the stored listener produces the listener's witness; the
    // returned updater is the object stop_update_checks (B067) would later
    // consume via removeListener/stop (:200-201).
    let w = wiring();
    let updater = run(&w).expect("updater");
    let mut listener = w
        .listener_slot
        .borrow_mut()
        .take()
        .expect("update listener");
    listener();
    let mut expected = reference_sequence();
    expected.push("listener_fired".to_string());
    assert_eq!(*w.log.borrow(), expected);
    // The updater object carries its own identity through to the consumer.
    assert_eq!(updater.id, *w.created.borrow());
}

#[test]
fn adversarial_seam_panic_propagates_and_skips_rest() {
    // JS semantics: no try/catch at :180-194 — a throw from new AppUpdater()
    // (:189) propagates; addListener (:192) and check (:193) are skipped.
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let w = wiring();
    let create_throwing = {
        let log = w.log.clone();
        move || {
            log.borrow_mut().push("updater_created".to_string());
            panic!("AppUpdater constructor threw");
        }
    };
    let section_hidden = section_hidden_seam(&w.log);
    let click = click_seam(&w);
    let action = action_seam(&w);
    let make = make_seam(&w);
    let add = add_seam(&w);
    let check = check_seam(&w);
    let mut section = ();
    let mut button = ();
    let result = catch_unwind(AssertUnwindSafe(move || {
        init_updater(
            true,
            &mut section,
            section_hidden,
            &mut button,
            click,
            action,
            create_throwing,
            make,
            add,
            check,
        )
    }));
    assert!(result.is_err());
    // Click listener was added (:185-187) before the throw; nothing after.
    assert_eq!(
        *w.log.borrow(),
        vec![
            "click_listener_added".to_string(),
            "updater_created".to_string()
        ]
    );
}
