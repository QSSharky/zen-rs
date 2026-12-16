// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO common: per-branch tests for the clean-room
// `updateTabsToolbar` port (queue Q0798, original
// `ZenUIManager.mjs:380-403`). The port replaced the println mock
// that previously backed this DONE row (the mock lives in
// `src/zen/spaces/mocks.rs` and is intentionally untouched; P4
// decision 2026-12-16, spaces/welcome/tabs/folders precedent).
// Baseline categories plus one test per guard combination, clamp
// boundary and IEEE quirk.

use rewritten_rust::zen::common::{
    update_tabs_toolbar, TabsToolbarInput, FLOATING_URLBAR_MAX_WIDTH, FLOATING_URLBAR_MIN_HEIGHT,
};

fn base_input() -> TabsToolbarInput {
    TabsToolbarInput {
        bounds_height: 400.0,
        inner_height: 800.0,
        inner_width: 1200.0,
        from_resize_event: false,
        prevent_toolbar_rebuild: false,
    }
}

fn at(input: &TabsToolbarInput) -> rewritten_rust::zen::common::TabsToolbarUpdate {
    update_tabs_toolbar(input)
}

#[test]
fn unit_happy_path_default_call() {
    // fromResizeEvent=false (the JS default), prevent=false: both CSS
    // values compute, the guard passes, everything is recorded.
    let result = at(&base_input());
    assert_eq!(result.urlbar_height, 400.0);
    assert_eq!(result.top_value, "200px"); // 800/2 - 400/2
    assert_eq!(result.width_value, "750px"); // min(1200/1.5, 750) clamps
    assert!(result.hover_attribute_removed);
    assert!(result.recalculate_url_bar_height_called);
    assert!(result.update_tabs_containers_scheduled);
    assert!(result.update_tabs_containers_called);
    assert!(result.prevent_toolbar_rebuild_reset);
}

#[test]
fn unit_unclamped_values_pass_through() {
    // Height above the 333 floor and width below the 750 ceiling:
    // both values pass through verbatim.
    let mut input = base_input();
    input.bounds_height = 500.0;
    input.inner_width = 900.0; // 900/1.5 = 600 < 750
    let result = at(&input);
    assert_eq!(result.urlbar_height, 500.0);
    assert_eq!(result.top_value, "150px"); // 800/2 - 500/2
    assert_eq!(result.width_value, "600px");
}

#[test]
fn contract_constants_and_units_verbatim() {
    // The two clamping constants are the verbatim ZenUIManager values.
    assert_eq!(FLOATING_URLBAR_MIN_HEIGHT, 333.0);
    assert_eq!(FLOATING_URLBAR_MAX_WIDTH, 750.0);
    // Both CSS values carry the "px" suffix.
    let result = at(&base_input());
    assert!(result.top_value.ends_with("px"));
    assert!(result.width_value.ends_with("px"));
}

#[test]
fn edge_bounds_height_below_min_clamps() {
    // Math.max(333, 100) = 333; the top uses the CLAMPED height:
    // 800/2 - 333/2 = 400 - 166.5 = 233.5.
    let mut input = base_input();
    input.bounds_height = 100.0;
    let result = at(&input);
    assert_eq!(result.urlbar_height, 333.0);
    assert_eq!(result.top_value, "233.5px");
}

#[test]
fn edge_width_exactly_at_max_is_the_boundary() {
    // 1125/1.5 = 750 exactly — Math.min keeps it (not a clamp away).
    let mut input = base_input();
    input.inner_width = 1125.0;
    let result = at(&input);
    assert_eq!(result.width_value, "750px");
    // One unit above: still clamped to 750.
    input.inner_width = 1126.0;
    assert_eq!(at(&input).width_value, "750px");
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference mirroring the JS operations in a different
    // code style (explicit branches instead of the straight-line port).
    fn reference(input: &TabsToolbarInput) -> (f64, String, String, bool, bool) {
        let h = if input.bounds_height.is_nan() {
            f64::NAN
        } else if input.bounds_height > 333.0 {
            input.bounds_height
        } else {
            333.0
        };
        let top_raw = input.inner_height / 2.0 - h / 2.0;
        let top = if top_raw.is_nan() {
            "NaNpx".to_string()
        } else if top_raw.is_infinite() {
            if top_raw < 0.0 {
                "-Infinitypx".to_string()
            } else {
                "Infinitypx".to_string()
            }
        } else if top_raw == 0.0 {
            "0px".to_string()
        } else {
            format!("{}px", top_raw)
        };
        let w_raw = input.inner_width / 1.5;
        let w = if w_raw.is_nan() {
            f64::NAN
        } else if w_raw < 750.0 {
            w_raw
        } else {
            750.0
        };
        let width = if w.is_nan() {
            "NaNpx".to_string()
        } else if w.is_infinite() {
            if w < 0.0 {
                "-Infinitypx".to_string()
            } else {
                "Infinitypx".to_string()
            }
        } else if w == 0.0 {
            "0px".to_string()
        } else {
            format!("{}px", w)
        };
        let scheduled = !input.prevent_toolbar_rebuild && !input.from_resize_event;
        (h, top, width, scheduled, scheduled)
    }

    let cases = [
        (400.0, 800.0, 1200.0, false, false),
        (500.0, 800.0, 900.0, false, false),
        (100.0, 801.0, 1125.0, false, false),
        (333.0, 800.0, 1000.0, true, false),
        (400.0, 800.0, 1200.0, false, true),
        (400.0, 800.0, 1200.0, true, true),
        (0.0, 0.0, 0.0, false, false),
        (f64::NAN, 800.0, 1200.0, false, false),
        (400.0, f64::INFINITY, 1200.0, false, false),
        (400.0, 800.0, f64::NEG_INFINITY, false, false),
    ];
    for (bounds, inner_h, inner_w, from_resize, prevent) in cases {
        let input = TabsToolbarInput {
            bounds_height: bounds,
            inner_height: inner_h,
            inner_width: inner_w,
            from_resize_event: from_resize,
            prevent_toolbar_rebuild: prevent,
        };
        let result = at(&input);
        let (h, top, width, scheduled, called) = reference(&input);
        // NaN-aware height comparison (assert_eq! would fail NaN==NaN).
        let height_matches = if h.is_nan() {
            result.urlbar_height.is_nan()
        } else {
            result.urlbar_height == h
        };
        assert!(
            height_matches,
            "height for ({bounds}, {inner_h}, {inner_w})"
        );
        assert_eq!(result.top_value, top, "({bounds}, {inner_h}, {inner_w})");
        assert_eq!(
            result.width_value, width,
            "({bounds}, {inner_h}, {inner_w})"
        );
        assert_eq!(result.update_tabs_containers_scheduled, scheduled);
        assert_eq!(result.update_tabs_containers_called, called);
    }
}

#[test]
fn security_no_panic_over_extremes() {
    // Exotic inputs never panic; the IEEE quirks are exact.
    // NaN bounds poison Math.max → NaN top (JS poisoning).
    let mut input = base_input();
    input.bounds_height = f64::NAN;
    assert_eq!(at(&input).top_value, "NaNpx");
    assert!(at(&input).urlbar_height.is_nan());
    // Infinity window dimensions.
    input.bounds_height = 400.0;
    input.inner_height = f64::INFINITY;
    assert_eq!(at(&input).top_value, "Infinitypx");
    input.inner_height = f64::NEG_INFINITY;
    assert_eq!(at(&input).top_value, "-Infinitypx");
    input.inner_height = 800.0;
    input.inner_width = f64::NAN;
    assert_eq!(at(&input).width_value, "NaNpx");
    // -0 width: Math.min(-0, 750) = -0, and JS prints -0 as "0".
    input.inner_width = -0.0;
    assert_eq!(at(&input).width_value, "0px");
    // Zero top: 400/2 - 400/2 = +0 → "0px".
    input.bounds_height = 400.0;
    input.inner_height = 400.0;
    input.inner_width = 1200.0;
    assert_eq!(at(&input).top_value, "0px");
    // Huge finite values never panic.
    input.bounds_height = 1e300;
    input.inner_height = 1e300;
    input.inner_width = 1e300;
    let result = at(&input);
    assert!(result.top_value.ends_with("px"));
    assert_eq!(result.width_value, "750px"); // 1e300/1.5 clamps
}

// Branch: the timer guard TRUE arm — neither flag set → the
// setTimeout(…, 0) around updateTabsContainers is scheduled (and the
// 0 ms timer always fires: the two flags move together).
#[test]
fn branch_guard_schedules_when_neither_flag() {
    let result = at(&base_input());
    assert!(result.update_tabs_containers_scheduled);
    assert!(result.update_tabs_containers_called);
}

// Branch: the guard's first condition — _preventToolbarRebuild true
// blocks the schedule.
#[test]
fn branch_guard_prevent_flag_blocks_schedule() {
    let mut input = base_input();
    input.prevent_toolbar_rebuild = true;
    let result = at(&input);
    assert!(!result.update_tabs_containers_scheduled);
    assert!(!result.update_tabs_containers_called);
}

// Branch: the guard's second condition — fromResizeEvent true blocks
// the schedule (the resize path only needs the repositioning).
#[test]
fn branch_guard_resize_flag_blocks_schedule() {
    let mut input = base_input();
    input.from_resize_event = true;
    let result = at(&input);
    assert!(!result.update_tabs_containers_scheduled);
    assert!(!result.update_tabs_containers_called);
}

// Branch: both flags true — still one blocked schedule (the guard is
// a conjunction, not a sum).
#[test]
fn branch_guard_both_flags_block_schedule() {
    let mut input = base_input();
    input.from_resize_event = true;
    input.prevent_toolbar_rebuild = true;
    let result = at(&input);
    assert!(!result.update_tabs_containers_scheduled);
    assert!(!result.update_tabs_containers_called);
}

// Branch: the trailing state reset is UNCONDITIONAL — it runs in
// every guard combination (the assignment sits after the if).
#[test]
fn branch_reset_unconditional_in_all_guard_states() {
    for (from_resize, prevent) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut input = base_input();
        input.from_resize_event = from_resize;
        input.prevent_toolbar_rebuild = prevent;
        let result = at(&input);
        assert!(
            result.prevent_toolbar_rebuild_reset,
            "reset must run for ({from_resize}, {prevent})"
        );
        // The unguarded seams also run in every combination.
        assert!(result.hover_attribute_removed);
        assert!(result.recalculate_url_bar_height_called);
    }
}

// Contract: the width clamp boundary — two-thirds of the window, the
// repeating decimal prints via the shortest round-trip (JS and Rust
// agree on the digits).
#[test]
fn contract_width_repeating_decimal() {
    let mut input = base_input();
    input.inner_width = 1000.0; // 1000/1.5 = 666.66…
    let result = at(&input);
    assert_eq!(result.width_value, "666.6666666666666px");
}
