// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeTheme(theme)` —
// `src/zen/share/ZenShareManager.mjs:274` (Q2317 — size 12 —
// PRIVATE): the type guard (theme?.type !== «gradient» → null) +
// the Array.isArray guard + the map(serializeGradientColor) →
// filter(Boolean) chain + the empty guard. Citation:
// ZenShareManager.mjs:274 — the queue row Q2317 (own line, exact,
// no range). Pins from probe b233_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::share::{serialize_theme, GradientColorPosition, SerializedTheme};
use std::cell::RefCell;

fn color(handle: u64) -> rewritten_rust::zen::share::SerializedGradientColor {
    rewritten_rust::zen::share::SerializedGradientColor {
        c: [handle as f64, 2.0, 3.0],
        kind: String::new(),
        is_custom: None,
        is_primary: None,
        algorithm: None,
        lightness: None,
        position: Some(GradientColorPosition {
            x: handle as f64,
            y: 1.0,
        }),
    }
}

fn run_st_theme(
    order: &RefCell<Vec<String>>,
    theme_type: Option<String>,
    colors: Option<Vec<u64>>,
    null_flags: Vec<bool>,
) -> Option<SerializedTheme> {
    let nulls = RefCell::new(null_flags);
    let pos = RefCell::new(0usize);
    serialize_theme(theme_type, colors, |handle| {
        order.borrow_mut().push(format!("serColor:{handle}"));
        let p = *pos.borrow();
        let is_null = nulls.borrow().get(p).copied().unwrap_or(false);
        pos.replace(p + 1);
        if is_null {
            return None;
        }
        Some(color(handle))
    })
}

fn reference_st_theme(
    order: &RefCell<Vec<String>>,
    theme_type: Option<String>,
    colors: Option<Vec<u64>>,
    null_flags: &[bool],
) -> Option<Vec<u64>> {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:274-285): the two guards + the
    // map/filter chain + the empty guard.
    if theme_type.as_deref() != Some("gradient") {
        return None;
    }
    let colors = match colors {
        Some(colors) => colors,
        None => return None, // the Array.isArray guard.
    };
    let mut kept = Vec::new();
    for (i, c) in colors.iter().enumerate() {
        order.borrow_mut().push(format!("serColor:{c}"));
        if null_flags.get(i).copied().unwrap_or(false) {
            continue;
        }
        kept.push(*c);
    }
    if kept.is_empty() {
        return None;
    }
    Some(kept)
}

#[test]
fn unit_reference_delegation() {
    // The port answers equal the independent reference (the full
    // path + the guard corner).
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    let port = run_st_theme(
        &port_order,
        Some("gradient".to_string()),
        Some(vec![1, 2]),
        vec![],
    );
    let reference = reference_st_theme(
        &ref_order,
        Some("gradient".to_string()),
        Some(vec![1, 2]),
        &[],
    );
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
    let port_handles: Option<Vec<u64>> = port
        .as_ref()
        .map(|t| t.gradient_colors.iter().map(|c| c.c[0] as u64).collect());
    assert_eq!(port_handles, reference);
    let guard = run_st_theme(
        &RefCell::new(Vec::new()),
        Some("solid".to_string()),
        Some(vec![1]),
        vec![],
    );
    assert!(guard.is_none());
}

#[test]
fn order_exact_sequence() {
    // ONE leg per color in input order (the map chain; the probe
    // P5 kept-legs witness).
    let order = RefCell::new(Vec::new());
    run_st_theme(
        &order,
        Some("gradient".to_string()),
        Some(vec![10, 20, 30]),
        vec![],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "serColor:10".to_string(),
            "serColor:20".to_string(),
            "serColor:30".to_string(),
        ]
    );
}

#[test]
fn type_guard_shapes() {
    // The type guard: None (theme null → the JS undefined) and
    // Some(«solid») → None with ZERO legs (the probe P5 no-theme/
    // wrong-type witnesses).
    let none_type = RefCell::new(Vec::new());
    assert!(run_st_theme(&none_type, None, Some(vec![1]), vec![]).is_none());
    assert_eq!(none_type.borrow().len(), 0);
    let wrong = RefCell::new(Vec::new());
    assert!(run_st_theme(&wrong, Some("solid".to_string()), Some(vec![1]), vec![]).is_none());
    assert_eq!(wrong.borrow().len(), 0);
}

#[test]
fn array_guard_shape() {
    // The Array.isArray guard (the host maps a non-array to None)
    // → None with ZERO legs (the guard precedes the map).
    let order = RefCell::new(Vec::new());
    assert!(run_st_theme(&order, Some("gradient".to_string()), None, vec![]).is_none());
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn empty_colors_guard() {
    // The empty array: the guard passes, the map runs ZERO times,
    // the empty filter → None (the probe P5 empty-colors witness).
    let order = RefCell::new(Vec::new());
    assert!(run_st_theme(&order, Some("gradient".to_string()), Some(vec![]), vec![]).is_none());
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn filter_boolean_discard() {
    // The seam None answers DROP (the filter(Boolean) leg): 3
    // colors with the middle None → 2 kept → Some; all None → 0
    // kept → None (the probe P5 all-filtered witness).
    let kept = run_st_theme(
        &RefCell::new(Vec::new()),
        Some("gradient".to_string()),
        Some(vec![1, 2, 3]),
        vec![false, true, false],
    );
    assert_eq!(kept.as_ref().map(|t| t.gradient_colors.len()), Some(2));
    let all_none = run_st_theme(
        &RefCell::new(Vec::new()),
        Some("gradient".to_string()),
        Some(vec![1, 3]),
        vec![true, true],
    );
    assert!(all_none.is_none());
}

#[test]
fn verbatim_kind_pin() {
    // The VERBATIM «gradient» type literal (the port-side data
    // contract — the JS `type: "gradient"` key).
    let out = run_st_theme(
        &RefCell::new(Vec::new()),
        Some("gradient".to_string()),
        Some(vec![7]),
        vec![],
    );
    assert_eq!(out.map(|t| t.kind), Some("gradient"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guards + the chain stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let out = run_st_theme(
            &order,
            Some("gradient".to_string()),
            Some(vec![i]),
            vec![false],
        );
        assert!(out.is_some(), "iteration {i}");
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        assert!(
            run_st_theme(&guard, Some("gradient".to_string()), Some(vec![]), vec![]).is_none(),
            "iteration {i}"
        );
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + MANY colors flow through the chain (the
    // port carries everything — no truncation).
    let colors: Vec<u64> = (0..1000).map(|i| i as u64).collect();
    let mut big = colors.clone();
    big.push(u64::MAX);
    let order = RefCell::new(Vec::new());
    let out = run_st_theme(
        &order,
        Some("gradient".to_string()),
        Some(big),
        vec![false; 1001],
    );
    assert_eq!(out.as_ref().map(|t| t.gradient_colors.len()), Some(1001));
    assert_eq!(
        order.borrow().last().map(String::as_str),
        Some(format!("serColor:{}", u64::MAX).as_str())
    );
}
