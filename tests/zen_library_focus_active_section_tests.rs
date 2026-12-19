// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #focusActiveSection()` —
// `src/zen/library/ZenLibrary.mjs:908-912` (Q1381 — size 5):
// the post-mount focus hook (the async body — the B205/B257
// host-resolved seam). Citation: ZenLibrary.mjs:908 — the queue
// row Q1381 (own line, exact, no range). Pins from probe
// b323_probe.js (54/54 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::zen_library::focus_active_section;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_order_update_then_tell() {
    // FS1: the order — updateComplete THEN tellSection.
    let order = RefCell::new(Vec::<String>::new());
    focus_active_section(
        || order.borrow_mut().push("update".to_string()),
        |h: &str| order.borrow_mut().push(format!("tell:{h}")),
    );
    assert_eq!(
        order.borrow().as_slice(),
        ["update", "tell:onLibraryOpened"]
    );
}

#[test]
fn unit_hook_literal() {
    // FS2: the hook string is EXACTLY "onLibraryOpened".
    let hook = RefCell::new(String::new());
    focus_active_section(|| {}, |h: &str| *hook.borrow_mut() = h.to_string());
    assert_eq!(*hook.borrow(), "onLibraryOpened");
}

#[test]
fn unit_both_legs_every_call() {
    // FS3: both legs fire EVERY call.
    let fired = RefCell::new(0usize);
    focus_active_section(
        || *fired.borrow_mut() += 1,
        |_: &str| *fired.borrow_mut() += 1,
    );
    focus_active_section(
        || *fired.borrow_mut() += 1,
        |_: &str| *fired.borrow_mut() += 1,
    );
    assert_eq!(*fired.borrow(), 4);
}

#[test]
fn unit_tell_leg_once_per_call() {
    // FS3 chain: the tell leg fires EXACTLY once per call.
    let tells = RefCell::new(0usize);
    focus_active_section(|| {}, |_: &str| *tells.borrow_mut() += 1);
    assert_eq!(*tells.borrow(), 1);
}

#[test]
fn unit_update_leg_once_per_call() {
    // FS3 chain: the update leg fires EXACTLY once per call.
    let updates = RefCell::new(0usize);
    focus_active_section(|| *updates.borrow_mut() += 1, |_: &str| {});
    assert_eq!(*updates.borrow(), 1);
}

#[test]
fn unit_hook_not_empty() {
    // FS2 chain: the hook is non-empty (the literal domain).
    let hook = RefCell::new(String::new());
    focus_active_section(|| {}, |h: &str| *hook.borrow_mut() = h.to_string());
    assert!(!hook.borrow().is_empty());
}

#[test]
fn unit_purity_x1000() {
    // FS4: the hook is PURE — 1000 runs.
    for _ in 0..1000 {
        let hook = RefCell::new(String::new());
        focus_active_section(|| {}, |h: &str| *hook.borrow_mut() = h.to_string());
        assert_eq!(*hook.borrow(), "onLibraryOpened");
    }
}
