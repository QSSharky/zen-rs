// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `getElementById(id)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:538` (Q0641 — size 3):
// the content-root element lookup (the `this.content.root` chain
// as the injected seam). Citation: ZenZapDissolve.sys.mjs:538 —
// the queue row Q0641 (exact line, no range). Pins from probe
// b169_probe.js E1–E5, P-E (Node v24 host-language
// reimplementation; NOT original-code runs). FAMILY: the IDENTICAL-
// SHAPE sibling is queue row Q0578 (its own test binary); siblings
// here are referenced BY NAME ONLY — the B169 audit lesson: a
// foreign file:line in a comment creates a competing FIRST
// citation edge that can hijack a colliding-name row's attribution.
use rewritten_rust::zen::boosts::zap_dissolve::get_element_by_id;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The IN-TEST reference — the lookup as an explicit chain closure
/// over the id; distinct code path from the unit (the
/// `is_moving_tab` test template precedent). The body has NO
/// id-dependent branch — the reference mirrors that by answering
/// straight through.
fn ref_lookup(id: &str, answer: Option<u64>) -> Option<u64> {
    let root_get = |_: &str| answer;
    root_get(id)
}

/// Run the port with a logging seam over the given answer.
fn run_lookup(id: &str, answer: Option<u64>, log: &Log) -> Option<u64> {
    let l = log.clone();
    get_element_by_id(id, move |received| {
        rec(&l, &format!("root:getElementById({received})"));
        answer
    })
}

#[test]
fn unit_id_forwarded_verbatim() {
    // E1: the id reaches the root seam EXACTLY as passed — the
    // empty string, a numeric-like string and a long dissolve id
    // all forward untouched (the port adds no transformation).
    let log = new_log();
    run_lookup("", Some(41), &log);
    run_lookup("538", Some(41), &log);
    run_lookup("zen-boosts-dissolve-target", Some(41), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "root:getElementById()".to_string(),
            "root:getElementById(538)".to_string(),
            "root:getElementById(zen-boosts-dissolve-target)".to_string(),
        ]
    );
}

#[test]
fn unit_present_answer_wins() {
    // E2: the PRESENT answer (Some) wins VERBATIM — 41, the falsy
    // but present 0 and the u64 extreme all pass through (there
    // is NO `??` in the body — the pin stays differential).
    let log = new_log();
    assert_eq!(run_lookup("x", Some(41), &log), Some(41));
    assert_eq!(run_lookup("x", Some(0), &log), Some(0));
    assert_eq!(run_lookup("x", Some(u64::MAX), &log), Some(u64::MAX));
}

#[test]
fn unit_absent_answer_never_fabricated() {
    // E3: the ABSENT element (None — JS null) returns VERBATIM —
    // the port NEVER fabricates an element handle in its place.
    let log = new_log();
    assert_eq!(run_lookup("x", None, &log), None);
    assert_eq!(log.borrow().len(), 1, "the absent path still hops once");
}

#[test]
fn unit_seam_called_exactly_once() {
    // E4: ONE port call → EXACTLY ONE seam hop (no retry, no
    // cache — the lookup re-runs every time).
    let log = new_log();
    run_lookup("x", Some(41), &log);
    run_lookup("y", None, &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 3 ids × 2 answers = 6 combinations: the port
    // equals the IN-TEST reference on EVERY cell.
    let ids: [&str; 3] = ["", "538", "zen-boosts-dissolve-target"];
    let answers: [Option<u64>; 2] = [Some(41), None];
    let mut combos = 0;
    for id in &ids {
        for &answer in &answers {
            let log = new_log();
            let got = run_lookup(id, answer, &log);
            assert_eq!(got, ref_lookup(id, answer), "id={id:?} answer={answer:?}");
            combos += 1;
        }
    }
    assert_eq!(combos, 6);
}

#[test]
fn unit_purity_x1000() {
    // P-E: 1000 interleaved runs (present / absent) — the results
    // never deviate (the port holds no state).
    for i in 0..1000 {
        let log_a = new_log();
        assert_eq!(run_lookup("zap", Some(7), &log_a), Some(7));
        assert_eq!(log_a.borrow().len(), 1);
        let log_b = new_log();
        assert_eq!(run_lookup("zap", None, &log_b), None);
        let _ = i;
    }
}

#[test]
fn unit_security_inert_payloads() {
    // Inert payloads labeled: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` — as the ID: the port
    // never inspects it; the payload string forwards VERBATIM to
    // the root seam (the seam world is the caller's own string —
    // no DOM injection surface is added by the port).
    let payloads: [&str; 3] = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ];
    for p in &payloads {
        let log = new_log();
        assert_eq!(run_lookup(p, Some(41), &log), Some(41));
        assert!(log.borrow().contains(&format!("root:getElementById({p})")));
    }
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The IDENTICAL-SHAPE sibling `getElementById` (Q0578 in its
    // own binary) plus `killOtherEditorInstances` (Q0455) and
    // `areTabsOnRightSide` (Q0573): the units share NO state — an
    // adversarial interleaving never cross-wires (probe E5 shape).
    // (Sibling rows referenced BY NAME ONLY — the B169 audit
    // lesson: foreign file:line comments are competing FIRST
    // citation edges.)
    let log = new_log();
    let (l1, l2) = (log.clone(), log.clone());
    let sibling_hit =
        rewritten_rust::zen::boosts::selector_ops::get_element_by_id("sel", move |id| {
            rec(&l1, id);
            Some(11)
        });
    let own_hit = get_element_by_id("zap", move |id| {
        rec(&l2, id);
        Some(22)
    });
    // the pair answers from their OWN roots independently…
    assert_eq!((sibling_hit, own_hit), (Some(11), Some(22)));
    assert_eq!(
        log.borrow().clone(),
        vec!["sel".to_string(), "zap".to_string()]
    );
    // …the pref sibling fires its constant key hop.
    let l3 = log.clone();
    rewritten_rust::zen::boosts::manager_ops::are_tabs_on_right_side(move |key| {
        rec(&l3, key);
        true
    });
    assert!(log
        .borrow()
        .contains(&"zen.tabs.vertical.right-side".to_string()));
}
