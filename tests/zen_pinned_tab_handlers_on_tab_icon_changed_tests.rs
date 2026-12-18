// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onTabIconChanged(tab, url = null)` —
// `src/zen/tabs/ZenPinnedTabManager.mjs:104` (Q2991 — size 8 —
// PUBLIC): the dispatchEvent leg (the VERBATIM «ZenTabIconChanged»
// event name) + the «zen-essential» guard → the
// setEssentialTabIcon Q2992 delegation — 2/3 legs. Citation:
// ZenPinnedTabManager.mjs:104 — the queue row Q2991 (own line,
// exact, no range). Pins from probe b234_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::tabs::on_tab_icon_changed;
use std::cell::RefCell;

fn run_otic(order: &RefCell<Vec<String>>, tab: u64, url: Option<String>, has_attr: bool) {
    on_tab_icon_changed(
        tab,
        url.clone(),
        |handle, name| {
            order.borrow_mut().push(format!("dispatch:{handle}:{name}"));
        },
        |handle, attr| {
            order.borrow_mut().push(format!("hasAttr:{handle}:{attr}"));
            has_attr
        },
        |handle, url| {
            order.borrow_mut().push(format!(
                "setIcon:{handle}:{}",
                url.unwrap_or_else(|| "null".to_string())
            ));
        },
    );
}

fn reference_otic(order: &RefCell<Vec<String>>, tab: u64, url: Option<String>, has_attr: bool) {
    // Independent test reference for the original body
    // (ZenPinnedTabManager.mjs:104-111): the dispatchEvent leg +
    // the zen-essential guard → the setEssentialTabIcon leg.
    order
        .borrow_mut()
        .push(format!("dispatch:{tab}:ZenTabIconChanged"));
    order
        .borrow_mut()
        .push(format!("hasAttr:{tab}:zen-essential"));
    if has_attr {
        order.borrow_mut().push(format!(
            "setIcon:{tab}:{}",
            url.unwrap_or_else(|| "null".to_string())
        ));
    }
}

#[test]
fn unit_reference_delegation() {
    // The port legs equal the independent reference (both arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_otic(&port, 11, Some("u".to_string()), true);
    reference_otic(&reference, 11, Some("u".to_string()), true);
    assert_eq!(*port.borrow(), *reference.borrow());
    run_otic(&port, 12, None, false);
    reference_otic(&reference, 12, None, false);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn order_no_attribute() {
    // The NO-attribute arm — 2 legs in the EXACT JS order:
    // dispatch FIRST, hasAttr guard SECOND; NO setIcon leg (the
    // probe P1 noAttr witness).
    let order = RefCell::new(Vec::new());
    run_otic(&order, 11, Some("u".to_string()), false);
    assert_eq!(
        *order.borrow(),
        vec![
            "dispatch:11:ZenTabIconChanged".to_string(),
            "hasAttr:11:zen-essential".to_string(),
        ]
    );
}

#[test]
fn verbatim_event_name_pin() {
    // The VERBATIM «ZenTabIconChanged» event name rides the
    // dispatch leg (the port-side literal through the seam).
    let order = RefCell::new(Vec::new());
    run_otic(&order, 11, None, false);
    assert_eq!(order.borrow()[0], "dispatch:11:ZenTabIconChanged");
    assert!(order.borrow()[0].ends_with("ZenTabIconChanged"));
}

#[test]
fn essential_arm() {
    // The ESSENTIAL arm — 3 legs: the guard passes → the
    // setEssentialTabIcon delegation with the url (the probe P1
    // withAttr witness).
    let order = RefCell::new(Vec::new());
    run_otic(&order, 11, Some("u".to_string()), true);
    assert_eq!(
        *order.borrow(),
        vec![
            "dispatch:11:ZenTabIconChanged".to_string(),
            "hasAttr:11:zen-essential".to_string(),
            "setIcon:11:u".to_string(),
        ]
    );
}

#[test]
fn null_url_flow() {
    // The url None (the JS null default) flows into the delegation
    // (the probe P1 nullUrl witness).
    let order = RefCell::new(Vec::new());
    run_otic(&order, 11, None, true);
    assert_eq!(order.borrow()[2], "setIcon:11:null");
}

#[test]
fn literal_leg_counts() {
    // The counts: no-attribute 2; essential 3 (the two answer
    // shapes of this port).
    let no = RefCell::new(Vec::new());
    run_otic(&no, 1, None, false);
    assert_eq!(no.borrow().len(), 2);
    let yes = RefCell::new(Vec::new());
    run_otic(&yes, 1, None, true);
    assert_eq!(yes.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let no = RefCell::new(Vec::new());
        run_otic(&no, i, Some(format!("u{i}")), false);
        assert_eq!(no.borrow().len(), 2, "iteration {i}");
        let yes = RefCell::new(Vec::new());
        run_otic(&yes, i, Some(format!("u{i}")), true);
        assert_eq!(yes.borrow().len(), 3, "iteration {i}");
        assert_eq!(
            yes.borrow()[2],
            format!("setIcon:{i}:u{i}"),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char url flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_otic(&order, u64::MAX, Some(long.clone()), true);
    assert_eq!(order.borrow()[2], format!("setIcon:{}:{long}", u64::MAX));
}
