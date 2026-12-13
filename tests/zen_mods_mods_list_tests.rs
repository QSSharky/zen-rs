// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::mods_list;

type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn read_cache_handle(log: &Log, cached: Option<String>) -> impl FnMut() -> Option<String> {
    let l = log.clone();
    move || {
        match &cached {
            Some(_) => l.borrow_mut().push("read:hit".to_string()),
            None => l.borrow_mut().push("read:miss".to_string()),
        }
        cached.clone()
    }
}

fn write_cache_handle(log: &Log) -> impl FnMut(Option<String>) {
    let l = log.clone();
    move |element: Option<String>| match &element {
        Some(e) => l.borrow_mut().push(format!("write:{e}")),
        None => l.borrow_mut().push("write:none".to_string()),
    }
}

fn get_element_handle(log: &Log, found: Option<String>) -> impl FnMut(&str) -> Option<String> {
    let l = log.clone();
    move |id: &str| {
        l.borrow_mut().push(format!("get:{id}"));
        found.clone()
    }
}

fn reference_mods_list<'a>(
    log: &mut Vec<String>,
    cached: Option<&'a str>,
    found: Option<&'a str>,
) -> Option<&'a str> {
    // Independent test reference for the observed contract
    // `get modsList() { if (!this._modsList) { this._modsList =
    // document.getElementById("zenThemeMarketplaceList"); } return
    // this._modsList; }` (zen-settings.js:155-160): a cache hit returns
    // the cached token after a single read (no fetch, no write); a miss
    // reads once, fetches the verbatim element id once, writes the
    // fetched value (possibly none) once, and returns it.
    match cached {
        Some(c) => {
            log.push("read:hit".to_string());
            Some(c)
        }
        None => {
            log.push("read:miss".to_string());
            log.push("get:zenThemeMarketplaceList".to_string());
            match found {
                Some(f) => log.push(format!("write:{f}")),
                None => log.push("write:none".to_string()),
            }
            found
        }
    }
}

#[test]
fn unit_cache_hit_returns_cached_without_fetch() {
    // Observed contract (zen-settings.js:155-160, Q0007): when the
    // cache `this._modsList` holds a truthy element, the getter returns
    // it WITHOUT calling getElementById and WITHOUT writing the cache.
    // The object state is unported — read/write/fetch are injected
    // handles (getter precedent: shortcuts_window, B059); the log IS
    // the witness: a single read, nothing else.
    let log = new_log();
    let result = mods_list(
        read_cache_handle(&log, Some("cached-element".to_string())),
        write_cache_handle(&log),
        get_element_handle(&log, Some("fresh-element".to_string())),
    );
    assert_eq!(result.as_deref(), Some("cached-element"));
    assert_eq!(log.borrow().as_slice(), ["read:hit"]);
}

#[test]
fn unit_cache_miss_fetches_verbatim_id_then_writes_and_returns() {
    // Pin the miss path: read-miss, ONE fetch with the verbatim element
    // id "zenThemeMarketplaceList" (:157), the fetched token written to
    // the cache (:157 — host-side state), and the same token returned
    // (:159). Order: read → get → write → return, each exactly once.
    let log = new_log();
    let result = mods_list(
        read_cache_handle(&log, None),
        write_cache_handle(&log),
        get_element_handle(&log, Some("fresh-element".to_string())),
    );
    assert_eq!(result.as_deref(), Some("fresh-element"));
    assert_eq!(
        log.borrow().as_slice(),
        [
            "read:miss",
            "get:zenThemeMarketplaceList",
            "write:fresh-element"
        ]
    );
}

#[test]
fn edge_case_cache_and_found_domain_vs_reference() {
    // Witness domain: cached × found combinations (None + 9 token
    // witnesses: empty/ASCII/unicode/emoji/long/control/traversal —
    // 100 combinations) compared against the independent reference
    // model on BOTH the log sequence and the returned token.
    let long_token = "x".repeat(1000);
    let tokens = [
        "",
        "a",
        "zenThemeMarketplaceList",
        "мод-юникод-тест",
        "🦀emoji-token",
        long_token.as_str(),
        "line\nbreak",
        "tab\there",
        "../traversal/id",
    ];
    let cached_options: Vec<Option<String>> = std::iter::once(None)
        .chain(tokens.iter().map(|t| Some((*t).to_string())))
        .collect();
    let found_options: Vec<Option<String>> = std::iter::once(None)
        .chain(tokens.iter().map(|t| Some((*t).to_string())))
        .collect();
    for cached in &cached_options {
        for found in &found_options {
            let log = new_log();
            let result = mods_list(
                read_cache_handle(&log, cached.clone()),
                write_cache_handle(&log),
                get_element_handle(&log, found.clone()),
            );
            let mut expected_log = Vec::new();
            let expected =
                reference_mods_list(&mut expected_log, cached.as_deref(), found.as_deref());
            assert_eq!(log.borrow().as_slice(), expected_log.as_slice());
            assert_eq!(result.as_deref(), expected);
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state in the unit (the cache lives host-side through
    // the handles): identical scenarios replay identically; and the
    // memoization contract end-to-end — a miss writes the fetched
    // token, so the NEXT call with that token cached hits WITHOUT a
    // second fetch (the :156-159 cache flow).
    let log = new_log();
    let first = mods_list(
        read_cache_handle(&log, None),
        write_cache_handle(&log),
        get_element_handle(&log, Some("fresh-element".to_string())),
    );
    assert_eq!(first.as_deref(), Some("fresh-element"));
    let second = mods_list(
        read_cache_handle(&log, Some("fresh-element".to_string())),
        write_cache_handle(&log),
        get_element_handle(&log, Some("another-element".to_string())),
    );
    assert_eq!(second.as_deref(), Some("fresh-element"));
    assert_eq!(
        log.borrow().as_slice(),
        [
            "read:miss",
            "get:zenThemeMarketplaceList",
            "write:fresh-element",
            "read:hit",
        ]
    );
}

#[test]
fn behavioral_consumer_null_guard_witness() {
    // Independent witness (distinct code path): the :309 consumer
    // `if (!this.modsList)` guards on the falsy result — the getter CAN
    // yield null (getElementById miss), so the port returns Option;
    // the DOM usage sites (:91 innerHTML, :129/:138 style.display,
    // :711 replaceChildren — the latter unguarded, a recorded original
    // quirk) are host-side; the unit sees only tokens and the literal.
    let log = new_log();
    let result = mods_list(
        read_cache_handle(&log, None),
        write_cache_handle(&log),
        get_element_handle(&log, None),
    );
    assert_eq!(result, None);
    assert_eq!(
        log.borrow().as_slice(),
        ["read:miss", "get:zenThemeMarketplaceList", "write:none"]
    );
}

#[test]
fn family_pin_hit_miss_asymmetry() {
    // Family pin: the hit path returns after a SINGLE read (no fetch,
    // no write); the miss path performs read → get → write → return,
    // each exactly once; a null fetch still writes (none) so the next
    // call refetches (the JS falsy loop, :156) — the memoization shape
    // is the contract; every consumer (:91/:129/:138/:309/:711) sees
    // the same getter.
    let log = new_log();
    let hit = mods_list(
        read_cache_handle(&log, Some("cached-a".to_string())),
        write_cache_handle(&log),
        get_element_handle(&log, Some("fresh-a".to_string())),
    );
    assert_eq!(hit.as_deref(), Some("cached-a"));
    let miss = mods_list(
        read_cache_handle(&log, None),
        write_cache_handle(&log),
        get_element_handle(&log, None),
    );
    assert_eq!(miss, None);
    assert_eq!(
        log.borrow().as_slice(),
        [
            "read:hit",
            "read:miss",
            "get:zenThemeMarketplaceList",
            "write:none",
        ]
    );
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial tokens are DATA recorded/returned verbatim —
    // the unit performs no parsing, escaping, normalization or
    // interpolation; the element-id literal never varies; no DOM, no
    // FFI, no string interpretation, no panic on any input.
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
        let result = mods_list(
            read_cache_handle(&log, None),
            write_cache_handle(&log),
            get_element_handle(&log, Some(payload.to_string())),
        );
        assert_eq!(result.as_deref(), Some(payload));
        let expected = format!("write:{payload}");
        assert_eq!(
            log.borrow().as_slice(),
            [
                "read:miss",
                "get:zenThemeMarketplaceList",
                expected.as_str()
            ]
        );
    }
}
