// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{has_zap_entries, ZapSelectorsFacts};

// Const-promoted arrays — the facts carriers ride 'static (the
// lifetime-clean house pattern for the slice fields).
const ZAP_EMPTY: [&str; 0] = [];
const ZAP_ONE: [&str; 1] = ["a"];
const ZAP_TWO: [&str; 2] = ["x", "y"];

fn seen_tag(sel: Option<&ZapSelectorsFacts>) -> String {
    match sel {
        Some(f) => f.zap_selectors.join(","),
        None => "none".to_string(),
    }
}

#[test]
fn unit_mode_zap_gate_returns_zap_any_true() {
    // Observed contract (:256/:258-260): the mode GATE "zap" — the
    // result is zapAny ALONE: a non-empty zapSelectors list
    // (`!!length` = true) wins regardless of the focus leg (probe
    // H1 pin).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_ONE,
    };
    let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let s1 = Rc::clone(&seen);
    let r = has_zap_entries(Some("zap"), Some(&f), move |sel| {
        s1.borrow_mut().push(seen_tag(sel));
        Vec::new()
    });
    assert!(r);
    assert_eq!(seen.borrow().join("|"), "a");
}

#[test]
fn unit_mode_zap_gate_false_on_empty_and_ignores_focus() {
    // Observed contract (:258-260 GATE): the mode "zap" with an
    // EMPTY zapSelectors list (`!!0` = false) — the result is false
    // EVEN THOUGH the focus leg returned a non-empty list: the GATE
    // selects the leg, the OTHER fact is IGNORED (no fallback —
    // probe H10 pin).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_EMPTY,
    };
    let r = has_zap_entries(Some("zap"), Some(&f), |_| vec!["s".to_string()]);
    assert!(!r);
}

#[test]
fn unit_mode_focus_gate_ignores_zap_any() {
    // Observed contract (:261-263 GATE): the mode "focus" — the
    // result is focusAny ALONE: a non-empty zapSelectors list does
    // NOT save an empty focus leg (probe H2 pin).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_ONE,
    };
    let r = has_zap_entries(Some("focus"), Some(&f), |_| Vec::new());
    assert!(!r);
}

#[test]
fn unit_mode_focus_gate_returns_focus_any() {
    // Observed contract (:261-263): the mode "focus" with a
    // NON-EMPTY focus leg — true even with an EMPTY zap list (probe
    // H9 pin — the JSDoc :252 «Focus entries only count when they
    // match on this page» rides the seam-side match).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_EMPTY,
    };
    let r = has_zap_entries(Some("focus"), Some(&f), |_| vec!["s".to_string()]);
    assert!(r);
}

#[test]
fn unit_none_mode_fallback_or() {
    // Observed contract (:264): the None mode (the caller :157
    // `message.data?.mode` — undefined) — the FALLBACK `zapAny ||
    // focusAny`: the empty zap + the non-empty focus = true (probe
    // H3 pin).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_EMPTY,
    };
    let r = has_zap_entries(None, Some(&f), |_| vec!["s".to_string()]);
    assert!(r);
}

#[test]
fn unit_other_mode_fallback_or_zap() {
    // Observed contract (:264): the mode "other" (NOT the strict
    // "zap"/"focus" strings) — the FALLBACK leg: the non-empty zap
    // + the empty focus = true (probe H4 pin — the strict compares).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_ONE,
    };
    let r = has_zap_entries(Some("other"), Some(&f), |_| Vec::new());
    assert!(r);
}

#[test]
fn unit_null_selectors_zap_false_seam_gets_none() {
    // Observed contract (:255-256): the awaited getZapSelectors()
    // returned NULL (the Q0669 falsy-guard leg) — the selectors
    // fact rides None: zapAny = false (`!!undefined`), and the seam
    // RECEIVES None (the Q0673 `?? refetch` leg lives seam-side —
    // probe H5 pin).
    let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let s1 = Rc::clone(&seen);
    let r = has_zap_entries(Some("zap"), None, move |sel| {
        s1.borrow_mut().push(seen_tag(sel));
        Vec::new()
    });
    assert!(!r);
    assert_eq!(seen.borrow().join("|"), "none");
}

#[test]
fn unit_null_selectors_focus_refetch_feeds_seam() {
    // Observed contract (:257 + Q0673 body): the null selectors
    // ride THROUGH to the seam — the seam-side refetch decides the
    // focus leg: the seam returned a non-empty list => focusAny =
    // true => the "focus" gate returns true (probe H6 pin — the
    // re-fetch is NOT the port's business).
    let r = has_zap_entries(Some("focus"), None, |_| vec!["s".to_string()]);
    assert!(r);
}

#[test]
fn unit_selectors_ride_verbatim_to_seam() {
    // Observed contract (:257): the selectors object rides VERBATIM
    // into the seam — the received fact EQUALS the input fact
    // (the carrier derives PartialEq — probe H7 pin).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_TWO,
    };
    let seen: Rc<RefCell<Option<Vec<String>>>> = Rc::new(RefCell::new(None));
    let s1 = Rc::clone(&seen);
    has_zap_entries(Some("zap"), Some(&f), move |sel| {
        *s1.borrow_mut() = sel.map(|x| x.zap_selectors.iter().map(|s| s.to_string()).collect());
        Vec::new()
    });
    assert_eq!(
        seen.borrow().as_deref(),
        Some(&vec!["x".to_string(), "y".to_string()][..])
    );
}

#[test]
fn unit_seam_called_exactly_once() {
    // Order/quantity pin: the matching seam fires EXACTLY ONCE per
    // call (the :257 await — no re-fetch inside the PORT; the
    // Q0673 refetch is seam-side).
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_ONE,
    };
    let calls: Rc<RefCell<usize>> = Rc::new(RefCell::new(0));
    let c1 = Rc::clone(&calls);
    has_zap_entries(Some("zap"), Some(&f), move |_| {
        *c1.borrow_mut() += 1;
        Vec::new()
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_fallback_both_legs() {
    // Observed contract (:264): the None mode — BOTH legs ride:
    // (a) zap non-empty + focus empty => true; (b) zap empty +
    // focus non-empty => true; (c) BOTH empty => false (the
    // `||` truthiness — probe H3/H4 family).
    let f_one = ZapSelectorsFacts {
        zap_selectors: &ZAP_ONE,
    };
    let f_empty = ZapSelectorsFacts {
        zap_selectors: &ZAP_EMPTY,
    };
    assert!(has_zap_entries(None, Some(&f_one), |_| Vec::new()));
    assert!(has_zap_entries(None, Some(&f_empty), |_| vec![
        "s".to_string()
    ]));
    assert!(!has_zap_entries(None, Some(&f_empty), |_| Vec::new()));
}

#[test]
fn unit_robustness_arbitrary_modes_no_panic() {
    // Security/robustness pin: the mode is UNTRUSTED (the caller
    // :157 `message.data?.mode` — arbitrary values) — the strict
    // string compares gate ONLY «zap»/«focus»; «ZAP»/«zap »/«»/
    // «focus2» ride the FALLBACK leg; nothing panics.
    let f = ZapSelectorsFacts {
        zap_selectors: &ZAP_ONE,
    };
    for mode in [Some("ZAP"), Some("zap "), Some(""), None, Some("focus2")] {
        // The fallback with a non-empty zap leg => true; no panic.
        assert!(has_zap_entries(mode, Some(&f), |_| Vec::new()));
    }
    // The gated modes are EXACT strings only («focus2» is NOT the
    // «focus» gate — the fallback leg with an EMPTY zap => false):
    let g = ZapSelectorsFacts {
        zap_selectors: &ZAP_EMPTY,
    };
    assert!(!has_zap_entries(Some("focus2"), Some(&g), |_| Vec::new()));
}
