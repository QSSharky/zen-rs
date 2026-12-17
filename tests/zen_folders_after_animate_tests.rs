// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: the `afterAnimate` settle-callback
// — `src/zen/folders/ZenFolders.mjs:1975` (Q1188 — size 13) AND
// `src/zen/folders/ZenFolders.mjs:2035` (Q1190 — size 16): the
// TWO SITES (the animateUnloadAll / animateUnload loops) carry
// the SEMANTICALLY IDENTICAL body (the multi-line
// #calculateHeightShift call in Q1190 is FORMATTING ONLY — one
// port × two attribution rows, the B120 precedent) — AND the
// `afterMarginTop` settle-callback —
// `src/zen/folders/ZenFolders.mjs:1926` (Q1186 — size 3) AND
// `src/zen/folders/ZenFolders.mjs:2203` (Q1193 — size 3): the
// IDENTICAL one-statement body (the animateExpand / animateSelect
// sites). Pins from probe b162_probe.js C1–C10, P20–P22 (Node
// v24 host-language reimplementation; NOT original-code runs).
// Citations: ZenFolders.mjs:1926 — the queue row Q1186;
// ZenFolders.mjs:1975 — Q1188; ZenFolders.mjs:2035 — Q1190;
// ZenFolders.mjs:2203 — Q1193 (exact lines, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::folders_ops::{after_animate, after_margin_top};

/// The shared operation log — every seam call appends
/// «handle:operation»; the GLOBAL order is the pin (the probe
/// SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, handle: u64, op: &str) {
    log.borrow_mut().push(format!("{handle}:{op}"));
}

fn assert_entries(got: &[String], want: &[&str]) {
    assert_eq!(got.len(), want.len(), "length: got {got:?}");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert_eq!(g, w, "entry {i}");
    }
}

/// The scenario — all host-side state. The handle spaces are
/// DISJOINT (folder 1, groupStart 2, tabsContainer 3, items
/// 41–43, separator 77).
#[derive(Debug, Clone)]
struct AnimScen {
    folder: u64,
    group_start: u64,
    tabs_container: u64,
    items: Vec<u64>,
    has_active: Vec<u64>,
    bounds: Vec<(u64, f64)>,
    separator_of: Vec<(u64, Option<u64>)>,
}

fn scen() -> AnimScen {
    AnimScen {
        folder: 1,
        group_start: 2,
        tabs_container: 3,
        items: vec![41, 42],
        has_active: vec![],
        bounds: vec![(3, 24.0)],
        separator_of: vec![(3, None)],
    }
}

fn bounds_of(table: &[(u64, f64)], h: u64) -> f64 {
    table
        .iter()
        .find(|(k, _)| *k == h)
        .map(|(_, v)| *v)
        .expect("the host contract: the bounds are registered")
}

fn run_after_animate_into(s: &AnimScen, log: &Log) {
    after_animate(
        s.folder,
        s.group_start,
        s.tabs_container,
        &s.items,
        |el, attr| {
            rec(log, el, &format!("hasAttribute({attr})"));
            s.has_active.contains(&el)
        },
        |el, prop| rec(log, el, &format!("style.removeProperty({prop})")),
        |el| rec(log, el, "offsetHeight"),
        |el, k, v| rec(log, el, &format!("setAttribute({k},\"{v}\")")),
        |el| {
            rec(log, el, "boundsRead");
            bounds_of(&s.bounds, el)
        },
        |el| {
            s.separator_of
                .iter()
                .find(|(k, _)| *k == el)
                .and_then(|(_, v)| *v)
        },
        |el, val| rec(log, el, &format!("style.marginTop=\"{val}\"")),
    );
}

fn run_after_animate(s: &AnimScen) -> Vec<String> {
    let log = new_log();
    run_after_animate_into(s, &log);
    let got = log.borrow().clone();
    got
}

/// The IN-TEST reference — an independent replica of the JS
/// semantics (the probe model translated to Rust); the matrix
/// compares the port against it on EVERY combination.
fn ref_after_animate_log(s: &AnimScen) -> Vec<String> {
    let mut out = vec![format!("{}:hasAttribute(has-active)", s.folder)];
    if s.has_active.contains(&s.folder) {
        return out;
    }
    out.push(format!(
        "{}:style.removeProperty(margin-top)",
        s.group_start
    ));
    for &item in &s.items {
        out.push(format!("{item}:style.removeProperty(opacity)"));
        out.push(format!("{item}:style.removeProperty(height)"));
        out.push(format!("{item}:style.removeProperty(min-height)"));
    }
    out.push(format!("{}:offsetHeight", s.tabs_container));
    out.push(format!(
        "{}:setAttribute(hidden,\"true\")",
        s.tabs_container
    ));
    let mut height = bounds_of(&s.bounds, s.tabs_container);
    out.push(format!("{}:boundsRead", s.tabs_container));
    if let Some(sep) = s
        .separator_of
        .iter()
        .find(|(k, _)| *k == s.tabs_container)
        .and_then(|(_, v)| *v)
    {
        height -= bounds_of(&s.bounds, sep);
        out.push(format!("{sep}:boundsRead"));
    }
    out.push(format!(
        "{}:style.marginTop=\"{}px\"",
        s.group_start,
        -(height + 4.0)
    ));
    out
}

// ---------- afterMarginTop (Q1186 / Q1193) ----------

#[test]
fn unit_after_margin_top_single_empty_write() {
    // C1: the ONE statement — the overflowY RESET to «» (the
    // empty string, VERBATIM — not «clip», not null).
    let log = new_log();
    after_margin_top(3, |el, val| {
        rec(&log, el, &format!("style.overflowY=\"{val}\""))
    });
    assert_entries(&log.borrow(), &["3:style.overflowY=\"\""]);
}

#[test]
fn unit_after_margin_top_handle_passthrough() {
    // The container handle ARRIVES as an argument (the closure
    // capture resolves on the caller): the seam sees EXACTLY
    // handle 77 — no folder/container re-reads exist in the port.
    let log = new_log();
    after_margin_top(77, |el, val| {
        rec(&log, el, &format!("style.overflowY=\"{val}\""))
    });
    assert_entries(&log.borrow(), &["77:style.overflowY=\"\""]);
}

#[test]
fn unit_after_margin_top_single_entry_security() {
    // The SECURITY pin: the log is EXACTLY one entry — the
    // guard-free callback touches nothing else (no extra
    // reads/writes).
    let log = new_log();
    after_margin_top(3, |el, val| {
        rec(&log, el, &format!("style.overflowY=\"{val}\""))
    });
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_after_margin_top_two_site_identity() {
    // C9: Q1186 / Q1193 — the IDENTICAL body: two independent
    // runs (fresh handles) produce the SAME structure (the
    // handle prefix normalized away).
    let log_a = new_log();
    after_margin_top(3, |el, val| {
        rec(&log_a, el, &format!("style.overflowY=\"{val}\""))
    });
    let log_b = new_log();
    after_margin_top(99, |el, val| {
        rec(&log_b, el, &format!("style.overflowY=\"{val}\""))
    });
    let norm = |log: &Log| {
        log.borrow()
            .iter()
            .map(|e| e.split(':').nth(1).unwrap_or_default().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(norm(&log_a), norm(&log_b));
    assert_eq!(norm(&log_a), vec!["style.overflowY=\"\"".to_string()]);
}

#[test]
fn unit_after_margin_top_family_contrast_clip() {
    // The FAMILY pin: the RESET value is «» (the empty string) —
    // the animate_group_move sibling writes «clip» BEFORE the
    // animation; this callback RESTORES the author-time value.
    // The contrast literal is the pin.
    let log = new_log();
    after_margin_top(3, |el, val| {
        rec(&log, el, &format!("style.overflowY=\"{val}\""))
    });
    assert_eq!(log.borrow()[0], "3:style.overflowY=\"\"");
    assert_ne!(log.borrow()[0], "3:style.overflowY=\"clip\"");
}

#[test]
fn unit_after_margin_top_purity_x1000() {
    // Purity: 1000 identical runs — the log NEVER deviates.
    let mut first: Option<Vec<String>> = None;
    for _ in 0..1000 {
        let log = new_log();
        after_margin_top(3, |el, val| {
            rec(&log, el, &format!("style.overflowY=\"{val}\""))
        });
        let got = log.borrow().clone();
        match &first {
            None => first = Some(got),
            Some(want) => assert_eq!(&got, want),
        }
    }
    assert_eq!(first.unwrap(), vec!["3:style.overflowY=\"\"".to_string()]);
}

#[test]
fn unit_after_margin_top_repeated_calls_independent() {
    // Two sequential calls with DIFFERENT handles — the logs are
    // independent (no state carry-over; the second call sees its
    // own handle only).
    let log = new_log();
    after_margin_top(3, |el, val| {
        rec(&log, el, &format!("style.overflowY=\"{val}\""))
    });
    after_margin_top(99, |el, val| {
        rec(&log, el, &format!("style.overflowY=\"{val}\""))
    });
    assert_entries(
        &log.borrow(),
        &["3:style.overflowY=\"\"", "99:style.overflowY=\"\""],
    );
}

// ---------- afterAnimate (Q1188 / Q1190) ----------

#[test]
fn unit_after_animate_happy_full_sequence() {
    // C2: the FULL 12-entry sequence (guard passes; 2 items;
    // bounds 24; no separator): the guard read, the margin-top
    // removal, the cleanup ×3-per-item, the offsetHeight reflow,
    // the hidden setAttribute, the bounds read, the marginTop.
    let s = scen();
    let got = run_after_animate(&s);
    assert_entries(
        &got,
        &[
            "1:hasAttribute(has-active)",
            "2:style.removeProperty(margin-top)",
            "41:style.removeProperty(opacity)",
            "41:style.removeProperty(height)",
            "41:style.removeProperty(min-height)",
            "42:style.removeProperty(opacity)",
            "42:style.removeProperty(height)",
            "42:style.removeProperty(min-height)",
            "3:offsetHeight",
            "3:setAttribute(hidden,\"true\")",
            "3:boundsRead",
            "2:style.marginTop=\"-28px\"",
        ],
    );
}

#[test]
fn unit_after_animate_guard_absence_of_effects() {
    // C3: has-active present → ONLY the guard read; EVERY later
    // read/write is ABSENT (the guard effect is observable
    // through the log's single entry).
    let mut s = scen();
    s.has_active = vec![1];
    let got = run_after_animate(&s);
    assert_entries(&got, &["1:hasAttribute(has-active)"]);
}

#[test]
fn unit_after_animate_guard_first_ordering() {
    // C4: the guard runs BEFORE the margin-top removal — with
    // has-active set, NO removeProperty entry exists at all (a
    // pre-set margin-top would SURVIVE in the DOM; the log
    // proves the removal never fired).
    let mut s = scen();
    s.has_active = vec![1];
    let got = run_after_animate(&s);
    assert!(!got.iter().any(|e| e.contains("removeProperty")));
    assert_eq!(got.len(), 1);
}

#[test]
fn unit_after_animate_cleanup_verbatim_order() {
    // C5: per item the THREE removeProperty calls in the
    // VERBATIM order: «opacity», «height», «min-height» (the
    // style_cleanup sibling composed directly).
    let s = scen();
    let got = run_after_animate(&s);
    let item41: Vec<&str> = got
        .iter()
        .filter(|e| e.starts_with("41:"))
        .map(|e| e.as_str())
        .collect();
    assert_eq!(
        item41,
        [
            "41:style.removeProperty(opacity)",
            "41:style.removeProperty(height)",
            "41:style.removeProperty(min-height)",
        ]
    );
}

#[test]
fn unit_after_animate_formula_literals() {
    // C6: the marginTop literals — -(bounds + 4):
    // 0 → "-4px"; 12.5 → "-16.5px"; 24 → "-28px";
    // 100.25 → "-104.25px" (the JS number→string domain: the
    // values are exactly representable in BOTH languages).
    let cases: &[(f64, &str)] = &[
        (0.0, "-4px"),
        (12.5, "-16.5px"),
        (24.0, "-28px"),
        (100.25, "-104.25px"),
    ];
    for &(h, want) in cases {
        let mut s = scen();
        s.items = vec![];
        s.bounds = vec![(3, h)];
        let got = run_after_animate(&s);
        let last = got.last().expect("the log is non-empty");
        assert_eq!(last, &format!("2:style.marginTop=\"{want}\""));
    }
}

#[test]
fn unit_after_animate_separator_subtraction() {
    // C7: the separator presence — the container bounds MINUS
    // the separator bounds (24 − 6 = 18 → "-22px"); the
    // separator bounds read FOLLOWS the container's.
    let mut s = scen();
    s.items = vec![];
    s.bounds = vec![(3, 24.0), (77, 6.0)];
    s.separator_of = vec![(3, Some(77))];
    let got = run_after_animate(&s);
    assert_entries(
        &got,
        &[
            "1:hasAttribute(has-active)",
            "2:style.removeProperty(margin-top)",
            "3:offsetHeight",
            "3:setAttribute(hidden,\"true\")",
            "3:boundsRead",
            "77:boundsRead",
            "2:style.marginTop=\"-22px\"",
        ],
    );
}

#[test]
fn unit_after_animate_inverted_quirk_inert() {
    // C8: the EMPTY selection ALWAYS takes the full path — even
    // at bounds 0 the container bounds read HAPPENS and the
    // "-4px" margin-top is written (the sibling's inverted
    // selected-tabs quirk stays INERT: the empty list is never
    // non-empty).
    let mut s = scen();
    s.items = vec![];
    s.bounds = vec![(3, 0.0)];
    let got = run_after_animate(&s);
    assert!(got.contains(&"3:boundsRead".to_string()));
    assert_eq!(got.last().unwrap(), "2:style.marginTop=\"-4px\"");
}

#[test]
fn unit_after_animate_offset_height_exactly_once() {
    // P20: the bare offsetHeight READ fires EXACTLY once per
    // call (two calls → two reads) and the VALUE is DISCARDED
    // (no style write on the container derives from it).
    let mut s = scen();
    s.items = vec![];
    let log = new_log();
    run_after_animate_into(&s, &log);
    run_after_animate_into(&s, &log);
    let got = log.borrow().clone();
    assert_eq!(got.iter().filter(|e| *e == "3:offsetHeight").count(), 2);
    assert!(!got.iter().any(|e| e.starts_with("3:style.")));
}

#[test]
fn unit_after_animate_hidden_stringify() {
    // P21: the hidden setAttribute — the DOM stringifies the
    // boolean true → the value «true» (the
    // flush_collapsed_relayout quirk precedent; NOT «True», NOT
    // a boolean).
    let s = scen();
    let got = run_after_animate(&s);
    assert!(got.contains(&"3:setAttribute(hidden,\"true\")".to_string()));
}

#[test]
fn unit_after_animate_margin_top_before_cleanup() {
    // P22: the margin-top removal PRECEDES the cleanup (index 1
    // vs 2 in the happy sequence).
    let s = scen();
    let got = run_after_animate(&s);
    let idx_mt = got
        .iter()
        .position(|e| e == "2:style.removeProperty(margin-top)");
    let idx_op = got
        .iter()
        .position(|e| e == "41:style.removeProperty(opacity)");
    assert_eq!(idx_mt, Some(1));
    assert_eq!(idx_op, Some(2));
}

#[test]
fn unit_after_animate_empty_items_sequence() {
    // The items=[] edge — the cleanup contributes NOTHING; the
    // sequence is the 6-entry skeleton (guard, margin-top,
    // offsetHeight, setAttribute, boundsRead, marginTop).
    let mut s = scen();
    s.items = vec![];
    let got = run_after_animate(&s);
    assert_entries(
        &got,
        &[
            "1:hasAttribute(has-active)",
            "2:style.removeProperty(margin-top)",
            "3:offsetHeight",
            "3:setAttribute(hidden,\"true\")",
            "3:boundsRead",
            "2:style.marginTop=\"-28px\"",
        ],
    );
}

#[test]
fn unit_after_animate_sign_flip_edge() {
    // The formula edge (the DOM-unnatural but arithmetic-legal
    // input): container bounds 0, separator bounds 100.25 →
    // height = 0 − 100.25 = −100.25 → −(−100.25 + 4) = 96.25 →
    // the POSITIVE margin-top "96.25px" (the sign flip is the
    // pin).
    let mut s = scen();
    s.items = vec![];
    s.bounds = vec![(3, 0.0), (77, 100.25)];
    s.separator_of = vec![(3, Some(77))];
    let got = run_after_animate(&s);
    assert_eq!(got.last().unwrap(), "2:style.marginTop=\"96.25px\"");
}

#[test]
fn unit_after_animate_matrix_port_vs_reference() {
    // The MATRIX — 5 bounds × 5 separator bounds × 2 separator
    // shapes × 3 item lists × 2 guard states = 300 combinations:
    // the port log equals the IN-TEST reference on EVERY
    // combination (the formula literals pin the arithmetic
    // independently in the dedicated tests).
    let bounds_list: [f64; 5] = [0.0, 4.0, 12.5, 24.0, 100.25];
    let item_lists: [Vec<u64>; 3] = [vec![], vec![41], vec![41, 42, 43]];
    let mut combos = 0;
    for &cb in &bounds_list {
        for &sb in &bounds_list {
            for sep in [None, Some(77)] {
                for items in &item_lists {
                    for has_active in [vec![], vec![1]] {
                        let s = AnimScen {
                            folder: 1,
                            group_start: 2,
                            tabs_container: 3,
                            items: items.clone(),
                            has_active: has_active.clone(),
                            bounds: vec![(3, cb), (77, sb)],
                            separator_of: vec![(3, sep)],
                        };
                        let got = run_after_animate(&s);
                        let want = ref_after_animate_log(&s);
                        assert_eq!(
                            got,
                            want,
                            "combo bounds={cb} sep_bounds={sb} sep={sep:?} items={items:?} guard={}",
                            !has_active.is_empty()
                        );
                        combos += 1;
                    }
                }
            }
        }
    }
    assert_eq!(combos, 300);
}

#[test]
fn unit_after_animate_purity_x1000() {
    // Purity: 1000 identical runs of BOTH scenarios (A full, B
    // guarded) INTERLEAVED — the logs never carry state between
    // scenarios or runs.
    let a = scen();
    let mut b = scen();
    b.folder = 8;
    b.group_start = 9;
    b.tabs_container = 10;
    b.items = vec![11];
    b.has_active = vec![8];
    b.bounds = vec![(10, 24.0)];
    b.separator_of = vec![(10, None)];
    let mut first_a: Option<Vec<String>> = None;
    let mut first_b: Option<Vec<String>> = None;
    for i in 0..1000 {
        let got_a = run_after_animate(&a);
        let got_b = run_after_animate(&b);
        if i == 0 {
            first_a = Some(got_a);
            first_b = Some(got_b);
        } else {
            assert_eq!(&got_a, first_a.as_ref().unwrap());
            assert_eq!(&got_b, first_b.as_ref().unwrap());
        }
    }
    assert_eq!(first_a.unwrap().len(), 12);
    assert_eq!(
        first_b.unwrap(),
        vec!["8:hasAttribute(has-active)".to_string()]
    );
}

#[test]
fn unit_after_animate_two_site_identity() {
    // C10: Q1188 / Q1190 — the SEMANTICALLY IDENTICAL bodies
    // (the multi-line call is FORMATTING ONLY): two independent
    // runs with disjoint handle spaces produce the SAME
    // structure (the handle prefix normalized away).
    let s1 = scen();
    let mut s2 = scen();
    s2.folder = 8;
    s2.group_start = 9;
    s2.tabs_container = 10;
    s2.items = vec![11, 12];
    s2.bounds = vec![(10, 24.0)];
    s2.separator_of = vec![(10, None)];
    let g1 = run_after_animate(&s1);
    let g2 = run_after_animate(&s2);
    let norm = |v: &[String]| {
        v.iter()
            .map(|e| e.split(':').nth(1).unwrap_or_default().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(norm(&g1), norm(&g2));
    assert_eq!(norm(&g1).len(), 12);
}
