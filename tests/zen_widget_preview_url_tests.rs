// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#previewUrl(download)` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:580` (Q1497 — size 7):
// `const path = download.succeeded && download.target.path; if
// (!path || !lazy.canDrawThumbnail(path)) { return null; } return
// PathUtils.toFileURI(path);` — the JS TRUTHINESS chain. Citation:
// ZenLibraryWidget.sys.mjs:580 — the queue row Q1497 (own line,
// exact, no range). Pins from probe b208_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::preview_url;
use std::cell::Cell;

/// The IN-TEST reference — an independent truthiness model.
fn ref_preview(succeeded: bool, path: &str, draw: bool) -> Option<String> {
    // JS: const path = succeeded && targetPath; if (!path || !draw(path))
    if !succeeded || path.is_empty() {
        return None;
    }
    if !draw {
        return None;
    }
    Some(format!("file://{path}"))
}

#[test]
fn unit_all_pass_returns_uri() {
    // P1: succeeded + non-empty path + canDraw true — the toFileURI
    // leg runs and its string wraps into Some.
    assert_eq!(
        preview_url(true, "/x/y", |_| true, |p| format!("file://{p}")),
        Some("file:///x/y".to_string())
    );
}

#[test]
fn unit_not_succeeded_null() {
    // P1: the NOT-succeeded case — the && yields false — null
    // WITHOUT consulting canDraw.
    let consulted = Cell::new(false);
    let out = preview_url(
        false,
        "/x/y",
        |_| {
            consulted.set(true);
            true
        },
        |_| "u".to_string(),
    );
    assert_eq!(out, None);
    assert!(!consulted.get());
}

#[test]
fn unit_empty_path_null() {
    // P1 truthiness quirk: the EMPTY path is FALSY (the JS && on an
    // empty string yields "") — null before canDraw.
    let out = preview_url(true, "", |_| true, |_| "u".to_string());
    assert_eq!(out, None);
}

#[test]
fn unit_cannot_draw_null() {
    // P1: canDrawThumbnail false — the second guard leg — null.
    let out = preview_url(true, "/x/y", |_| false, |_| "u".to_string());
    assert_eq!(out, None);
}

#[test]
fn unit_path_passthrough_verbatim() {
    // The path reaches BOTH FFI seams verbatim (the port performs
    // no rewriting).
    let seen = std::cell::RefCell::new(String::new());
    preview_url(
        true,
        "/tmp/файл.png",
        |p| {
            *seen.borrow_mut() = p.to_string();
            true
        },
        |p| p.to_string(),
    );
    assert_eq!(*seen.borrow(), "/tmp/файл.png");
}

#[test]
fn unit_each_seam_exactly_once_when_admitted() {
    // One admitted call — one canDraw + one toFileURI (no
    // duplication, no retry).
    let calls = Cell::new(0);
    let out = preview_url(
        true,
        "/p",
        |_| {
            calls.set(calls.get() + 1);
            true
        },
        |_| {
            calls.set(calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(out, Some("u".to_string()));
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_guarded_call_no_uri_leg() {
    // The guard legs short-circuit: on a guard trip the toFileURI
    // leg NEVER runs (witness: the counter stays).
    let calls = Cell::new(0);
    let out = preview_url(
        false,
        "/p",
        |_| true,
        |_| {
            calls.set(calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(out, None);
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_security_long_unicode_path_no_panic() {
    // Security pin: long/unicode paths pass through the truthiness
    // chain cleanly (the port performs no parsing).
    let long = "/длинный/путь/".repeat(500);
    let out = preview_url(true, &long, |_| true, |p| p.to_string());
    assert_eq!(out, Some(long));
    let empty_like = String::new();
    assert_eq!(
        preview_url(true, &empty_like, |_| true, |_| "u".to_string()),
        None
    );
}

#[test]
fn family_pair_guard_chain_shape() {
    // Family pin: the early-return guard family — the B207
    // add_picker_observer port skips its legs on a held guard;
    // this port skips BOTH FFI legs on a truthiness trip (witness:
    // a guarded call fires zero downstream legs in both ports).
    let add_calls = Cell::new(0);
    rewritten_rust::zen::boosts::add_picker_observer(
        true,
        |_| add_calls.set(add_calls.get() + 1),
        || (),
    );
    assert_eq!(add_calls.get(), 0);
    let uri_calls = Cell::new(0);
    preview_url(
        true,
        "",
        |_| true,
        |_| {
            uri_calls.set(uri_calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(uri_calls.get(), 0);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift (the i%3/i%5 spread
    // covers all THREE guard outcomes).
    for i in 0..1000 {
        let succeeded = i % 2 == 0;
        let path = if i % 3 == 0 { "" } else { "/p" };
        let draw = i % 5 != 0;
        let expect = ref_preview(succeeded, path, draw);
        let actual = preview_url(succeeded, path, |_| draw, |p| format!("file://{p}"));
        assert_eq!(actual, expect, "case {i}");
    }
}
