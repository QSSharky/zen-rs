// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO welcome: per-branch tests for the clean-room
// `centerWindowOnScreen` port (queue Q3197, original
// `ZenWelcome.mjs:1010-1030`) with its faithful dependency
// `lockWindowSize` (Q3195, `ZenWelcome.mjs:995-1001`). The ports replaced the
// println mocks that previously backed the DONE rows (user decision
// 2026-12-16, spaces precedent). Baseline categories plus one test per
// clamp/offset branch and per lock property.

use rewritten_rust::zen::welcome::{
    center_window_on_paint, center_window_on_screen, lock_window_size, ScreenMetrics, StyleProperty,
};

fn screen() -> ScreenMetrics {
    ScreenMetrics {
        avail_width: 1920.0,
        avail_height: 1080.0,
        avail_left: 0.0,
        avail_top: 0.0,
    }
}

fn lock_prop<'a>(props: &'a [StyleProperty], name: &str) -> Option<&'a StyleProperty> {
    props.iter().find(|prop| prop.name == name)
}

#[test]
fn unit_registration_shape() {
    // The synchronous behavior of `centerWindowOnScreen` is the
    // addEventListener record: MozAfterPaint, once.
    let registration = center_window_on_screen();
    assert_eq!(registration.event, "MozAfterPaint");
    assert!(
        registration.once,
        "{{ once: true }} — the handler never fires twice"
    );
}

#[test]
fn unit_full_handler_sequence() {
    // 1920x1080 at origin: clamped size, centered move, four locked
    // properties, all seam calls executed.
    let result = center_window_on_paint(&screen());
    assert_eq!(result.width, 1200.0);
    assert_eq!(result.height, 720.0);
    assert!(result.resize_called);
    assert!(result.focus_called);
    assert!(result.rollup_all_popups_called);
    assert_eq!(result.moved_to, (360.0, 180.0));
    assert_eq!(result.size_lock.len(), 4);
}

#[test]
fn contract_lock_names_order_and_priority() {
    // The four setProperty calls in source order (`:996-999`), every
    // priority "important".
    let props = lock_window_size(1200.0, 720.0);
    let names: Vec<&str> = props.iter().map(|prop| prop.name).collect();
    assert_eq!(
        names,
        ["min-width", "max-width", "min-height", "max-height"]
    );
    assert!(props.iter().all(|prop| prop.priority == "important"));
}

#[test]
fn contract_lock_maps_width_to_height() {
    // The fidelity pin: min/max-width carry `width`, min/max-height
    // carry `height` (the lib.rs mock passed `width` for all four —
    // recorded in FINDINGS, not fixed there).
    let props = lock_window_size(1200.0, 720.0);
    assert_eq!(
        lock_prop(&props, "min-width").map(|prop| prop.value.as_str()),
        Some("1200px")
    );
    assert_eq!(
        lock_prop(&props, "max-width").map(|prop| prop.value.as_str()),
        Some("1200px")
    );
    assert_eq!(
        lock_prop(&props, "min-height").map(|prop| prop.value.as_str()),
        Some("720px"),
        "height, not width"
    );
    assert_eq!(
        lock_prop(&props, "max-height").map(|prop| prop.value.as_str()),
        Some("720px"),
        "height, not width"
    );
}

#[test]
fn contract_js_px_stringification() {
    // The `${value}px` template-literal semantics: integral values lose
    // the trailing ".0", halves keep ".5", NaN stringifies as "NaN".
    assert_eq!(lock_window_size(1200.0, 720.0)[0].value, "1200px");
    assert_eq!(lock_window_size(800.5, 600.25)[0].value, "800.5px");
    assert_eq!(lock_window_size(800.5, 600.25)[2].value, "600.25px");
    assert_eq!(lock_window_size(f64::NAN, 0.0)[0].value, "NaNpx");
}

// Branch: the width clamp upper arm — availWidth beyond 1200 clamps.
#[test]
fn branch_width_clamped_to_1200() {
    let mut metrics = screen();
    metrics.avail_width = 1920.0;
    assert_eq!(center_window_on_paint(&metrics).width, 1200.0);
}

// Branch: the width clamp lower arm — availWidth under 1200 passes.
#[test]
fn branch_width_under_limit_passes_through() {
    let mut metrics = screen();
    metrics.avail_width = 800.0;
    assert_eq!(center_window_on_paint(&metrics).width, 800.0);
}

// Branch: the height clamp upper arm.
#[test]
fn branch_height_clamped_to_720() {
    let mut metrics = screen();
    metrics.avail_height = 1080.0;
    assert_eq!(center_window_on_paint(&metrics).height, 720.0);
}

// Branch: the height clamp lower arm.
#[test]
fn branch_height_under_limit_passes_through() {
    let mut metrics = screen();
    metrics.avail_height = 600.0;
    assert_eq!(center_window_on_paint(&metrics).height, 600.0);
}

// Branch: the moveTo centering on a large screen — (1920-1200)/2 = 360,
// (1080-720)/2 = 180 at origin.
#[test]
fn branch_move_centers_on_large_screen() {
    let result = center_window_on_paint(&screen());
    assert_eq!(result.moved_to, (360.0, 180.0));
}

// Branch: the moveTo zero offsets on a small screen — both clamps pass
// through, both differences are zero.
#[test]
fn branch_move_zero_on_small_screen() {
    let mut metrics = screen();
    metrics.avail_width = 800.0;
    metrics.avail_height = 600.0;
    let result = center_window_on_paint(&metrics);
    assert_eq!(result.moved_to, (0.0, 0.0));
}

// Branch: the fractional half — an odd pixel surplus halves to .5 (the
// f64 fidelity the port documents).
#[test]
fn branch_move_fractional_halves() {
    let mut metrics = screen();
    metrics.avail_width = 1201.0;
    metrics.avail_height = 721.0;
    let result = center_window_on_paint(&metrics);
    assert_eq!(result.width, 1200.0);
    assert_eq!(result.height, 720.0);
    assert_eq!(result.moved_to, (0.5, 0.5));
}

// Branch: the availLeft/availTop offsets add to the centering.
#[test]
fn branch_move_adds_avail_left_top() {
    let mut metrics = screen();
    metrics.avail_left = 50.0;
    metrics.avail_top = 30.0;
    let result = center_window_on_paint(&metrics);
    assert_eq!(result.moved_to, (410.0, 210.0));
}

// Branch: the JS Math.min NaN poisoning — Rust f64::min would ignore
// the NaN (divergence modeled in js_min, pinned here). The poisoned
// width also poisons the x coordinate; the height is unaffected.
#[test]
fn branch_nan_poisons_math_min() {
    let mut metrics = screen();
    metrics.avail_width = f64::NAN;
    let result = center_window_on_paint(&metrics);
    assert!(result.width.is_nan(), "Math.min(1200, NaN) is NaN");
    assert_eq!(result.height, 720.0, "height clamp unaffected");
    assert!(result.moved_to.0.is_nan(), "NaN flows into moveTo x");
    assert_eq!(result.moved_to.1, 180.0);
}

#[test]
fn behavioral_independent_reference_over_screen_sample() {
    // Independent reference over a screen sample, written branchy in a
    // different style; every observable compared.
    let samples = [
        ScreenMetrics {
            avail_width: 1920.0,
            avail_height: 1080.0,
            avail_left: 0.0,
            avail_top: 0.0,
        },
        ScreenMetrics {
            avail_width: 800.0,
            avail_height: 600.0,
            avail_left: 10.0,
            avail_top: 20.0,
        },
        ScreenMetrics {
            avail_width: 1201.0,
            avail_height: 721.0,
            avail_left: 0.0,
            avail_top: 0.0,
        },
        ScreenMetrics {
            avail_width: 1200.0,
            avail_height: 720.0,
            avail_left: 5.0,
            avail_top: 5.0,
        },
    ];
    for metrics in samples {
        let result = center_window_on_paint(&metrics);
        let expected_width = if metrics.avail_width < 1200.0 {
            metrics.avail_width
        } else {
            1200.0
        };
        let expected_height = if metrics.avail_height < 720.0 {
            metrics.avail_height
        } else {
            720.0
        };
        assert_eq!(result.width, expected_width);
        assert_eq!(result.height, expected_height);
        assert_eq!(
            result.moved_to,
            (
                metrics.avail_left + (metrics.avail_width - expected_width) / 2.0,
                metrics.avail_top + (metrics.avail_height - expected_height) / 2.0,
            )
        );
        assert_eq!(
            result.size_lock,
            vec![
                StyleProperty {
                    name: "min-width",
                    value: format!("{}px", expected_width),
                    priority: "important",
                },
                StyleProperty {
                    name: "max-width",
                    value: format!("{}px", expected_width),
                    priority: "important",
                },
                StyleProperty {
                    name: "min-height",
                    value: format!("{}px", expected_height),
                    priority: "important",
                },
                StyleProperty {
                    name: "max-height",
                    value: format!("{}px", expected_height),
                    priority: "important",
                },
            ]
        );
    }
}

#[test]
fn security_no_panic_over_metric_matrix() {
    // Extreme metrics (zero, negative, NaN, Infinity) never panic; the
    // structural invariants hold.
    let extremes = [0.0, -500.0, f64::NAN, f64::INFINITY, 1200.0, 720.0];
    for width in extremes {
        for height in extremes {
            let metrics = ScreenMetrics {
                avail_width: width,
                avail_height: height,
                avail_left: 0.0,
                avail_top: 0.0,
            };
            let result = center_window_on_paint(&metrics);
            assert!(result.width.is_nan() || result.width <= 1200.0);
            assert!(result.height.is_nan() || result.height <= 720.0);
            assert_eq!(result.size_lock.len(), 4);
            assert!(result.resize_called && result.focus_called);
            assert!(result.rollup_all_popups_called);
        }
    }
}

// Branch: `lock_window_size` standalone — the dependency port called
// directly with distinct dimensions.
#[test]
fn branch_lock_window_size_standalone() {
    let props = lock_window_size(1024.0, 768.0);
    assert_eq!(
        props
            .iter()
            .map(|prop| (prop.name, prop.value.as_str(), prop.priority))
            .collect::<Vec<_>>(),
        [
            ("min-width", "1024px", "important"),
            ("max-width", "1024px", "important"),
            ("min-height", "768px", "important"),
            ("max-height", "768px", "important"),
        ]
    );
}
