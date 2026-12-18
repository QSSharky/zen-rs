// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#closeFindBar()` —
// `src/zen/boosts/ZenZapBar.mjs:45` (queue row Q0612 — own line, exact,
// no range; size 6): the `&&` short-circuit ladder (browser → tab →
// find-bar-initialized → cached-bar close). Pins from probe
// b246_probe.js C1–C5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::close_find_bar;
use std::cell::RefCell;

/// Recording seam set: logs every gBrowser leg in call order; the tab
/// result and the find-bar-initialized flag are supplied per test.
struct FindBarSeams<'a> {
    log: &'a RefCell<Vec<String>>,
    tab: Option<u64>,
    find_init: bool,
}

impl<'a> FindBarSeams<'a> {
    fn get_tab(&self, browser: u64) -> Option<u64> {
        self.log.borrow_mut().push(format!("getTab({browser})"));
        self.tab
    }
    fn is_init(&self, _tab: u64) -> bool {
        self.log.borrow_mut().push("isInit".to_string());
        self.find_init
    }
    fn close(&self, tab: u64) {
        self.log.borrow_mut().push(format!("close({tab})"));
    }
}

/// Independent test reference for the original body
/// (ZenZapBar.mjs:45-50): the `&&` short-circuit + the guard.
fn reference_close_find_bar(
    browser: Option<u64>,
    tab: Option<u64>,
    find_init: bool,
    log: &RefCell<Vec<String>>,
) {
    // JS: const tab = this.browser && gBrowser.getTabForBrowser(this.browser);
    let resolved = match browser {
        Some(b) => {
            log.borrow_mut().push(format!("getTab({b})"));
            tab
        }
        None => None,
    };
    // JS: if (tab && gBrowser.isFindBarInitialized(tab)) { ...close(); }
    if let Some(t) = resolved {
        // isFindBarInitialized IS called whenever the tab exists (the
        // `tab &&` guard passed); the close leg depends on its result.
        log.borrow_mut().push("isInit".to_string());
        if find_init {
            log.borrow_mut().push(format!("close({t})"));
        }
    }
}

#[test]
fn unit_browser_absent_silent() {
    // Probe C1/C5: a falsy/absent browser short-circuits the `&&` — zero
    // gBrowser calls (getTabForBrowser is NEVER reached).
    let log = RefCell::new(Vec::new());
    let seams = FindBarSeams {
        log: &log,
        tab: Some(10),
        find_init: true,
    };
    close_find_bar(
        None,
        |b| seams.get_tab(b),
        |t| seams.is_init(t),
        |t| seams.close(t),
    );
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_null_tab_skips_init() {
    // Probe C2: browser present but getTabForBrowser → null — the `tab &&`
    // guard skips isFindBarInitialized (only getTab fires).
    let log = RefCell::new(Vec::new());
    let seams = FindBarSeams {
        log: &log,
        tab: None,
        find_init: true,
    };
    close_find_bar(
        Some(1),
        |b| seams.get_tab(b),
        |t| seams.is_init(t),
        |t| seams.close(t),
    );
    assert_eq!(*log.borrow(), vec!["getTab(1)".to_string()]);
}

#[test]
fn unit_uninitialized_skips_close() {
    // Probe C3: tab present but the find bar not initialized — the close
    // leg is skipped (getTab + isInit fire, close does not).
    let log = RefCell::new(Vec::new());
    let seams = FindBarSeams {
        log: &log,
        tab: Some(10),
        find_init: false,
    };
    close_find_bar(
        Some(1),
        |b| seams.get_tab(b),
        |t| seams.is_init(t),
        |t| seams.close(t),
    );
    assert_eq!(
        *log.borrow(),
        vec!["getTab(1)".to_string(), "isInit".to_string()]
    );
}

#[test]
fn unit_full_chain_order() {
    // Probe C4: the full chain fires in source order getTab → isInit →
    // close, with the tab handle threaded through.
    let log = RefCell::new(Vec::new());
    let seams = FindBarSeams {
        log: &log,
        tab: Some(10),
        find_init: true,
    };
    close_find_bar(
        Some(1),
        |b| seams.get_tab(b),
        |t| seams.is_init(t),
        |t| seams.close(t),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "getTab(1)".to_string(),
            "isInit".to_string(),
            "close(10)".to_string()
        ]
    );
}

#[test]
fn unit_tab_handle_passthrough() {
    // The tab handle returned by getTabForBrowser rides into both the
    // isInit check and the close call (the same value the JS threads).
    let log = RefCell::new(Vec::new());
    let seams = FindBarSeams {
        log: &log,
        tab: Some(42),
        find_init: true,
    };
    close_find_bar(
        Some(7),
        |b| seams.get_tab(b),
        |t| seams.is_init(t),
        |t| seams.close(t),
    );
    assert!(log.borrow().contains(&"close(42)".to_string()));
}

#[test]
fn unit_browser_value_rides_get_tab() {
    // The browser handle (not the tab) is the getTabForBrowser argument.
    let log = RefCell::new(Vec::new());
    let seams = FindBarSeams {
        log: &log,
        tab: Some(10),
        find_init: false,
    };
    close_find_bar(
        Some(99),
        |b| seams.get_tab(b),
        |t| seams.is_init(t),
        |t| seams.close(t),
    );
    assert_eq!(log.borrow().first(), Some(&"getTab(99)".to_string()));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference over the
    // browser × tab × find-init matrix.
    for browser in [None, Some(1u64)] {
        for tab in [None, Some(10u64)] {
            for find_init in [false, true] {
                let port = RefCell::new(Vec::new());
                let seams = FindBarSeams {
                    log: &port,
                    tab,
                    find_init,
                };
                close_find_bar(
                    browser,
                    |b| seams.get_tab(b),
                    |t| seams.is_init(t),
                    |t| seams.close(t),
                );
                let reference = RefCell::new(Vec::new());
                reference_close_find_bar(browser, tab, find_init, &reference);
                assert_eq!(
                    *port.borrow(),
                    *reference.borrow(),
                    "browser={browser:?} tab={tab:?} find_init={find_init}"
                );
            }
        }
    }
}

#[test]
fn unit_reference_null_tab_no_init_call() {
    // The reference witnesses the C2 contract: a null tab means the
    // isInit leg is never recorded (the guard short-circuits).
    let reference = RefCell::new(Vec::new());
    reference_close_find_bar(Some(1), None, true, &reference);
    assert!(!reference.borrow().contains(&"isInit".to_string()));
}
