// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `measure` — `src/zen/folders/ZenFolders.mjs:1591`
// (Q1176 — size 7): the INNER closure of #animateItem — the
// computed-style resolver ("auto" → rect value ?? 0 + "px" suffix;
// non-auto value VERBATIM). Pins from probe b147_probe.js P10
// (Node v24 host-language reimplementation; NOT original-code
// runs). The number-format caveat (JS String() vs Rust Display
// outside the pragmatic pixel domain) is documented in the port,
// NOT pinned here. Citation: ZenFolders.mjs:1591 — the queue row
// Q1176 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::measure;

/// The scenario — computed + rect value tables.
#[derive(Debug)]
struct Scen {
    computed: Vec<(String, String)>,
    rect: Vec<(String, Option<f64>)>,
}

fn run(s: &Scen, prop: &str, log: &Rc<RefCell<Vec<String>>>) -> String {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let prop_s = prop.to_string();
    measure(
        prop,
        move |p| {
            l1.borrow_mut().push(format!("computed:{p}"));
            s.computed
                .iter()
                .find(|(k, _)| k == p)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        },
        move |p| {
            l2.borrow_mut().push(format!("rect:{p}"));
            s.rect.iter().find(|(k, _)| k == p).and_then(|(_, v)| *v)
        },
    )
}

/// Independent reference — an explicit if/else with String
/// concatenation (a different shape than format!).
fn reference(s: &Scen, prop: &str) -> String {
    let computed_value = s
        .computed
        .iter()
        .find(|(k, _)| k == prop)
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    if computed_value == "auto" {
        let rect_value = s.rect.iter().find(|(k, _)| k == prop).and_then(|(_, v)| *v);
        match rect_value {
            // JS: `${v ?? 0}px` — the nullish coalescing.
            Some(v) => format!("{v}px"),
            None => "0px".to_string(),
        }
    } else {
        computed_value
    }
}

#[test]
fn unit_auto_uses_rect_value() {
    // P10a: "auto" → the rect value + the VERBATIM "px" suffix.
    let s = Scen {
        computed: vec![("height".to_string(), "auto".to_string())],
        rect: vec![("height".to_string(), Some(12.5))],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, "height", &log), "12.5px");
}

#[test]
fn unit_auto_missing_rect_zero() {
    // P10b: "auto" + an ABSENT rect value → the `?? 0` → "0px".
    let s = Scen {
        computed: vec![("width".to_string(), "auto".to_string())],
        rect: vec![],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, "width", &log), "0px");
    assert!(log.borrow().contains(&"rect:width".to_string()));
}

#[test]
fn unit_non_auto_verbatim() {
    // P10c: a non-auto computed value returns VERBATIM (NO rect
    // read — the seam does NOT fire).
    let s = Scen {
        computed: vec![("height".to_string(), "13px".to_string())],
        rect: vec![("height".to_string(), Some(99.0))],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, "height", &log), "13px");
    assert!(!log.borrow().iter().any(|e| e.starts_with("rect:")));
}

#[test]
fn unit_auto_rect_zero_value() {
    // P10d: the rect value IS 0 (defined) → "0px" — the ?? 0 path
    // is for UNDEFINED, but 0 renders the same.
    let s = Scen {
        computed: vec![("top".to_string(), "auto".to_string())],
        rect: vec![("top".to_string(), Some(0.0))],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, "top", &log), "0px");
}

#[test]
fn unit_read_order_computed_then_rect() {
    // The computed read ALWAYS fires first (the value check); the
    // rect read ONLY for "auto".
    let s = Scen {
        computed: vec![("height".to_string(), "auto".to_string())],
        rect: vec![("height".to_string(), Some(5.0))],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let _ = run(&s, "height", &log);
    assert_eq!(
        *log.borrow(),
        vec!["computed:height".to_string(), "rect:height".to_string()]
    );
}

#[test]
fn unit_arbitrary_prop_seam_verbatim() {
    // The prop travels VERBATIM into the seams (an arbitrary
    // property name — the handles are strings, not arithmetic).
    let s = Scen {
        computed: vec![("weird-prop".to_string(), "auto".to_string())],
        rect: vec![("weird-prop".to_string(), Some(1.0))],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    assert_eq!(run(&s, "weird-prop", &log), "1px");
    assert!(log.borrow().contains(&"computed:weird-prop".to_string()));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The scenario matrix against the independent reference.
    let scenarios = vec![
        Scen {
            computed: vec![],
            rect: vec![],
        },
        Scen {
            computed: vec![("height".to_string(), "auto".to_string())],
            rect: vec![("height".to_string(), Some(12.5))],
        },
        Scen {
            computed: vec![("height".to_string(), "auto".to_string())],
            rect: vec![],
        },
        Scen {
            computed: vec![("height".to_string(), "13px".to_string())],
            rect: vec![("height".to_string(), Some(99.0))],
        },
        Scen {
            computed: vec![("top".to_string(), "auto".to_string())],
            rect: vec![("top".to_string(), Some(0.0))],
        },
    ];
    for (i, s) in scenarios.iter().enumerate() {
        for prop in ["height", "width", "top", "weird-prop"] {
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(s, prop, &log);
            assert_eq!(got, reference(s, prop), "scenario {i} prop={prop}: {s:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical string each time.
    let s = Scen {
        computed: vec![("height".to_string(), "auto".to_string())],
        rect: vec![("height".to_string(), Some(12.5))],
    };
    let want = reference(&s, "height");
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        assert_eq!(run(&s, "height", &log), want, "i={i}");
    }
}

#[test]
fn security_px_suffix_verbatim_literal() {
    // The "px" SUFFIX is the port's VERBATIM literal; the handles
    // are OPAQUE (a u64::MAX prop name travels verbatim through the
    // seams — the props are strings here, so the pin is the seam
    // identity).
    let s = Scen {
        computed: vec![("auto".to_string(), "auto".to_string())],
        rect: vec![("auto".to_string(), Some(f64::from(u32::MAX)))],
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, "auto", &log);
    assert!(got.ends_with("px"), "got={got}");
    assert!(log.borrow().iter().any(|e| e == "computed:auto"));
    assert!(log.borrow().iter().any(|e| e == "rect:auto"));
}
