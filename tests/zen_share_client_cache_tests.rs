// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B260 (2026-12-27): backs queue Q2298 cache — original
// src/zen/share/ZenShareClient.sys.mjs:250. Ground truth: probe
// b260_probe.js 27/27 (pins C1-C5). The JSONFile construct/load/
// shares??= legs ride the host seam (ambient machinery).
#![forbid(unsafe_code)]

use rewritten_rust::zen::share::client_ops::cache;
use std::cell::RefCell;
use std::rc::Rc;

fn joined(dir: &str, file: &str) -> String {
    format!("{dir}/{file}")
}

#[test]
fn behavioral_open_on_miss() {
    // P1 — the memo miss: join + open run and the opened handle
    // is returned (:251-258).
    let joins = Rc::new(RefCell::new(0u32));
    let opens = Rc::new(RefCell::new(0u32));
    let j = &joins;
    let o = &opens;
    let got = cache(
        None,
        "/tmp/profile",
        |dir, file| {
            *j.borrow_mut() += 1;
            joined(dir, file)
        },
        |path| {
            *o.borrow_mut() += 1;
            format!("handle:{path}")
        },
    );
    assert_eq!(got, "handle:/tmp/profile/zen-share-cache.json");
    assert_eq!((*joins.borrow(), *opens.borrow()), (1, 1));
}

#[test]
fn behavioral_cached_short_circuit() {
    // P2 — the memo hit: a CACHED handle short-circuits — the
    // seams NEVER run (:251 — the if (!this.#cacheFile) leg).
    let joins = Rc::new(RefCell::new(0u32));
    let opens = Rc::new(RefCell::new(0u32));
    let j = &joins;
    let o = &opens;
    let got = cache(
        Some("cached-handle"),
        "/tmp/profile",
        |_, _| {
            *j.borrow_mut() += 1;
            "path".to_string()
        },
        |_| {
            *o.borrow_mut() += 1;
            "new-handle"
        },
    );
    assert_eq!(got, "cached-handle");
    assert_eq!((*joins.borrow(), *opens.borrow()), (0, 0));
}

#[test]
fn unit_verbatim_filename() {
    // P3 — the VERBATIM cache filename (:253 — CACHE_FILE
    // "zen-share-cache.json").
    let seen = Rc::new(RefCell::new(String::new()));
    let s = &seen;
    cache(
        None,
        "/tmp/profile",
        |_, file| {
            *s.borrow_mut() = file.to_string();
            String::new()
        },
        |_| "h",
    );
    assert_eq!(*seen.borrow(), "zen-share-cache.json");
}

#[test]
fn unit_profile_dir_passthrough() {
    // P4 — the host-extracted profile dir reaches the join seam
    // EXACTLY (:253 — PathUtils.profileDir ambient).
    let seen = Rc::new(RefCell::new(String::new()));
    let s = &seen;
    cache(
        None,
        "/custom/dir",
        |dir, _| {
            *s.borrow_mut() = dir.to_string();
            String::new()
        },
        |_| "h",
    );
    assert_eq!(*seen.borrow(), "/custom/dir");
}

#[test]
fn behavioral_order_join_before_open() {
    // P5 — the leg ORDER (:252-255): join runs BEFORE open.
    let order = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let o = &order;
    let o2 = &order;
    cache(
        None,
        "/tmp/profile",
        |_, _| {
            o.borrow_mut().push("join");
            "path".to_string()
        },
        |_| {
            o2.borrow_mut().push("open");
            "h"
        },
    );
    assert_eq!(*order.borrow(), vec!["join", "open"]);
}

#[test]
fn unit_open_receives_joined() {
    // P6 — the joined path reaches the open seam EXACTLY
    // (:252 — new JSONFile({ path: ... })).
    let got = cache(None, "/tmp/profile", joined, |path| path);
    assert_eq!(got, "/tmp/profile/zen-share-cache.json");
}

#[test]
fn purity_deterministic() {
    // P7 — purity: identical inputs, identical outputs (x2).
    let run = || cache(None, "/tmp/p", joined, |path| format!("h:{path}"));
    assert_eq!(run(), "h:/tmp/p/zen-share-cache.json");
    assert_eq!(run(), run());
}
