// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setHostTabSubtitle(browser,
// subtitle)` — `src/zen/share/ZenShareManager.mjs:353` (Q2321 —
// size 10 — PRIVATE): the getTabForBrowser leg + the !tab
// TRUTHINESS guard + the setAttribute/l10n legs — 1/4 legs.
// Citation: ZenShareManager.mjs:353 — the queue row Q2321 (own
// line, exact, no range). Pins from probe b235_probe.js P4
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::share::set_host_tab_subtitle;
use std::cell::RefCell;

fn run_shts(
    order: &RefCell<Vec<String>>,
    browser: u64,
    subtitle: &str,
    tab: Option<u64>,
    query_result: Option<u64>,
) {
    set_host_tab_subtitle(
        browser,
        subtitle,
        |handle| {
            order.borrow_mut().push(format!("getTab:{handle}"));
            tab
        },
        |handle, attr, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{handle}:{attr}:{value}"));
        },
        |handle, selector| {
            order
                .borrow_mut()
                .push(format!("querySelector:{handle}:{selector}"));
            query_result
        },
        |element, key, value| {
            order.borrow_mut().push(format!(
                "setArgs:{}:{key}:{value}",
                element
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "null".to_string())
            ));
        },
    );
}

fn reference_shts(order: &RefCell<Vec<String>>, browser: u64, subtitle: &str, tab: Option<u64>) {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:353-362): the getTab leg + the
    // !tab guard + the setAttribute + the query/l10n legs.
    order.borrow_mut().push(format!("getTab:{browser}"));
    if let Some(tab) = tab {
        order
            .borrow_mut()
            .push(format!("setAttribute:{tab}:zen-show-sublabel:{subtitle}"));
        order
            .borrow_mut()
            .push(format!("querySelector:{tab}:.zen-tab-sublabel"));
        order
            .borrow_mut()
            .push(format!("setArgs:{tab}:tabSubtitle:{subtitle}"));
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (both arms;
    // the reference query result = the tab handle).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_shts(&port, 11, "sub", Some(22), Some(22));
    reference_shts(&reference, 11, "sub", Some(22));
    assert_eq!(*port.borrow(), *reference.borrow());
    run_shts(&port, 11, "sub", None, Some(22));
    reference_shts(&reference, 11, "sub", None);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn null_tab_guard() {
    // The tab None arm — 1 leg ONLY: getTab; the rest NEVER
    // runs (the probe P4 noTab witness).
    let order = RefCell::new(Vec::new());
    run_shts(&order, 11, "sub", None, Some(22));
    assert_eq!(*order.borrow(), vec!["getTab:11".to_string()]);
}

#[test]
fn full_path_legs() {
    // The FULL arm — 4 legs in the EXACT JS order: getTab →
    // setAttribute → querySelector → setArgs (the probe P4
    // order witness).
    let order = RefCell::new(Vec::new());
    run_shts(&order, 11, "sub", Some(22), Some(22));
    assert_eq!(
        *order.borrow(),
        vec![
            "getTab:11".to_string(),
            "setAttribute:22:zen-show-sublabel:sub".to_string(),
            "querySelector:22:.zen-tab-sublabel".to_string(),
            "setArgs:22:tabSubtitle:sub".to_string(),
        ]
    );
}

#[test]
fn verbatim_literals_pin() {
    // The VERBATIM literals ride the port side: «zen-show-
    // sublabel» (attribute), «.zen-tab-sublabel» (selector),
    // «tabSubtitle» (l10n key).
    let order = RefCell::new(Vec::new());
    run_shts(&order, 1, "s", Some(2), Some(2));
    let legs = order.borrow();
    assert!(legs[1].contains("zen-show-sublabel"));
    assert!(legs[2].contains(".zen-tab-sublabel"));
    assert!(legs[3].contains("tabSubtitle"));
}

#[test]
fn subtitle_flow() {
    // The subtitle flows verbatim into BOTH the setAttribute
    // value and the setArgs value.
    let order = RefCell::new(Vec::new());
    run_shts(&order, 1, "long-subtitle-42", Some(2), Some(2));
    let legs = order.borrow();
    assert!(legs[1].ends_with(":long-subtitle-42"));
    assert!(legs[3].ends_with(":long-subtitle-42"));
}

#[test]
fn query_null_flow() {
    // The QUIRK mirror: the querySelector result (None = the
    // JS null — NO null-check in the original) flows into the
    // setArgs leg AS null.
    let order = RefCell::new(Vec::new());
    run_shts(&order, 1, "s", Some(2), None);
    assert_eq!(
        *order.borrow(),
        vec![
            "getTab:1".to_string(),
            "setAttribute:2:zen-show-sublabel:s".to_string(),
            "querySelector:2:.zen-tab-sublabel".to_string(),
            "setArgs:null:tabSubtitle:s".to_string(),
        ]
    );
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 1; the full 4.
    let guard = RefCell::new(Vec::new());
    run_shts(&guard, 1, "s", None, None);
    assert_eq!(guard.borrow().len(), 1);
    let full = RefCell::new(Vec::new());
    run_shts(&full, 1, "s", Some(2), Some(2));
    assert_eq!(full.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_shts(&full, i, "s", Some(i + 1), Some(i + 1));
        assert_eq!(full.borrow().len(), 4, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_shts(&guard, i, "s", None, None);
        assert_eq!(guard.borrow().len(), 1, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + a 4096-char subtitle flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_shts(&order, u64::MAX, &long, Some(u64::MAX), Some(u64::MAX));
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert!(legs[1].ends_with(&format!(":{long}")));
    assert!(legs[3].ends_with(&format!(":{long}")));
}
