// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B240 (2026-12-27): backs queue Q1821 fillContainerPopup --
// original src/zen/little-window/ZenLittleWindowChrome.mjs:802 (the
// private method `#fillContainerPopup(aEvent)`). Ground truth: probe
// b240_probe.js 37/37 (pins P2.1-P2.7). Complexity 13 <= 20 -- the
// floor-7 test set (the GOAL section 3 rule); the pins fold 1:1
// (options carrier verbatim legs, exclude flow, guard silent, full
// order, verbatim literals, label flow, purity). State: Rc<RefCell>
// leg logs (bind-first for EVERY closure capture -- the E0597
// lesson, b235-b239).
#![forbid(unsafe_code)]
use rewritten_rust::zen::little_window::{fill_container_popup, ContainerMenuOptions};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn state() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

// P2.1: the options carrier -- ALL THREE boolean legs VERBATIM
// (true / true / false).
#[test]
fn t1_options_carrier_verbatim() {
    let log = state();
    let c = log.clone();
    fill_container_popup(
        3.0,
        move |o: ContainerMenuOptions| {
            c.borrow_mut().push(format!(
                "create:{}:{}:{}",
                o.is_context_menu, o.show_default_tab, o.show_add_container
            ));
        },
        false,
        |_a: &'static str| {},
        |_i: &'static str| "x".to_string(),
        |_v: String| {},
    );
    let l = log.borrow();
    assert_eq!(l.len(), 1, "t1 one create");
    assert_eq!(l[0], "create:true:true:false", "t1 verbatim legs");
}

// P2.2: the exclude leg flows into the carrier (the Q1820 getter
// output rides the parameter).
#[test]
fn t2_exclude_leg_flows() {
    let log = state();
    let c = log.clone();
    fill_container_popup(
        3.0,
        move |o: ContainerMenuOptions| {
            c.borrow_mut()
                .push(format!("exclude:{}", o.exclude_user_context_id));
        },
        false,
        |_a: &'static str| {},
        |_i: &'static str| "x".to_string(),
        |_v: String| {},
    );
    let l = log.borrow();
    assert_eq!(l[0], "exclude:3", "t2 exclude flow");
}

// P2.3: defaultItem absent -> the guard legs ALL silent.
#[test]
fn t3_default_item_absent_guard_silent() {
    let log = state();
    fill_container_popup(
        0.0,
        |_o: ContainerMenuOptions| {},
        false,
        |_a: &'static str| {
            panic!("t3 removeAttribute must NOT run");
        },
        |_i: &'static str| "x".to_string(),
        |_v: String| {
            panic!("t3 label write must NOT run");
        },
    );
    assert!(log.borrow().is_empty(), "t3 silent");
}

// P2.4: defaultItem present -> the TWO legs in SOURCE ORDER
// (removeAttribute -> format -> write).
#[test]
fn t4_present_full_order() {
    let log = state();
    let r = log.clone();
    let g = log.clone();
    let s = log.clone();
    fill_container_popup(
        0.0,
        |_o: ContainerMenuOptions| {},
        true,
        move |_a: &'static str| {
            r.borrow_mut().push("remove".to_string());
        },
        move |_i: &'static str| {
            g.borrow_mut().push("get".to_string());
            "LBL".to_string()
        },
        move |v: String| {
            s.borrow_mut().push(format!("set:{v}"));
        },
    );
    let l = log.borrow();
    assert_eq!(l.len(), 3, "t4 three legs");
    assert_eq!(l[0], "remove", "t4 remove first");
    assert_eq!(l[1], "get", "t4 format second");
    assert_eq!(l[2], "set:LBL", "t4 write third");
}

// P2.5: the literals VERBATIM -- "data-l10n-id" + the SHARED
// DEFAULT_CONTAINER_L10N_ID "zen-workspace-default-profile".
#[test]
fn t5_literals_verbatim() {
    let log = state();
    let r = log.clone();
    let g = log.clone();
    fill_container_popup(
        0.0,
        |_o: ContainerMenuOptions| {},
        true,
        move |a: &'static str| {
            r.borrow_mut().push(a.to_string());
        },
        move |i: &'static str| {
            g.borrow_mut().push(i.to_string());
            "LBL".to_string()
        },
        |_v: String| {},
    );
    let l = log.borrow();
    assert_eq!(l[0], "data-l10n-id", "t5 attribute verbatim");
    assert_eq!(l[1], "zen-workspace-default-profile", "t5 l10n id verbatim");
}

// P2.6: the formatted label flows into the member write.
#[test]
fn t6_label_flows_into_write() {
    let log = state();
    let s = log.clone();
    fill_container_popup(
        0.0,
        |_o: ContainerMenuOptions| {},
        true,
        |_a: &'static str| {},
        |_i: &'static str| "DEF-LBL".to_string(),
        move |v: String| {
            s.borrow_mut().push(format!("set:{v}"));
        },
    );
    let l = log.borrow();
    assert_eq!(l[0], "set:DEF-LBL", "t6 label flow");
}

// P2.7: purity -- two runs -> two creates (the guard silent).
#[test]
fn t7_purity_two_runs_two_creates() {
    let log = state();
    let c1 = log.clone();
    fill_container_popup(
        0.0,
        move |o: ContainerMenuOptions| {
            c1.borrow_mut()
                .push(format!("create:{}", o.exclude_user_context_id));
        },
        false,
        |_a: &'static str| {},
        |_i: &'static str| "x".to_string(),
        |_v: String| {},
    );
    let c2 = log.clone();
    fill_container_popup(
        0.0,
        move |o: ContainerMenuOptions| {
            c2.borrow_mut()
                .push(format!("create:{}", o.exclude_user_context_id));
        },
        false,
        |_a: &'static str| {},
        |_i: &'static str| "x".to_string(),
        |_v: String| {},
    );
    let l = log.borrow();
    assert_eq!(l.len(), 2, "t7 two creates");
    assert_eq!(l[0], "create:0", "t7 first");
    assert_eq!(l[1], "create:0", "t7 second");
}
