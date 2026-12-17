// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#beginTabLanding(tab)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:717`
// (Q1745 — size 10): `this.#landing = true; this.refreshStripsNow();
// const copy = this.copyForTab(tab); if (!copy?.isConnected) { return
// null; } const rect = copy.getBoundingClientRect(); return rect.width
// && rect.height ? copy : null;` — the ORDER + the guards + the
// TRUTHINESS rect. Citation: ZenLibrarySpacesSection.mjs:717 — the
// queue row Q1745 (own line, exact, no range). Pins from probe
// b213_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::begin_tab_landing;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guard model.
fn ref_landing(copy: Option<u64>, connected: bool, rect: (f64, f64)) -> Option<u64> {
    // JS: copy?.isConnected guard + rect truthiness.
    let copy = copy?;
    if !connected {
        return None;
    }
    let (width, height) = rect;
    let width_truthy = width != 0.0 && width == width;
    let height_truthy = height != 0.0 && height == height;
    if width_truthy && height_truthy {
        Some(copy)
    } else {
        None
    }
}

fn landing(
    order: &RefCell<Vec<String>>,
    copy: Option<u64>,
    connected: bool,
    rect: (f64, f64),
) -> Option<u64> {
    begin_tab_landing(
        1,
        |v| order.borrow_mut().push(format!("set:{v}")),
        || order.borrow_mut().push("refresh".to_string()),
        |_| {
            order.borrow_mut().push("copy".to_string());
            copy
        },
        |c| {
            order.borrow_mut().push(format!("connect:{c}"));
            connected
        },
        |c| {
            order.borrow_mut().push(format!("rect:{c}"));
            rect
        },
    )
}

#[test]
fn unit_forward_full_path() {
    // P1: the full happy path — set → refresh → copy → connect →
    // rect → Some(copy).
    let order = RefCell::new(Vec::new());
    let result = landing(&order, Some(5), true, (10.0, 20.0));
    assert_eq!(result, Some(5));
    assert_eq!(
        *order.borrow(),
        vec!["set:true", "refresh", "copy", "connect:5", "rect:5"]
    );
}

#[test]
fn unit_null_copy_silent() {
    // P1: the null copy → NONE of the connect/rect legs run (the
    // optional-chain short-circuit).
    let order = RefCell::new(Vec::new());
    let result = landing(&order, None, true, (10.0, 20.0));
    assert_eq!(result, None);
    assert_eq!(*order.borrow(), vec!["set:true", "refresh", "copy"]);
}

#[test]
fn unit_disconnected_null() {
    // P1: the disconnected copy → None (the rect never runs).
    let order = RefCell::new(Vec::new());
    let result = landing(&order, Some(5), false, (10.0, 20.0));
    assert_eq!(result, None);
    assert!(!order.borrow().iter().any(|s| s.starts_with("rect")));
}

#[test]
fn unit_zero_width_null() {
    // P1 TRUTHINESS: the ZERO width is falsy → None (the JS
    // `rect.width &&` guard).
    let order = RefCell::new(Vec::new());
    let result = landing(&order, Some(5), true, (0.0, 20.0));
    assert_eq!(result, None);
}

#[test]
fn unit_zero_height_null() {
    // P1 TRUTHINESS: the ZERO height is falsy → None.
    let order = RefCell::new(Vec::new());
    let result = landing(&order, Some(5), true, (10.0, 0.0));
    assert_eq!(result, None);
}

#[test]
fn unit_nan_width_null() {
    // P1 TRUTHINESS corner: the NaN width is falsy in JS → None
    // (the port's self-comparison carries it).
    let order = RefCell::new(Vec::new());
    let result = landing(&order, Some(5), true, (f64::NAN, 20.0));
    assert_eq!(result, None);
}

#[test]
fn unit_both_truthy_some() {
    // P1: both rect dimensions truthy → Some(copy).
    let order = RefCell::new(Vec::new());
    let result = landing(&order, Some(5), true, (3.0, 4.0));
    assert_eq!(result, Some(5));
}

#[test]
fn unit_set_landing_true_verbatim() {
    // The landing flag write receives the VERBATIM true.
    let order = RefCell::new(Vec::new());
    landing(&order, Some(5), true, (1.0, 1.0));
    assert_eq!(order.borrow()[0], "set:true");
}

#[test]
fn family_pair_falsy_guard_null() {
    // Family pin: the falsy-guard-to-null family — the B208
    // preview_url guard returns None on the falsy path (empty);
    // this port returns None on the falsy rect dimensions (zero/
    // NaN) — witness: both guards map falsiness to the None result
    // BEFORE the value leg.
    let uri_calls = std::cell::Cell::new(0);
    rewritten_rust::zen::library::preview_url(
        true,
        "",
        |_| true,
        |_| {
            uri_calls.set(uri_calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(uri_calls.get(), 0);
    let order = RefCell::new(Vec::new());
    assert_eq!(landing(&order, Some(5), true, (0.0, 1.0)), None);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%5 spread covers
    // null-copy/disconnect/zero-width/NaN-width/happy corners).
    for i in 0..1000 {
        let copy = if i % 5 == 0 { None } else { Some(i as u64) };
        let connected = i % 5 != 1;
        let rect = match i % 5 {
            2 => (0.0, 1.0),
            3 => (f64::NAN, 1.0),
            4 => (2.0, 3.0),
            _ => (1.0, 1.0),
        };
        let expect = ref_landing(copy, connected, rect);
        let order = RefCell::new(Vec::new());
        let actual = landing(&order, copy, connected, rect);
        assert_eq!(actual, expect, "case {i}");
    }
}
