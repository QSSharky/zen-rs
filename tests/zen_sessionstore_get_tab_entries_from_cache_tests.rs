// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#getTabEntriesFromCache(aTab)` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1270` (Q2134 —
// size 9): the linkedBrowser guard + the cache chain + the
// CLONE-vs-EMPTY branches (the condition/clone-target QUIRK
// kept) — 1/3/4/5/6 legs. Citation: ZenWindowSync.sys.mjs:1270
// — the queue row Q2134 (own line, exact, no range). Pins from
// probe b236_probe.js P3 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::sessionstore::{get_tab_entries_from_cache, TabEntriesFromCache};
use std::cell::RefCell;

struct EntriesEnv {
    browser: Option<u64>,
    cached: Option<u64>,
    history: Option<u64>,
    entries: Option<u64>,
}

fn run_gte(order: &RefCell<Vec<String>>, tab: u64, env: &EntriesEnv) -> TabEntriesFromCache {
    get_tab_entries_from_cache(
        tab,
        |handle| {
            order.borrow_mut().push(format!("linkedBrowser:{handle}"));
            env.browser
        },
        |browser| {
            order.borrow_mut().push(format!("permanentKey:{browser}"));
            browser.wrapping_add(3000)
        },
        |key| {
            order.borrow_mut().push(format!("cacheGet:{key}"));
            env.cached
        },
        |state| {
            order.borrow_mut().push(format!("history:{state}"));
            env.history
        },
        |history| {
            order.borrow_mut().push(format!("entries:{history}"));
            env.entries
        },
        |history| {
            order.borrow_mut().push(format!("cloneInto:{history}"));
            777
        },
    )
}

fn reference_gte(order: &RefCell<Vec<String>>, tab: u64, env: &EntriesEnv) -> TabEntriesFromCache {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:1270-1278): the guard + the chain
    // + the clone-vs-empty branches.
    order.borrow_mut().push(format!("linkedBrowser:{tab}"));
    let mut cached_state = None;
    if env.browser.is_some() {
        let browser = env.browser.unwrap_or(0);
        order.borrow_mut().push(format!("permanentKey:{browser}"));
        order
            .borrow_mut()
            .push(format!("cacheGet:{}", browser.wrapping_add(3000)));
        cached_state = env.cached;
    }
    if let Some(state) = cached_state {
        order.borrow_mut().push(format!("history:{state}"));
        if env.history.is_some() {
            let history = env.history.unwrap_or(0);
            order.borrow_mut().push(format!("entries:{history}"));
            if env.entries.is_some() {
                order.borrow_mut().push(format!("cloneInto:{history}"));
                return TabEntriesFromCache::Cloned(777);
            }
        }
    }
    TabEntriesFromCache::Empty
}

#[test]
fn unit_reference_matrix() {
    // The port legs + result equal the independent reference on
    // the full branch matrix.
    let cases = [
        EntriesEnv {
            browser: Some(2),
            cached: Some(4),
            history: Some(5),
            entries: Some(6),
        },
        EntriesEnv {
            browser: None,
            cached: None,
            history: None,
            entries: None,
        },
        EntriesEnv {
            browser: Some(2),
            cached: Some(4),
            history: None,
            entries: None,
        },
        EntriesEnv {
            browser: Some(2),
            cached: Some(4),
            history: Some(5),
            entries: None,
        },
    ];
    for env in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let p = run_gte(&port, 1, &env);
        let r = reference_gte(&reference, 1, &env);
        assert_eq!(p, r);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn full_clone_arm() {
    // The FULL arm — 6 legs in the EXACT JS order + the Cloned
    // result carrying the clone handle (the probe P3 full
    // witness).
    let env = EntriesEnv {
        browser: Some(2),
        cached: Some(4),
        history: Some(5),
        entries: Some(6),
    };
    let order = RefCell::new(Vec::new());
    let out = run_gte(&order, 1, &env);
    assert_eq!(out, TabEntriesFromCache::Cloned(777));
    assert_eq!(
        *order.borrow(),
        vec![
            "linkedBrowser:1".to_string(),
            "permanentKey:2".to_string(),
            "cacheGet:3002".to_string(),
            "history:4".to_string(),
            "entries:5".to_string(),
            "cloneInto:5".to_string(),
        ]
    );
}

#[test]
fn no_browser_arm() {
    // The NO-browser arm — 1 leg ONLY + the Empty result (the
    // cache chain NEVER runs; the probe P3 no-browser witness).
    let env = EntriesEnv {
        browser: None,
        cached: Some(4),
        history: Some(5),
        entries: Some(6),
    };
    let order = RefCell::new(Vec::new());
    let out = run_gte(&order, 1, &env);
    assert_eq!(out, TabEntriesFromCache::Empty);
    assert_eq!(*order.borrow(), vec!["linkedBrowser:1".to_string()]);
}

#[test]
fn cache_miss_arm() {
    // The CACHE-MISS arm (cached None) — 3 legs + Empty (the
    // chain stops at cachedState).
    let env = EntriesEnv {
        browser: Some(2),
        cached: None,
        history: Some(5),
        entries: Some(6),
    };
    let order = RefCell::new(Vec::new());
    let out = run_gte(&order, 1, &env);
    assert_eq!(out, TabEntriesFromCache::Empty);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn no_history_arm() {
    // The NO-history arm — 4 legs + Empty (the chain stops at
    // history; the entries leg NEVER reads).
    let env = EntriesEnv {
        browser: Some(2),
        cached: Some(4),
        history: None,
        entries: Some(6),
    };
    let order = RefCell::new(Vec::new());
    let out = run_gte(&order, 1, &env);
    assert_eq!(out, TabEntriesFromCache::Empty);
    assert_eq!(order.borrow().len(), 4);
    assert_eq!(order.borrow()[3], "history:4");
}

#[test]
fn no_entries_arm() {
    // The NO-entries arm — 5 legs + Empty (the chain stops at
    // entries; the clone NEVER runs).
    let env = EntriesEnv {
        browser: Some(2),
        cached: Some(4),
        history: Some(5),
        entries: None,
    };
    let order = RefCell::new(Vec::new());
    let out = run_gte(&order, 1, &env);
    assert_eq!(out, TabEntriesFromCache::Empty);
    assert_eq!(order.borrow().len(), 5);
    assert_eq!(order.borrow()[4], "entries:5");
}

#[test]
fn quirk_condition_clone_asymmetry() {
    // The QUIRK pin: the CONDITION checks entries (leg 5) but
    // the CLONE clones the HISTORY — cloneInto receives the
    // HISTORY handle (5), NOT the entries handle (the original
    // clones cachedState.history).
    let env = EntriesEnv {
        browser: Some(2),
        cached: Some(4),
        history: Some(5),
        entries: Some(99),
    };
    let order = RefCell::new(Vec::new());
    run_gte(&order, 1, &env);
    let legs = order.borrow();
    assert_eq!(legs[4], "entries:5");
    assert_eq!(legs[5], "cloneInto:5");
    assert!(!legs[5].contains("99"));
}

#[test]
fn literal_leg_counts() {
    // The counts: the arms 1/3/4/5/6 (the five answer shapes).
    let counts = [
        (
            EntriesEnv {
                browser: None,
                cached: None,
                history: None,
                entries: None,
            },
            1usize,
        ),
        (
            EntriesEnv {
                browser: Some(1),
                cached: None,
                history: None,
                entries: None,
            },
            3,
        ),
        (
            EntriesEnv {
                browser: Some(1),
                cached: Some(2),
                history: None,
                entries: None,
            },
            4,
        ),
        (
            EntriesEnv {
                browser: Some(1),
                cached: Some(2),
                history: Some(3),
                entries: None,
            },
            5,
        ),
        (
            EntriesEnv {
                browser: Some(1),
                cached: Some(2),
                history: Some(3),
                entries: Some(4),
            },
            6,
        ),
    ];
    for (env, expected) in counts {
        let order = RefCell::new(Vec::new());
        run_gte(&order, 1, &env);
        assert_eq!(order.borrow().len(), expected);
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let env = EntriesEnv {
            browser: if i % 2 == 0 { Some(i + 1) } else { None },
            cached: Some(i + 3),
            history: Some(i + 4),
            entries: if i % 3 == 0 { None } else { Some(i + 5) },
        };
        let order = RefCell::new(Vec::new());
        let out = run_gte(&order, i, &env);
        let (expected_legs, expected_out) = if i % 2 != 0 {
            (1usize, TabEntriesFromCache::Empty)
        } else if i % 3 == 0 {
            (5, TabEntriesFromCache::Empty)
        } else {
            (6, TabEntriesFromCache::Cloned(777))
        };
        assert_eq!(order.borrow().len(), expected_legs, "iteration {i}");
        assert_eq!(out, expected_out, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through the chain.
    let env = EntriesEnv {
        browser: Some(u64::MAX),
        cached: Some(u64::MAX),
        history: Some(u64::MAX),
        entries: Some(u64::MAX),
    };
    let order = RefCell::new(Vec::new());
    let out = run_gte(&order, u64::MAX, &env);
    assert_eq!(out, TabEntriesFromCache::Cloned(777));
    let legs = order.borrow();
    assert_eq!(legs[0], format!("linkedBrowser:{}", u64::MAX));
    assert_eq!(legs[3], format!("history:{}", u64::MAX));
    assert_eq!(legs[5], format!("cloneInto:{}", u64::MAX));
}
