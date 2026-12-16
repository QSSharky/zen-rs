// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `openingSpring()` —
// `src/zen/glance/ZenGlanceManager.mjs:919` (Q1245): the softened
// spring sample producer. The singleton seam is an `impl Fn` (called
// TWICE per invocation — probe P7a pins the sequence). Pins from
// probe b109_probe.js P7 (Node v24 host-language reimplementation
// with the recording harness; NOT original-code runs).
use rewritten_rust::zen::glance::{opening_spring, SpringSample};
use std::cell::RefCell;

/// The P7 fake singleton: fixed sample + recorded (duration, bounce)
/// calls. (No `Default` derive: `SpringSample` carries host data —
/// the harnesses construct it explicitly.)
struct FakeUI {
    calls: RefCell<Vec<(f64, f64)>>,
    sample: SpringSample,
}

impl FakeUI {
    fn seam(&self) -> impl Fn(f64, f64) -> SpringSample + use<'_> {
        |d, b| {
            self.calls.borrow_mut().push((d, b));
            SpringSample {
                progress: self.sample.progress.clone(),
                duration: self.sample.duration,
            }
        }
    }
}

fn fake_ui() -> FakeUI {
    FakeUI {
        calls: RefCell::new(vec![]),
        sample: SpringSample {
            progress: vec![0.0, 0.5, 1.2, 1.0, 0.98, 1.0],
            duration: 800.0,
        },
    }
}

#[test]
fn unit_call_sequence_pin() {
    // P7a: the seam fires TWICE — first (1000, 0.2) inside
    // springVisualDuration (`:235`), then (openingVisualDuration=1250,
    // 0.2) direct (`:920`). The sequence is the observable contract.
    let ui = fake_ui();
    opening_spring(1000.0, ui.seam());
    assert_eq!(*ui.calls.borrow(), vec![(1000.0, 0.2), (1250.0, 0.2)]);
}

#[test]
fn unit_duration_passthrough() {
    // P7b: the result duration is the RAW sample duration (800 —
    // the softening touches only the progress array).
    let ui = fake_ui();
    let result = opening_spring(1000.0, ui.seam());
    assert_eq!(result.duration, 800.0);
}

#[test]
fn unit_progress_softened_exact() {
    // P7b: the EXACT probe-pinned softened progress (the raw
    // [0, 0.5, 1.2, 1.0, 0.98, 1.0] spring softened through the
    // family pipeline).
    let ui = fake_ui();
    let result = opening_spring(1000.0, ui.seam());
    assert_eq!(
        result.progress,
        vec![
            0.0,
            0.92,
            1.018015311449805,
            0.9885376681920633,
            0.9860077863533911,
            1.0
        ]
    );
}

#[test]
fn unit_ovd_scales_with_glance_duration() {
    // The openingVisualDuration chain: ratio = 800/1000 = 0.8 →
    // ovd = glance/0.8. glance=800 → ovd=1000 (the second call's
    // first argument witnesses it).
    let ui = fake_ui();
    opening_spring(800.0, ui.seam());
    let calls = ui.calls.borrow();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].0, 1000.0);
    assert_eq!(calls[1].1, 0.2);
}

#[test]
fn edge_early_return_spring() {
    // The degenerate spring (no arrival ≥ 1 before the end): the
    // softener's early return passes the progress through; the
    // duration still flows.
    let ui = FakeUI {
        calls: RefCell::new(vec![]),
        sample: SpringSample {
            progress: vec![0.0, 0.5, 0.9],
            duration: 600.0,
        },
    };
    let result = opening_spring(1000.0, ui.seam());
    assert_eq!(result.progress, vec![0.0, 0.5, 0.9]);
    assert_eq!(result.duration, 600.0);
}

#[test]
fn family_softening_differs_from_raw() {
    // The family pin: the softened progress DIFFERS from the raw
    // spring (the softening is observable) and keeps the length.
    let ui = fake_ui();
    let result = opening_spring(1000.0, ui.seam());
    assert_eq!(result.progress.len(), ui.sample.progress.len());
    assert_ne!(result.progress, ui.sample.progress);
    // The final sample stays pinned to 1 (the soften_settle pin).
    assert_eq!(result.progress[result.progress.len() - 1], 1.0);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated invocations — identical results (the unit is
    // stateless; the seam is deterministic).
    let ui = fake_ui();
    let first = opening_spring(1000.0, ui.seam());
    let second = opening_spring(1000.0, ui.seam());
    assert_eq!(first, second);
    assert_eq!(ui.calls.borrow().len(), 4);
}

#[test]
fn security_no_surface() {
    // The domain is f64 + one Fn seam + Vec<f64> samples: no
    // injection surface; hostile sample values are inert data (the
    // arithmetic is total — no panic path).
    let ui = FakeUI {
        calls: RefCell::new(vec![]),
        sample: SpringSample {
            progress: vec![0.0, f64::NAN, 1.0],
            duration: f64::MAX,
        },
    };
    let result = opening_spring(1000.0, ui.seam());
    assert_eq!(result.progress.len(), 3);
    assert_eq!(result.duration, f64::MAX);
}
