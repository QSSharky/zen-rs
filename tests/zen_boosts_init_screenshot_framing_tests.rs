// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init_screenshot_framing` — `src/zen/
// boosts/ZenBoostShareDialog.mjs:223` (Q0428 — size 63, SYNC): the
// wheel/slide/zoom transitions + the mouseup drag reset, modeled as pure
// transitions over the raw view params (the B249 convention). The
// scale ratio (Q0429) is called directly (same-module helper). Pins
// from probe b402_probe.mjs F1-F12.
use rewritten_rust::zen::boosts::{init_screenshot_framing, FramingDisposition, FramingEvent};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::purity_x1000;

// The base scenario: canvas 100 / client 50 -> the scale ratio 2; the
// rect at the origin (the pointer math rides the rect-relative pixels).
const CANVAS_WIDTH: f64 = 100.0;
const CLIENT_WIDTH: f64 = 50.0;
const RECT_LEFT: f64 = 0.0;
const RECT_TOP: f64 = 0.0;

fn wheel(
    ctrl_key: bool,
    meta_key: bool,
    delta_mode: i32,
    delta_x: f64,
    delta_y: f64,
    client_x: f64,
    client_y: f64,
) -> FramingEvent {
    FramingEvent::Wheel {
        ctrl_key,
        meta_key,
        delta_mode,
        delta_x,
        delta_y,
        client_x,
        client_y,
    }
}

fn framing(
    event: FramingEvent,
    view_zoom: f64,
    view_x: f64,
    view_y: f64,
) -> (FramingDisposition, f64, f64, f64) {
    let outcome = init_screenshot_framing(
        event,
        view_zoom,
        view_x,
        view_y,
        CANVAS_WIDTH,
        CLIENT_WIDTH,
        RECT_LEFT,
        RECT_TOP,
    );
    (
        outcome.disposition,
        outcome.view_zoom,
        outcome.view_x,
        outcome.view_y,
    )
}

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn unit_trackpad_slide_scaled_translations() {
    // F2a-e: no pinch keys + deltaMode DOM_DELTA_PIXEL (0) -> the
    // SLIDE branch: the view translates by the SCALED deltas (the ratio
    // 2): x 0 - 10*2 = -20; y 0 - 5*2 = -10; the zoom UNTOUCHED.
    let (disposition, zoom, x, y) =
        framing(wheel(false, false, 0, 10.0, 5.0, 0.0, 0.0), 2.0, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Slide);
    assert_eq!(zoom, 2.0);
    assert_eq!(x, -20.0);
    assert_eq!(y, -10.0);
}

#[test]
fn unit_pinch_zero_delta_unchanged() {
    // F7b/F8: the pinch with deltaY 0 -> the factor exp(0) = 1 -> the
    // zoom equals the view zoom -> the equality guard SILENT (Unchanged,
    // the view UNTOUCHED, NO redraw).
    let (disposition, zoom, x, y) =
        framing(wheel(true, false, 0, 0.0, 0.0, 25.0, 10.0), 2.0, 3.0, 4.0);
    assert_eq!(disposition, FramingDisposition::Unchanged);
    assert_eq!(zoom, 2.0);
    assert_eq!(x, 3.0);
    assert_eq!(y, 4.0);
}

#[test]
fn unit_pinch_zoom_pointer_anchor() {
    // F3/F4/F9: the pinch deltaY -50 -> the factor exp(0.5) clamped to
    // 1.25 -> the zoom 2.5; the pointer anchor: px = 25*2 = 50, the
    // ratio 2.5/2 = 1.25 -> view_x = 50 - 50*1.25 = -12.5; view_y =
    // 20 - 20*1.25 = -5.
    let (disposition, zoom, x, y) =
        framing(wheel(true, false, 0, 0.0, -50.0, 25.0, 10.0), 2.0, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert!(approx_eq(zoom, 2.5));
    assert!(approx_eq(x, -12.5));
    assert!(approx_eq(y, -5.0));
}

#[test]
fn unit_wheel_up_step() {
    // F3: the mouse wheel (deltaMode 1, no keys) deltaY < 0 -> the step
    // 1.1 -> the zoom 2*1.1 = 2.2.
    let (disposition, zoom, _, _) =
        framing(wheel(false, false, 1, 0.0, -100.0, 0.0, 0.0), 2.0, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert!(approx_eq(zoom, 2.2));
}

#[test]
fn unit_wheel_down_inverse_step() {
    // F3: deltaY >= 0 -> the 1/step leg (1/1.1) -> the zoom 2/1.1.
    let (disposition, zoom, _, _) =
        framing(wheel(false, false, 1, 0.0, 100.0, 0.0, 0.0), 2.0, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert!(approx_eq(zoom, 2.0 / 1.1));
}

#[test]
fn unit_wheel_zero_delta_takes_inverse_step() {
    // F3-QUIRK (recorded, not fixed): deltaY 0 is NOT < 0 -> the 1/step
    // leg (the DOWN direction), NOT the step.
    let (_, zoom, _, _) = framing(wheel(false, false, 1, 0.0, 0.0, 0.0, 0.0), 2.0, 0.0, 0.0);
    assert!(approx_eq(zoom, 2.0 / 1.1));
}

#[test]
fn unit_delta_mode_non_pixel_is_mouse_wheel() {
    // F2-QUIRK (recorded, not fixed): deltaMode !== DOM_DELTA_PIXEL (0)
    // -> the MOUSE-WHEEL zoom branch EVEN WITHOUT the pinch keys (the
    // trackpad-slide branch requires the pixel mode).
    let (disposition, zoom, _, _) = framing(
        wheel(false, false, 1, 10.0, -100.0, 0.0, 0.0),
        2.0,
        0.0,
        0.0,
    );
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert!(approx_eq(zoom, 2.2));
}

#[test]
fn unit_factor_max_clamp() {
    // F6a: the pinch deltaY -500 -> the raw factor exp(5) ~ 148 -> the
    // factor clamp min(1.25, ...) -> the zoom 2*1.25 = 2.5 (NOT the raw).
    let (_, zoom, _, _) = framing(wheel(false, true, 0, 0.0, -500.0, 0.0, 0.0), 2.0, 0.0, 0.0);
    assert!(approx_eq(zoom, 2.5));
}

#[test]
fn unit_factor_min_clamp() {
    // F6b: the pinch deltaY +500 -> the raw factor exp(-5) ~ 0.0067 ->
    // the factor clamp max(0.8, ...) -> the zoom 2*0.8 = 1.6.
    let (disposition, zoom, _, _) =
        framing(wheel(false, true, 0, 0.0, 500.0, 0.0, 0.0), 2.0, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert!(approx_eq(zoom, 1.6));
}

#[test]
fn unit_zoom_ceiling_max_four() {
    // F7a: the view zoom 3.9 × the clamped factor 1.25 = 4.875 -> the
    // ceiling min(4, ...) -> the zoom EXACTLY 4 (MAX_SCREENSHOT_ZOOM),
    // 4 != 3.9 -> Zoomed.
    let (disposition, zoom, _, _) =
        framing(wheel(false, true, 0, 0.0, -500.0, 0.0, 0.0), 3.9, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert_eq!(zoom, 4.0);
}

#[test]
fn unit_zoom_floor_clamps_back_to_unchanged() {
    // F7b-QUIRK (recorded, not fixed): the view zoom 1 + the factor
    // < 1 -> max(1, <1) clamps BACK to 1 -> the equality guard fires ->
    // UNCHANGED (SILENT, NO redraw — the zoom-out-at-floor dead end).
    let (disposition, zoom, _, _) =
        framing(wheel(false, false, 1, 0.0, 100.0, 0.0, 0.0), 1.0, 0.0, 0.0);
    assert_eq!(disposition, FramingDisposition::Unchanged);
    assert_eq!(zoom, 1.0);
}

#[test]
fn unit_mouseup_drag_cleared_view_untouched() {
    // F10: the mouseup handler -> the DragCleared disposition (the two
    // legs — the drag anchor null + the removeAttribute — are HOST
    // effects); the view UNTOUCHED.
    let (disposition, zoom, x, y) = framing(FramingEvent::MouseUp, 2.0, 5.0, 7.0);
    assert_eq!(disposition, FramingDisposition::DragCleared);
    assert_eq!(zoom, 2.0);
    assert_eq!(x, 5.0);
    assert_eq!(y, 7.0);
}

#[test]
fn unit_nan_view_zoom_faithful_not_unchanged() {
    // F8 sibling (recorded, not fixed): the NaN view zoom -> the NaN
    // clamped zoom -> `zoom === view.zoom` is FALSE for NaN (the JS
    // identity semantics — f64 `==` preserves them) -> the Zoomed leg
    // RUNS (the view coords go NaN through the ratio).
    let (disposition, zoom, x, _) = framing(
        wheel(true, false, 0, 0.0, -50.0, 25.0, 10.0),
        f64::NAN,
        0.0,
        0.0,
    );
    assert_eq!(disposition, FramingDisposition::Zoomed);
    assert!(zoom.is_nan());
    assert!(x.is_nan());
}

#[test]
fn purity_1000_slide_case() {
    // The pure transition — identical across 1000 calls.
    let result =
        purity_x1000(|| framing(wheel(false, false, 0, 10.0, 5.0, 0.0, 0.0), 2.0, 0.0, 0.0));
    assert_eq!(result.0, FramingDisposition::Slide);
    assert_eq!(result.1, 2.0);
    assert_eq!(result.2, -20.0);
    assert_eq!(result.3, -10.0);
}
