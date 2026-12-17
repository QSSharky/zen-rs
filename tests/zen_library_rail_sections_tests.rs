// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #railSections()` —
// `src/zen/library/ZenLibrary.mjs:137` (Q1333 — size 6): the
// Object.values + filter(customizing || !hidden.has(id)) predicate.
// Citation: ZenLibrary.mjs:137 — the queue row Q1333 (own line,
// exact, no range). Pins from probe b197_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::rail_sections;
use std::cell::Cell;

/// A minimal section stand-in (the host yields the Object.values
/// slice — only the id is observed).
#[derive(Debug, PartialEq)]
struct Sec(&'static str);

/// The IN-TEST reference — an independent filter model with the
/// same || short-circuit shape.
fn ref_rail<'a>(
    sections: &'a [Sec],
    customizing: bool,
    hidden: &[&'static str],
    has_calls: &Cell<usize>,
) -> Vec<&'a Sec> {
    let mut out = Vec::new();
    for s in sections {
        let keep = if customizing {
            true
        } else {
            has_calls.set(has_calls.get() + 1);
            !hidden.contains(&s.0)
        };
        if keep {
            out.push(s);
        }
    }
    out
}

#[test]
fn unit_customizing_true_hidden_never_read() {
    // P2 witness: customizing=true → the || SHORT-CIRCUITS — the
    // hidden.has leg NEVER runs (counter 0); ALL sections pass.
    let has_calls = Cell::new(0);
    let sections = [Sec("s1"), Sec("h1"), Sec("s2")];
    let out = rail_sections(
        &sections,
        true,
        |s| s.0,
        |_| {
            has_calls.set(has_calls.get() + 1);
            true
        },
    );
    assert_eq!(out.len(), 3);
    assert_eq!(has_calls.get(), 0);
}

#[test]
fn unit_customizing_false_filters_hidden_ids() {
    // P2: customizing=false → hidden.has runs per section; the
    // hidden id is filtered OUT; order preserved.
    let has_calls = Cell::new(0);
    let sections = [Sec("s1"), Sec("h1"), Sec("s2")];
    let out = rail_sections(
        &sections,
        false,
        |s| s.0,
        |id| {
            has_calls.set(has_calls.get() + 1);
            id == "h1"
        },
    );
    assert_eq!(has_calls.get(), 3);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].0, "s1");
    assert_eq!(out[1].0, "s2");
}

#[test]
fn unit_hidden_getter_computed_before_filter() {
    // The Q1332 getter result is host-wired into hidden_contains —
    // the port never re-derives it; witnessed by the seam receiving
    // exactly the ids of the yielded slice, in order.
    let seen_ids = std::cell::RefCell::new(Vec::<String>::new());
    let sections = [Sec("a"), Sec("b")];
    rail_sections(
        &sections,
        false,
        |s| s.0,
        |id| {
            seen_ids.borrow_mut().push(id.to_string());
            false
        },
    );
    assert_eq!(*seen_ids.borrow(), vec!["a", "b"]);
}

#[test]
fn unit_empty_slice_no_seam_calls() {
    // An empty sections slice — neither seam runs (the filter has
    // nothing to visit).
    let has_calls = Cell::new(0);
    let out = rail_sections::<Sec>(
        &[],
        false,
        |s| s.0,
        |_| {
            has_calls.set(has_calls.get() + 1);
            false
        },
    );
    assert!(out.is_empty());
    assert_eq!(has_calls.get(), 0);
}

#[test]
fn unit_security_all_hidden_empty_result() {
    // Security/edge pin: every section hidden → the empty result
    // (no panic, no borrow issues).
    let sections = [Sec("h1"), Sec("h1"), Sec("h2")];
    let out = rail_sections(&sections, false, |s| s.0, |_| true);
    assert!(out.is_empty());
    // and with customizing=true the same slice passes fully.
    let out2 = rail_sections(&sections, true, |s| s.0, |_| true);
    assert_eq!(out2.len(), 3);
}

#[test]
fn family_pair_hidden_tabs_pipeline() {
    // Family pin (Q1332 — hiddenTabs): the hidden_contains seam
    // models `hidden.has(Section.id)` over the Q1332 Set result —
    // the pipeline shape: pref string → hidden_tabs() → contains.
    let pref = "h1,h2";
    let hidden = rewritten_rust::zen::library::hidden_tabs(|_n, _d| pref.to_string());
    let sections = [Sec("h1"), Sec("k1"), Sec("h2")];
    let out = rail_sections(
        &sections,
        false,
        |s| s.0,
        |id| hidden.contains(&id.to_string()),
    );
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].0, "k1");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (customizing, hidden-set) shape matches
    // the independent reference — stable answers, no drift.
    let sections = [Sec("s1"), Sec("h1"), Sec("s2"), Sec("h2")];
    for i in 0..1000 {
        let customizing = i % 2 == 0;
        let has_calls = Cell::new(0);
        let expect = ref_rail(&sections, customizing, &["h1", "h2"], &has_calls);
        let out = rail_sections(
            &sections,
            customizing,
            |s| s.0,
            |id| {
                has_calls.set(has_calls.get() + 1);
                id == "h1" || id == "h2"
            },
        );
        assert_eq!(out.len(), expect.len(), "case {i}");
        for (a, b) in out.iter().zip(expect.iter()) {
            assert_eq!(a, b, "case {i}");
        }
    }
}
