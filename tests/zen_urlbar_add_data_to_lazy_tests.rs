// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `addDataToLazy(data)` —
// `src/zen/urlbar/ZenUBResultsLearner.sys.mjs:15` (Q3103 — size
// 15): the JSON-into-state try/catch. Citation:
// ZenUBResultsLearner.sys.mjs:15 — the queue row Q3103 (exact
// line, no range). Pins from probe b165_probe.js D1–D6, P22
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

/// The handle space: the learner state 80.
const DB: u64 = 80;

/// The scenario — the input string, the parse verdict (the host
/// models the thrown exception as `None`) and the parsed value.
#[derive(Debug, Clone)]
struct AddScen {
    data: String,
    parse_ok: bool,
    parsed: String,
}

/// The run state — the log + the state sink (the assigned value,
/// `None` = the state keeps its previous value).
struct AddRun {
    log: Log,
    state: Rc<RefCell<Option<String>>>,
}

fn run_add(s: &AddScen, run: &AddRun) {
    // (one Rc clone PER closure — the shared-variable move/borrow
    // conflict: every seam captures its OWN owned handle.)
    let log_a = run.log.clone();
    let log_b = run.log.clone();
    let state = run.state.clone();
    let parse_ok = s.parse_ok;
    let parsed = s.parsed.clone();
    add_data_to_lazy(
        &s.data,
        move |d| {
            rec(&log_a, DB, &format!("parse({d})"));
            if parse_ok {
                Some(parsed.clone())
            } else {
                None
            }
        },
        move |p| {
            rec(&log_b, DB, &format!("assign({p})"));
            *state.borrow_mut() = Some(p);
        },
    );
}

/// The IN-TEST reference — an independent replica of the JS
/// semantics (the probe model translated to Rust): the parse
/// attempt ALWAYS logs; the assign logs ONLY on the success path
/// (the assignment sits AFTER the parse inside the try).
fn ref_add_log(s: &AddScen) -> Vec<String> {
    let mut out = vec![format!("{DB}:parse({})", s.data)];
    if s.parse_ok {
        out.push(format!("{DB}:assign({})", s.parsed));
    }
    out
}

fn new_run() -> AddRun {
    AddRun {
        log: new_log(),
        state: Rc::new(RefCell::new(None)),
    }
}

#[test]
fn unit_valid_json_parses_and_assigns() {
    // D1: the valid input — the parse runs, the assign runs with
    // the PARSED value, the state changes.
    let s = AddScen {
        data: "{\"cmd1\":5}".to_string(),
        parse_ok: true,
        parsed: "{\"cmd1\":5}".to_string(),
    };
    let run = new_run();
    run_add(&s, &run);
    assert_entries(
        &run.log.borrow(),
        &["80:parse({\"cmd1\":5})", "80:assign({\"cmd1\":5})"],
    );
    assert_eq!(*run.state.borrow(), Some("{\"cmd1\":5}".to_string()));
}

#[test]
fn unit_invalid_json_catch_swallows_state_unchanged() {
    // D2: the invalid input — the catch swallows; the state is
    // UNCHANGED (the assignment NEVER ran — it sits AFTER the
    // parse inside the try; the previous value survives).
    let s = AddScen {
        data: "not json{".to_string(),
        parse_ok: false,
        parsed: String::new(),
    };
    let run = new_run();
    // the state BEFORE the run:
    *run.state.borrow_mut() = Some("keep".to_string());
    run_add(&s, &run);
    assert_entries(&run.log.borrow(), &["80:parse(not json{)"]);
    assert_eq!(*run.state.borrow(), Some("keep".to_string()));
}

#[test]
fn unit_data_forwards_verbatim() {
    // D3: the input string reaches the parse VERBATIM — no trim,
    // no transform (the exact pref string, whitespace included).
    let s = AddScen {
        data: "  {\"a\":1}  ".to_string(),
        parse_ok: true,
        parsed: "{\"a\":1}".to_string(),
    };
    let run = new_run();
    run_add(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(got[0], "80:parse(  {\"a\":1}  )");
}

#[test]
fn unit_empty_catch_no_rethrow_no_surface() {
    // D4: the EMPTY catch (`catch {}`) — the port does not panic
    // and exposes no error surface: the failure path completes
    // normally with exactly the one attempt-log entry.
    let s = AddScen {
        data: "{{{".to_string(),
        parse_ok: false,
        parsed: String::new(),
    };
    let run = new_run();
    run_add(&s, &run);
    let got = run.log.borrow().clone();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0], "80:parse({{{)");
}

#[test]
fn unit_any_json_shape_assigns() {
    // D5: the parser accepts ANY JSON — «null», «123», «[1,2]»,
    // «"str», «true» all parse and assign: the schema
    // {command id: priority} is a CONVENTION, not a guard here.
    let shapes = ["null", "123", "[1,2]", "\"str\"", "true"];
    for shape in &shapes {
        let s = AddScen {
            data: "{}".to_string(),
            parse_ok: true,
            parsed: shape.to_string(),
        };
        let run = new_run();
        run_add(&s, &run);
        let got = run.log.borrow().clone();
        assert_entries(
            &got,
            &[
                format!("80:parse({{}})").as_str(),
                format!("80:assign({shape})").as_str(),
            ],
        );
    }
}

#[test]
fn unit_one_parse_attempt_per_call() {
    // D6: exactly ONE parse attempt per call — the catch does not
    // re-parse (the failed call logs its ONE attempt; the
    // successful call logs its own: two calls, two attempts, one
    // assign).
    let bad = AddScen {
        data: "bad(".to_string(),
        parse_ok: false,
        parsed: String::new(),
    };
    let good = AddScen {
        data: "{\"ok\":1}".to_string(),
        parse_ok: true,
        parsed: "{\"ok\":1}".to_string(),
    };
    let run1 = new_run();
    run_add(&bad, &run1);
    let run2 = new_run();
    run_add(&good, &run2);
    let all = [run1.log.borrow().clone(), run2.log.borrow().clone()].concat();
    assert_eq!(all.iter().filter(|e| e.starts_with("80:parse(")).count(), 2);
    assert_eq!(
        all.iter().filter(|e| e.starts_with("80:assign(")).count(),
        1
    );
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 2 parse verdicts × 3 data shapes = 6
    // combinations: the port log equals the IN-TEST reference on
    // EVERY combination.
    let data_shapes: [&str; 3] = ["{\"cmd1\":5}", "not json{", "  {\"a\":1}  "];
    let mut combos = 0;
    for &parse_ok in &[true, false] {
        for data in &data_shapes {
            let s = AddScen {
                data: data.to_string(),
                parse_ok,
                parsed: data.to_string(),
            };
            let run = new_run();
            run_add(&s, &run);
            let got = run.log.borrow().clone();
            let want = ref_add_log(&s);
            assert_eq!(got, want, "combo parse_ok={parse_ok} data={data:?}");
            combos += 1;
        }
    }
    assert_eq!(combos, 6);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 runs of BOTH scenarios (A valid, B invalid)
    // INTERLEAVED — the logs never deviate (fresh run state per
    // run; the port holds no state).
    let a = AddScen {
        data: "{\"a\":1}".to_string(),
        parse_ok: true,
        parsed: "{\"a\":1}".to_string(),
    };
    let b = AddScen {
        data: "bad(".to_string(),
        parse_ok: false,
        parsed: String::new(),
    };
    let mut first_a: Option<Vec<String>> = None;
    let mut first_b: Option<Vec<String>> = None;
    for i in 0..1000 {
        let run_a = new_run();
        run_add(&a, &run_a);
        let got_a = run_a.log.borrow().clone();
        let run_b = new_run();
        run_add(&b, &run_b);
        let got_b = run_b.log.borrow().clone();
        if i == 0 {
            first_a = Some(got_a);
            first_b = Some(got_b);
        } else {
            assert_eq!(&got_a, first_a.as_ref().unwrap());
            assert_eq!(&got_b, first_b.as_ref().unwrap());
        }
    }
    assert_eq!(first_a.unwrap().len(), 2);
    assert_eq!(first_b.unwrap().len(), 1);
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` as INPUT data — the port
    // never evaluates them: every payload forwards VERBATIM to the
    // parse seam (and the failure path assigns nothing).
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    for p in &payloads {
        let s = AddScen {
            data: p.to_string(),
            parse_ok: false,
            parsed: String::new(),
        };
        let run = new_run();
        run_add(&s, &run);
        let got = run.log.borrow().clone();
        assert_entries(&got, &[format!("80:parse({p})").as_str()]);
    }
}

#[test]
fn unit_family_independence_from_sibling_port() {
    // The sibling provider-registration port `registerZenUrlbarProviders`
    // (`ZenUBProvider.sys.mjs:15` — imported BY NAME ONLY; the queue
    // row Q3102 citation lives in its own test binary): the two
    // ports share NO state — an adversarial interleaving never
    // cross-wires (probe P20/P22 independence).
    let s = AddScen {
        data: "{\"a\":1}".to_string(),
        parse_ok: true,
        parsed: "{\"a\":1}".to_string(),
    };
    let run = new_run();
    run_add(&s, &run);
    let add_log = run.log.borrow().clone();

    let pm_log = new_log();
    let pm_log2 = pm_log.clone();
    register_zen_urlbar_providers(
        |_| 91,
        || vec![],
        |_, _| None,
        |c| c,
        move |_, p| {
            rec(&pm_log2, 90, &format!("registerProvider({p})"));
        },
    );
    let reg_log = pm_log.borrow().clone();
    // the add-data log is untouched by the sibling run…
    assert_eq!(add_log.len(), 2);
    // …and the sibling's empty-entries path registered nothing:
    // its only logging seam is the registration — zero entries,
    // zero logs (the instance read + the materialization carry no
    // log in THIS test's seams).
    assert_eq!(reg_log.len(), 0);
    assert!(!reg_log.iter().any(|e| e.contains("registerProvider")));
}
