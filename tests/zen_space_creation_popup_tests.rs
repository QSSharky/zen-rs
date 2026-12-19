// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B373 (2026-12-20): backs queue Q2611 onProfileCommand —
// original ZenSpaceCreation.mjs:338. Ground truth: probe
// b373_probe.js 29/29 (pins C1-C13). The onProfilePopupCommand
// sibling (Q2613 :358 — the popup flow leg) shares this bin; the
// profile pair (current_profile / set_current_profile — Q2609/
// Q2610) is imported as the family-cross witness (the B369 W2 /
// B370 W1 precedent — the B348 self-citation discipline:
// name-only citation).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::current_profile;
use rewritten_rust::zen::spaces::on_profile_command;
use rewritten_rust::zen::spaces::on_profile_popup_command;
use std::cell::RefCell;

/// The parse-seam stand-in: the HOST runs the JS-faithful parser
/// (the B371 parse_float-seam precedent) — the test models the
/// contract: number | None (the JS NaN).
fn parse_seam(s: &str) -> Option<i64> {
    let trimmed = s.trim_start();
    let bytes = trimmed.as_bytes();
    let mut i = 0;
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    let digits = &trimmed[start..i];
    let parsed: i64 = digits.parse().ok()?;
    Some(if negative { -parsed } else { parsed })
}

// ================= on_profile_command (Q2611) =================

#[test]
fn behavioral_cmd_position_verbatim() {
    // C1 — the seam receives «after_start» VERBATIM (:339 —
    // the B115 literal precedent).
    let calls: RefCell<Vec<(u64, String)>> = RefCell::new(Vec::new());
    on_profile_command(42, |a, p| calls.borrow_mut().push((a, p.to_string())));
    assert_eq!(
        calls.borrow().clone(),
        vec![(42u64, "after_start".to_string())]
    );
}

#[test]
fn behavioral_cmd_anchor_rides() {
    // C1b — the anchor (event.target — host-extract) rides
    // through byte-identical (:339).
    let calls: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    on_profile_command(99, |a, _| calls.borrow_mut().push(a));
    assert_eq!(calls.borrow().clone(), vec![99]);
}

#[test]
fn behavioral_cmd_anchor_zero() {
    // C2 — the anchor 0 is valid (the u64 domain edge).
    let calls: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    on_profile_command(0, |a, _| calls.borrow_mut().push(a));
    assert_eq!(calls.borrow().clone(), vec![0]);
}

#[test]
fn behavioral_cmd_anchor_large() {
    // C2b — the large anchor rides through (the u64 domain
    // edge — MAX).
    let calls: RefCell<Vec<u64>> = RefCell::new(Vec::new());
    on_profile_command(u64::MAX, |a, _| calls.borrow_mut().push(a));
    assert_eq!(calls.borrow().clone(), vec![u64::MAX]);
}

#[test]
fn behavioral_cmd_arity() {
    // C3 — the seam receives EXACTLY 2 arguments (:339 — the
    // openPopup call shape: the anchor + the position).
    let argc = RefCell::new(0u32);
    on_profile_command(7, |_, _| *argc.borrow_mut() += 1);
    assert_eq!(*argc.borrow(), 1);
}

#[test]
fn behavioral_cmd_single_call() {
    // C1c — the seam fires EXACTLY once per invocation (:339 —
    // the single openPopup).
    let calls = RefCell::new(0u32);
    on_profile_command(1, |_, _| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn purity_cmd_deterministic() {
    // C4 — purity: identical inputs, identical calls (x2).
    let run = || {
        let calls: RefCell<Vec<(u64, String)>> = RefCell::new(Vec::new());
        on_profile_command(11, |a, p| calls.borrow_mut().push((a, p.to_string())));
        let out = calls.borrow().clone();
        out
    };
    assert_eq!(run(), run());
}

// ================= on_profile_popup_command (Q2613) =================

#[test]
fn behavioral_popup_happy_path() {
    // C5 — «5» -> 5 -> the setter fires (the INTERNAL
    // delegation — the B367 precedent); the item label rides to
    // the label write (:359-368 — the whole chain).
    let labels: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let attrs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let got = on_profile_popup_command(
        "Item Label",
        |n| {
            attrs.borrow_mut().push(n.to_string());
            Some("5".to_string())
        },
        parse_seam,
        |n| labels.borrow_mut().push(n.to_string()),
    );
    assert_eq!(got, Some(5));
    assert_eq!(labels.borrow().clone(), vec!["Item Label".to_string()]);
    assert_eq!(
        attrs.borrow().clone(),
        vec!["data-usercontextid".to_string()]
    );
}

#[test]
fn behavioral_popup_absent_early() {
    // C6 — the attribute ABSENT: the early return, the parse
    // seam NEVER fires (:360 — parseInt(null) = NaN; the
    // observable identical — the None leg).
    let parse_calls = RefCell::new(0u32);
    let labels = RefCell::new(0u32);
    let got = on_profile_popup_command(
        "L",
        |_| None,
        |_| {
            *parse_calls.borrow_mut() += 1;
            Some(5)
        },
        |_| *labels.borrow_mut() += 1,
    );
    assert_eq!(got, None);
    assert_eq!((*parse_calls.borrow(), *labels.borrow()), (0, 0));
}

#[test]
fn behavioral_popup_nan_early() {
    // C7 — «abc» -> the parse answers None (the JS NaN) -> the
    // isNaN guard (:362-364) -> the early return, the setter
    // SILENT.
    let labels = RefCell::new(0u32);
    let got = on_profile_popup_command(
        "L",
        |_| Some("abc".to_string()),
        parse_seam,
        |_| *labels.borrow_mut() += 1,
    );
    assert_eq!(got, None);
    assert_eq!(*labels.borrow(), 0);
}

#[test]
fn behavioral_popup_empty_parse_fires() {
    // C8 — the EMPTY string: the parse FIRES (the attribute is
    // present — the C6 contrast: the parse-call counter = 1)
    // but answers None (the JS NaN) -> the early return.
    let parse_calls = RefCell::new(0u32);
    let got = on_profile_popup_command(
        "L",
        |_| Some(String::new()),
        |s| {
            *parse_calls.borrow_mut() += 1;
            parse_seam(s)
        },
        |_| {},
    );
    assert_eq!(got, None);
    assert_eq!(*parse_calls.borrow(), 1);
}

#[test]
fn behavioral_popup_zero_fires() {
    // C9 — «0» -> 0 -> the setter FIRES with 0 (the falsy
    // trap: isNaN(0) = false — 0 is a VALID user-context id;
    // :362).
    let labels: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let got = on_profile_popup_command(
        "Zero",
        |_| Some("0".to_string()),
        parse_seam,
        |n| labels.borrow_mut().push(n.to_string()),
    );
    assert_eq!(got, Some(0));
    assert_eq!(labels.borrow().clone(), vec!["Zero".to_string()]);
}

#[test]
fn behavioral_popup_negative_fires() {
    // C10 — «-3» -> -3 -> the setter fires (the sign rides —
    // the i64 domain; :360-368).
    let labels: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let got = on_profile_popup_command(
        "Neg",
        |_| Some("-3".to_string()),
        parse_seam,
        |n| labels.borrow_mut().push(n.to_string()),
    );
    assert_eq!(got, Some(-3));
    assert_eq!(labels.borrow().clone(), vec!["Neg".to_string()]);
}

#[test]
fn behavioral_popup_leg_order() {
    // C11 — the leg order: get -> parse -> label (:359-368 —
    // the call log; the attribute name VERBATIM).
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    on_profile_popup_command(
        "L9",
        |n| {
            order.borrow_mut().push(format!("get:{n}"));
            Some("9".to_string())
        },
        |s| {
            order.borrow_mut().push(format!("parse:{s}"));
            Some(9)
        },
        |n| order.borrow_mut().push(format!("label:{n}")),
    );
    assert_eq!(
        order.borrow().clone(),
        vec![
            "get:data-usercontextid".to_string(),
            "parse:9".to_string(),
            "label:L9".to_string(),
        ]
    );
}

#[test]
fn behavioral_popup_family_cross() {
    // C13 — the family cross: the popup command «3» -> the
    // written state 3 -> current_profile answers 3 (:365 ->
    // :331 -> :335 — the whole family rides together; the
    // sibling is the witness — the B369 W2 precedent).
    let stored = on_profile_popup_command("P3", |_| Some("3".to_string()), parse_seam, |_| {});
    assert_eq!(stored, Some(3));
    assert_eq!(current_profile(stored), Some(3));
}

#[test]
fn purity_popup_deterministic() {
    // C12 — purity: the popup command x2 deep-equal.
    let run = || {
        let labels: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let got = on_profile_popup_command(
            "L5",
            |_| Some("5".to_string()),
            parse_seam,
            |n| labels.borrow_mut().push(n.to_string()),
        );
        let out = (got, labels.borrow().clone());
        out
    };
    assert_eq!(run(), run());
}
