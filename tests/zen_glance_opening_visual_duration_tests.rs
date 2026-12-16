// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `openingVisualDuration()` —
// `src/zen/glance/ZenGlanceManager.mjs:907` (Q1244): the spring
// duration getter delegating to the ported `springVisualDuration`
// (Q0791 DONE) with the VERBATIM GLANCE_OPEN_BOUNCE. Pins from
// probe b109_probe.js P6 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::common::SpringProgressSample;
use rewritten_rust::zen::glance::{opening_visual_duration, GLANCE_OPEN_BOUNCE};
use std::cell::RefCell;

#[derive(Default)]
struct Recorder {
    calls: RefCell<Vec<(f64, f64)>>,
    sample_duration: f64,
}

impl Recorder {
    fn seam(&self) -> impl FnOnce(f64, f64) -> SpringProgressSample + use<'_> {
        |d, b| {
            self.calls.borrow_mut().push((d, b));
            SpringProgressSample {
                duration: self.sample_duration,
            }
        }
    }
}

#[test]
fn unit_settle_ratio_halves_doubles() {
    // P6a: springProgress(1000, 0.2).duration = 500 → settleRatio
    // 0.5 → 1000/0.5 = 2000 (the exact witness).
    let r = Recorder {
        sample_duration: 500.0,
        ..Default::default()
    };
    assert_eq!(opening_visual_duration(1000.0, r.seam()), 2000.0);
}

#[test]
fn unit_settle_ratio_one_unchanged() {
    // P6b: ratio 1 → the duration passes through unchanged.
    let r = Recorder {
        sample_duration: 1000.0,
        ..Default::default()
    };
    assert_eq!(opening_visual_duration(1000.0, r.seam()), 1000.0);
    // A different glance duration scales by the same ratio: 600/0.5.
    let r2 = Recorder {
        sample_duration: 500.0,
        ..Default::default()
    };
    assert_eq!(opening_visual_duration(600.0, r2.seam()), 1200.0);
}

#[test]
fn unit_seam_arguments_verbatim() {
    // The seam receives (1000, GLANCE_OPEN_BOUNCE) — the VERBATIM
    // literals from springVisualDuration's body (`:235`:
    // springProgress(1000, bounce)) and the `:10` constant.
    let r = Recorder {
        sample_duration: 800.0,
        ..Default::default()
    };
    opening_visual_duration(1000.0, r.seam());
    assert_eq!(*r.calls.borrow(), vec![(1000.0, 0.2)]);
    assert_eq!(GLANCE_OPEN_BOUNCE, 0.2);
}

#[test]
fn unit_animation_duration_passthrough() {
    // The pref-driven glance duration is the numerator: ratio 2 →
    // duration/0.5 = ×2 (the arithmetic witness).
    let r = Recorder {
        sample_duration: 500.0,
        ..Default::default()
    };
    assert_eq!(opening_visual_duration(300.0, r.seam()), 600.0);
}

#[test]
fn edge_zero_and_nan() {
    // The degenerate domain (documented, not chased): 0/ratio = 0;
    // a NaN sample duration → NaN settleRatio → NaN result (the
    // IEEE mirror of the JS division).
    let r = Recorder {
        sample_duration: 500.0,
        ..Default::default()
    };
    assert_eq!(opening_visual_duration(0.0, r.seam()), 0.0);
    let r2 = Recorder {
        sample_duration: f64::NAN,
        ..Default::default()
    };
    assert!(opening_visual_duration(1000.0, r2.seam()).is_nan());
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results.
    for k in 0..1000 {
        let r = Recorder {
            sample_duration: 800.0,
            ..Default::default()
        };
        assert_eq!(
            opening_visual_duration(k as f64, r.seam()),
            opening_visual_duration(k as f64, r.seam())
        );
    }
}

#[test]
fn family_bounce_constant_shared() {
    // The family pin: the bounce reaches the seam as the VERBATIM
    // 0.2 for ANY glance duration (the constant is fixed, not
    // caller-chosen).
    for d in [100.0, 500.0, 2000.0] {
        let r = Recorder {
            sample_duration: 900.0,
            ..Default::default()
        };
        opening_visual_duration(d, r.seam());
        assert_eq!(*r.calls.borrow(), vec![(1000.0, 0.2)]);
    }
}

#[test]
fn security_no_surface() {
    // The domain is f64 + one FnOnce seam: no injection surface;
    // hostile durations are inert floats; determinism holds.
    let r = Recorder {
        sample_duration: 700.0,
        ..Default::default()
    };
    let first = opening_visual_duration(f64::MAX, r.seam());
    let r2 = Recorder {
        sample_duration: 700.0,
        ..Default::default()
    };
    assert_eq!(first, opening_visual_duration(f64::MAX, r2.seam()));
}
