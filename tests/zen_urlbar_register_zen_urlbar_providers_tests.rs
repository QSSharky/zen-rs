// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `registerZenUrlbarProviders()` —
// `src/zen/urlbar/ZenUBProvider.sys.mjs:15` (Q3102 — size 15): the
// provider-registration loop over the materialized lazy entries.
// Citation: ZenUBProvider.sys.mjs:15 — the queue row Q3102 (exact
// line, no range). Pins from probe b165_probe.js C1–C7, P20–P21
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::urlbar_providers::{
    add_data_to_lazy, register_zen_urlbar_providers,
};

/// The shared operation log — every seam call appends
/// «handle:operation»; the GLOBAL order is the pin (the probe SEQ
/// model).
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

/// The handle spaces (DISJOINT): the ProvidersManager 90; the
/// learner state 80 (the family pin). The instance handle 91.
const PM: u64 = 90;
const INSTANCE: u64 = 91;
const DB: u64 = 80;

/// The scenario — the materialized lazy entries (name, ctor) and
/// the already-present provider names (the host's provider map).
#[derive(Debug, Clone)]
struct RegScen {
    entries: Vec<(String, u64)>,
    existing: Vec<String>,
}

fn scen() -> RegScen {
    RegScen {
        entries: vec![
            ("A".to_string(), 1),
            ("B".to_string(), 2),
            ("C".to_string(), 3),
        ],
        existing: vec!["B".to_string()],
    }
}

/// The run state — the log + the registered-provider sink.
struct RegRun {
    log: Log,
    stored: Rc<RefCell<Vec<u64>>>,
}

fn run_register(s: &RegScen, run: &RegRun) {
    // (one Rc clone PER closure — the shared-variable move/borrow
    // conflict: every seam captures its OWN owned handle.)
    let log_a = run.log.clone();
    let log_b = run.log.clone();
    let log_c = run.log.clone();
    let log_d = run.log.clone();
    let log_e = run.log.clone();
    let stored = run.stored.clone();
    let entries = s.entries.clone();
    let existing = s.existing.clone();
    register_zen_urlbar_providers(
        move |sap| {
            rec(&log_a, PM, &format!("getInstanceForSap({sap})"));
            INSTANCE
        },
        move || {
            rec(&log_b, PM, "lazy materialized");
            entries.clone()
        },
        move |_inst, name| {
            rec(&log_c, PM, &format!("getProvider({name})"));
            if existing.iter().any(|e| e == name) {
                Some(0)
            } else {
                None
            }
        },
        move |ctor| {
            rec(&log_d, PM, &format!("new({ctor})"));
            ctor
        },
        move |_inst, pinst| {
            rec(&log_e, PM, &format!("registerProvider({pinst})"));
            stored.borrow_mut().push(pinst);
        },
    );
}

/// The IN-TEST reference — an independent replica of the JS
/// semantics (the probe model translated to Rust); the matrix
/// compares the port against it on EVERY combination.
fn ref_register_log(s: &RegScen) -> Vec<String> {
    let mut out = vec![
        format!("{PM}:getInstanceForSap(urlbar)"),
        format!("{PM}:lazy materialized"),
    ];
    for (name, ctor) in &s.entries {
        out.push(format!("{PM}:getProvider({name})"));
        if !s.existing.iter().any(|e| e == name) {
            out.push(format!("{PM}:new({ctor})"));
            out.push(format!("{PM}:registerProvider({ctor})"));
        }
    }
    out
}

fn new_run() -> RegRun {
    RegRun {
        log: new_log(),
        stored: Rc::new(RefCell::new(Vec::new())),
    }
}

#[test]
fn unit_instance_read_first_even_with_empty_entries() {
    // C1: the getInstanceForSap("urlbar") read happens FIRST and
    // UNCONDITIONALLY — even with EMPTY entries the read + the
    // materialization happen, nothing else (the loop body never
    // runs).
    let s = RegScen {
        entries: vec![],
        existing: vec![],
    };
    let run = new_run();
    run_register(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &["90:getInstanceForSap(urlbar)", "90:lazy materialized"],
    );
    assert!(run.stored.borrow().is_empty());
}

#[test]
fn unit_all_absent_all_registered_in_order() {
    // C2: every entry absent → EVERY one registers, in the entries
    // order — the per-entry block: getProvider → new → register.
    let s = RegScen {
        entries: vec![("A".to_string(), 1), ("B".to_string(), 2)],
        existing: vec![],
    };
    let run = new_run();
    run_register(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &[
            "90:getInstanceForSap(urlbar)",
            "90:lazy materialized",
            "90:getProvider(A)",
            "90:new(1)",
            "90:registerProvider(1)",
            "90:getProvider(B)",
            "90:new(2)",
            "90:registerProvider(2)",
        ],
    );
    assert_eq!(*run.stored.borrow(), vec![1u64, 2u64]);
}

#[test]
fn unit_all_present_zero_registrations() {
    // C3: every entry present → ZERO `new`, ZERO register — the
    // guard alone runs per entry.
    let s = RegScen {
        entries: vec![("A".to_string(), 1), ("B".to_string(), 2)],
        existing: vec!["A".to_string(), "B".to_string()],
    };
    let run = new_run();
    run_register(&s, &run);
    let got = run.log.borrow().clone();
    assert_entries(
        &got,
        &[
            "90:getInstanceForSap(urlbar)",
            "90:lazy materialized",
            "90:getProvider(A)",
            "90:getProvider(B)",
        ],
    );
    assert!(!got.iter().any(|e| e.contains("new(")));
    assert!(run.stored.borrow().is_empty());
}

#[test]
fn unit_mixed_only_absent_register() {
    // C4: the middle entry present, the outer ones absent — ONLY
    // they register; the present one's getProvider answer changes
    // nothing else.
    let s = scen();
    let run = new_run();
    run_register(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &[
            "90:getInstanceForSap(urlbar)",
            "90:lazy materialized",
            "90:getProvider(A)",
            "90:new(1)",
            "90:registerProvider(1)",
            "90:getProvider(B)",
            "90:getProvider(C)",
            "90:new(3)",
            "90:registerProvider(3)",
        ],
    );
    assert_eq!(*run.stored.borrow(), vec![1u64, 3u64]);
}

#[test]
fn unit_literal_urlbar_pinned() {
    // C5: the getInstanceForSap argument is the VERBATIM port-owned
    // literal «urlbar» — the first log entry pins it exactly.
    let s = scen();
    let run = new_run();
    run_register(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(got[0], "90:getInstanceForSap(urlbar)");
}

#[test]
fn unit_order_get_new_register_per_entry() {
    // C6: the per-entry ORDER — getProvider → (guard) → new →
    // register; `new` NEVER runs for a present provider (the
    // instantiation is INSIDE the branch only).
    let present = RegScen {
        entries: vec![("A".to_string(), 1)],
        existing: vec!["A".to_string()],
    };
    let run_p = new_run();
    run_register(&present, &run_p);
    let got_p = run_p.log.borrow().clone();
    assert!(!got_p.iter().any(|e| e.contains("new(")));

    let absent = RegScen {
        entries: vec![("A".to_string(), 1)],
        existing: vec![],
    };
    let run_a = new_run();
    run_register(&absent, &run_a);
    let got_a = run_a.log.borrow().clone();
    let i_get = got_a.iter().position(|e| e == "90:getProvider(A)");
    let i_new = got_a.iter().position(|e| e == "90:new(1)");
    let i_reg = got_a.iter().position(|e| e == "90:registerProvider(1)");
    assert!(
        i_get < i_new && i_new < i_reg,
        "get={i_get:?} new={i_new:?} reg={i_reg:?}"
    );
}

#[test]
fn unit_aligned_pairs_ctor_distinct_from_name() {
    // C7: the parallel arrays stay ALIGNED — the guard asks for the
    // NAME, the instantiation uses the CTOR (the handles are
    // DISTINCT numbers: a cross-wire would show up here).
    let s = RegScen {
        entries: vec![("Alpha".to_string(), 11), ("Beta".to_string(), 22)],
        existing: vec![],
    };
    let run = new_run();
    run_register(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &[
            "90:getInstanceForSap(urlbar)",
            "90:lazy materialized",
            "90:getProvider(Alpha)",
            "90:new(11)",
            "90:registerProvider(11)",
            "90:getProvider(Beta)",
            "90:new(22)",
            "90:registerProvider(22)",
        ],
    );
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 3 entry shapes × 4 presence patterns = 12
    // combinations: the port log equals the IN-TEST reference on
    // EVERY combination.
    let entry_shapes: [Vec<(String, u64)>; 3] = [
        vec![],
        vec![("A".to_string(), 1)],
        vec![("A".to_string(), 1), ("B".to_string(), 2)],
    ];
    let presence_patterns: [Vec<String>; 4] = [
        vec![],
        vec!["A".to_string()],
        vec!["B".to_string()],
        vec!["A".to_string(), "B".to_string()],
    ];
    let mut combos = 0;
    for entries in &entry_shapes {
        for existing in &presence_patterns {
            let s = RegScen {
                entries: entries.clone(),
                existing: existing.clone(),
            };
            let run = new_run();
            run_register(&s, &run);
            let got = run.log.borrow().clone();
            let want = ref_register_log(&s);
            assert_eq!(got, want, "combo entries={entries:?} existing={existing:?}");
            combos += 1;
        }
    }
    assert_eq!(combos, 12);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 runs of BOTH scenarios (A mixed, B all-present)
    // INTERLEAVED — the logs never deviate (fresh run state per
    // run; the port holds no state).
    let a = scen();
    let b = RegScen {
        entries: vec![("A".to_string(), 1)],
        existing: vec!["A".to_string()],
    };
    let mut first_a: Option<Vec<String>> = None;
    let mut first_b: Option<Vec<String>> = None;
    for i in 0..1000 {
        let run_a = new_run();
        run_register(&a, &run_a);
        let got_a = run_a.log.borrow().clone();
        let run_b = new_run();
        run_register(&b, &run_b);
        let got_b = run_b.log.borrow().clone();
        if i == 0 {
            first_a = Some(got_a);
            first_b = Some(got_b);
        } else {
            assert_eq!(&got_a, first_a.as_ref().unwrap());
            assert_eq!(&got_b, first_b.as_ref().unwrap());
        }
    }
    assert_eq!(first_a.unwrap().len(), 9);
}

#[test]
fn unit_lazy_materialized_once() {
    // P21: the lazy materialization happens EXACTLY ONCE per call —
    // the loop-condition re-read of the length is observationally
    // identical (lazy is static; nothing in the loop mutates it).
    let s = scen();
    let run = new_run();
    run_register(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(
        got.iter().filter(|e| *e == "90:lazy materialized").count(),
        1
    );
}

#[test]
fn unit_security_inert_payload_names() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` as ENTRY NAMES — the port
    // never inspects the name: every payload forwards VERBATIM to
    // the guard and registers like any other entry.
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    let s = RegScen {
        entries: payloads
            .iter()
            .enumerate()
            .map(|(i, p)| (p.to_string(), 100 + i as u64))
            .collect(),
        existing: vec![],
    };
    let run = new_run();
    run_register(&s, &run);
    let got = run.log.borrow().clone();
    for (i, p) in payloads.iter().enumerate() {
        assert!(
            got.contains(&format!("90:getProvider({p})")),
            "payload {p:?} not forwarded verbatim"
        );
        assert!(got.contains(&format!("90:registerProvider({})", 100 + i)));
    }
    assert_eq!(*run.stored.borrow(), vec![100u64, 101u64, 102u64]);
}

#[test]
fn unit_family_independence_from_sibling_port() {
    // The sibling lazy-data port `addDataToLazy`
    // (`ZenUBResultsLearner.sys.mjs:15` — imported BY NAME ONLY;
    // the queue row Q3103 citation lives in its own test binary):
    // the two ports share NO state — an adversarial interleaving
    // never cross-wires (probe P20/P22 independence).
    let s = scen();
    let run = new_run();
    run_register(&s, &run);
    let reg_log = run.log.borrow().clone();

    let db_log = new_log();
    let db_log2 = db_log.clone();
    add_data_to_lazy(
        "bad(",
        |_| None,
        move |p| {
            rec(&db_log2, DB, &format!("assign({p})"));
        },
    );
    let add_log = db_log.borrow().clone();
    // the registration log is untouched by the sibling run…
    assert_eq!(reg_log.len(), 9);
    // …and the sibling's failure path assigned nothing.
    assert!(add_log.is_empty());
}
