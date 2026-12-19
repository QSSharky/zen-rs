// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `speedText` —
// `src/zen/library/ZenLibraryUtils.sys.mjs:340-346` (Q1458 — size 7,
// the ZenLibraryUtils «download status» trio; the original is
// module-PRIVATE — the B171 plain-fn precedent). Citation:
// ZenLibraryUtils.sys.mjs:340 — the queue row Q1458 (own line, exact
// — the B348 self-citation discipline: NO sibling file:line cites).
// Pins from probe b350_probe.js S1-S7 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::zen_library_utils::{
    speed_text, SpeedTextArgs, SpeedTextDownload,
};
use std::cell::RefCell;

fn run_speed_text(
    download: SpeedTextDownload,
    convert_byte_units: impl FnOnce(f64) -> SpeedTextArgs,
    format_value_sync: &dyn Fn(&str, Option<SpeedTextArgs>) -> String,
) -> String {
    speed_text(download, convert_byte_units, format_value_sync)
}

// S1+S1b: the pass leg — convert ONCE with the exact speed, the
// verbatim key, the {rate, unit} handles ride as the opaque pair.
#[test]
fn unit_pass_leg_convert_once_verbatim_key() {
    let log = RefCell::new(Vec::<String>::new());
    let convert = |speed: f64| -> SpeedTextArgs {
        log.borrow_mut().push(format!("convert:{speed}"));
        SpeedTextArgs { rate: 32, unit: 7 }
    };
    let fmt = |id: &str, args: Option<SpeedTextArgs>| -> String {
        let args = args.expect("the pass leg always carries the converted pair");
        log.borrow_mut()
            .push(format!("{id}:{}:{}", args.rate, args.unit));
        format!("{}-{}", args.rate, args.unit)
    };
    let out = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: 33554432.0,
        },
        convert,
        &fmt,
    );
    assert_eq!(out, "32-7");
    assert_eq!(
        *log.borrow(),
        vec![
            "convert:33554432".to_string(),
            "library-downloads-speed:32:7".to_string(),
        ]
    );
}

// S1b (order): convert runs FIRST with the exact speed; the format
// seam receives the pair convert produced (pass-through identity —
// the unit reads no members; the Debug shape pins the handle pair).
#[test]
fn unit_order_convert_before_format() {
    let log = RefCell::new(Vec::<String>::new());
    let convert = |speed: f64| -> SpeedTextArgs {
        log.borrow_mut().push(format!("convert:{speed}"));
        SpeedTextArgs { rate: 11, unit: 22 }
    };
    let fmt = |id: &str, args: Option<SpeedTextArgs>| -> String {
        log.borrow_mut().push(format!("format:{id}:{args:?}"));
        "done".to_string()
    };
    let out = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: 1.5,
        },
        convert,
        &fmt,
    );
    assert_eq!(out, "done");
    assert_eq!(
        *log.borrow(),
        vec![
            "convert:1.5".to_string(),
            "format:library-downloads-speed:Some(SpeedTextArgs { rate: 11, unit: 22 })".to_string(),
        ]
    );
}

// S6: the smallest positive speed passes the guard (0.5 > 0).
#[test]
fn behavioral_smallest_positive_speed() {
    let called = RefCell::new(false);
    let convert = |_speed: f64| -> SpeedTextArgs {
        *called.borrow_mut() = true;
        SpeedTextArgs { rate: 1, unit: 2 }
    };
    let fmt = |_id: &str, args: Option<SpeedTextArgs>| -> String {
        let args = args.expect("the pass leg carries the pair");
        format!("{}{}", args.rate, args.unit)
    };
    let out = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: 0.5,
        },
        convert,
        &fmt,
    );
    assert_eq!(out, "12");
    assert!(*called.borrow());
}

// S2: stopped — the guard answers "" BEFORE any seam runs (convert
// ZERO times, format ZERO times).
#[test]
fn edge_stopped_guard_answers_empty() {
    let calls = RefCell::new(0usize);
    let convert = |_speed: f64| -> SpeedTextArgs {
        *calls.borrow_mut() += 1;
        SpeedTextArgs { rate: 1, unit: 2 }
    };
    let fmt = |_id: &str, _args: Option<SpeedTextArgs>| -> String {
        *calls.borrow_mut() += 1;
        "X".to_string()
    };
    let out = run_speed_text(
        SpeedTextDownload {
            stopped: true,
            speed: 100.0,
        },
        convert,
        &fmt,
    );
    assert_eq!(out, "");
    assert_eq!(*calls.borrow(), 0);
}

// S3+S4: zero and negative speeds — the guard catches them
// (0 > 0 is false; -5 > 0 is false). The -0.0 boundary: JS
// -0 > 0 is false — the guard catches it too.
#[test]
fn edge_zero_and_negative_guard() {
    let fmt = |_id: &str, _args: Option<SpeedTextArgs>| -> String { "X".to_string() };
    let out0 = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: 0.0,
        },
        |_speed: f64| SpeedTextArgs { rate: 1, unit: 2 },
        &fmt,
    );
    assert_eq!(out0, "");
    let out_neg = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: -5.0,
        },
        |_speed: f64| SpeedTextArgs { rate: 1, unit: 2 },
        &fmt,
    );
    assert_eq!(out_neg, "");
    let out_neg_zero = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: -0.0,
        },
        |_speed: f64| SpeedTextArgs { rate: 1, unit: 2 },
        &fmt,
    );
    assert_eq!(out_neg_zero, "");
}

// S5 + contrast: the QUIRK — NaN rides the guard: NaN > 0 is
// false => !false => "" (the double negation, NOT a NaN special-
// case); the contrast — the smallest positive speed DOES pass.
#[test]
fn family_nan_rides_the_guard() {
    let convert = |speed: f64| -> SpeedTextArgs {
        SpeedTextArgs {
            rate: speed as u64,
            unit: 0,
        }
    };
    let fmt = |_id: &str, args: Option<SpeedTextArgs>| -> String {
        let args = args.expect("the pass leg carries the pair");
        format!("{}", args.rate)
    };
    let nan_out = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: f64::NAN,
        },
        convert,
        &fmt,
    );
    assert_eq!(nan_out, "");
    let pass_out = run_speed_text(
        SpeedTextDownload {
            stopped: false,
            speed: 0.5,
        },
        convert,
        &fmt,
    );
    assert_eq!(pass_out, "0");
}

// S7: x1000 — deterministic per speed (convert echoes the speed,
// the format echoes rate:unit).
#[test]
fn purity_1000_calls() {
    for i in 1..=1000 {
        let convert = |speed: f64| -> SpeedTextArgs {
            SpeedTextArgs {
                rate: speed as u64,
                unit: 7,
            }
        };
        let fmt = |_id: &str, args: Option<SpeedTextArgs>| -> String {
            let args = args.expect("the pass leg carries the pair");
            format!("{}:{}", args.rate, args.unit)
        };
        let out = run_speed_text(
            SpeedTextDownload {
                stopped: false,
                speed: i as f64,
            },
            convert,
            &fmt,
        );
        assert_eq!(out, format!("{i}:7"));
    }
}
