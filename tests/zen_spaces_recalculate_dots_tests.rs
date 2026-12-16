// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `recalculateDots` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2396` (Q2503):
// `for (const color of colors) { this.createDot(color, true); }`. Probe
// pins (/tmp/opencode/b089_probe.js): call-count == color count, ORDER
// preserved, second arg VERBATIM `true`; empty → zero calls. SEAM:
// `create_dot` ← the DOM `createDot` method (:2410+, not ported);
// GradientColor from `theme_structure` (B088). Expected values pinned by
// local Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{recalculate_dots, GradientColor, GradientColorValue};
use std::cell::{Cell, RefCell};

fn dot(c: &str) -> GradientColor {
    GradientColor {
        c: GradientColorValue::Css(c.to_string()),
        is_primary: false,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

#[test]
fn unit_three_colors_three_calls_in_order() {
    // Probe: 3 colors → 3 calls; order = a,b,c.
    let colors = vec![dot("a"), dot("b"), dot("c")];
    let seen = Cell::new(0usize);
    let order = RefCell::new(Vec::new());
    let collector = |color: &GradientColor, _from_workspace: bool| {
        seen.set(seen.get() + 1);
        if let GradientColorValue::Css(s) = &color.c {
            order.borrow_mut().push(s.clone());
        }
    };
    recalculate_dots(&colors, &collector);
    assert_eq!(seen.get(), 3);
    assert_eq!(
        *order.borrow(),
        vec!["a".to_string(), "b".to_string(), "c".to_string()]
    );
}

#[test]
fn from_workspace_verbatim_true() {
    // Probe: ALL fromWorkspace===true (the literal `true` at :2398).
    let colors = vec![dot("a"), dot("b"), dot("c")];
    let all_true = Cell::new(true);
    let checker = |_color: &GradientColor, from_workspace: bool| {
        if !from_workspace {
            all_true.set(false);
        }
    };
    recalculate_dots(&colors, &checker);
    assert!(all_true.get());
}

#[test]
fn empty_array_zero_calls() {
    // Probe: empty → 0 calls (no crash).
    let colors: Vec<GradientColor> = vec![];
    let calls = Cell::new(0usize);
    let counter = |_color: &GradientColor, _from_workspace: bool| {
        calls.set(calls.get() + 1);
    };
    recalculate_dots(&colors, &counter);
    assert_eq!(calls.get(), 0);
}

#[test]
fn single_color_one_call() {
    let colors = vec![dot("solo")];
    let calls = Cell::new(0usize);
    let saw_true = Cell::new(false);
    let counter = |_color: &GradientColor, from_workspace: bool| {
        calls.set(calls.get() + 1);
        saw_true.set(from_workspace);
    };
    recalculate_dots(&colors, &counter);
    assert_eq!(calls.get(), 1);
    assert!(saw_true.get());
}

#[test]
fn order_preserved_long() {
    // 5 entries — the for..of order is the slice order.
    let names = ["e1", "e2", "e3", "e4", "e5"];
    let colors: Vec<GradientColor> = names.iter().map(|n| dot(n)).collect();
    let order = RefCell::new(Vec::new());
    let collector = |color: &GradientColor, _from_workspace: bool| {
        if let GradientColorValue::Css(s) = &color.c {
            let idx = names.iter().position(|n| n == s).unwrap_or(99);
            order.borrow_mut().push(idx);
        }
    };
    recalculate_dots(&colors, &collector);
    assert_eq!(*order.borrow(), vec![0, 1, 2, 3, 4]);
}

#[test]
fn entries_pass_through_unchanged() {
    // The seam receives the ENTRIES unchanged — full GradientColor
    // schema (is_primary/is_custom survive; the loop does not touch them).
    let primary = GradientColor {
        c: GradientColorValue::Rgb([255.0, 128.0, 0.0]),
        is_primary: true,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    };
    let custom = GradientColor {
        c: GradientColorValue::Css("rgb(1, 2, 3)".to_string()),
        is_primary: false,
        is_custom: true,
        algorithm: String::new(),
        lightness: 50.0,
    };
    let colors = vec![primary.clone(), custom.clone()];
    let got = RefCell::new(Vec::new());
    let collector = |color: &GradientColor, _from_workspace: bool| {
        got.borrow_mut().push(color.clone());
    };
    recalculate_dots(&colors, &collector);
    assert_eq!(*got.borrow(), vec![primary, custom]);
}

#[test]
fn purity_determinism() {
    let colors = vec![dot("a"), dot("b")];
    for _ in 0..3 {
        let calls = Cell::new(0usize);
        let counter = |_color: &GradientColor, _from_workspace: bool| {
            calls.set(calls.get() + 1);
        };
        recalculate_dots(&colors, &counter);
        assert_eq!(calls.get(), 2);
    }
}
