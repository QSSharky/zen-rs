// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `requestMod()` —
// `src/zen/mods/ZenMods.mjs:681` (Q2039 — size 26): the DIRECT
// compose_mod_api_url call + the fetch-outside-try shape + the
// json-threw fall-through QUIRK. Citation: ZenMods.mjs:681 — the
// queue row Q2039 (own line, exact, no range). Pins from probe
// b203_probe.js P3 (Node v24 host-language reimplementation;
// NOT original-code runs). Complexity 26 > 20 — PER-BRANCH unit
// tests on every branch (the GOAL §3 rule).
use rewritten_rust::zen::mods::{request_mod, RequestFetch, RequestOutcome};
use std::cell::RefCell;

const MOD_ID: &str = "theme-x";
const API_URL: &str = "https://zen-browser.github.io/theme-store/themes/theme-x/theme.json";

/// The port run — the fetch seam answers with the given verdict
/// (the fetch REJECT shape is host-side — the seam NEVER answers
/// a rejection: the await sits OUTSIDE the try, the B202 get_mods
/// exists precedent).
fn run_request(order: &RefCell<Vec<String>>, mod_id: &str, answer: RequestFetch) -> RequestOutcome {
    request_mod(
        mod_id,
        move |u| {
            order.borrow_mut().push(format!("fetch:{u}"));
            answer.clone()
        },
        |w| {
            order.borrow_mut().push(format!("warn:{w}"));
        },
        |e, d| {
            order.borrow_mut().push(format!("error:{e}|{d}"));
        },
    )
}

/// Independent test reference for the original body
/// (ZenMods.mjs:681-706): the URL compose (the Q2015 pure port —
/// the raw mod_id, NO encodeURIComponent); the VERBATIM warn
/// template; the fetch (outside any try — a rejection rejects the
/// promise host-side, NO port leg; the {mode: "no-cors"} literal
/// is host-side); the ok leg — json() — a rejection logs the
/// VERBATIM parse template and FALLS THROUGH to the shared
/// `return null` (QUIRK: NOT a re-throw); the !ok leg — logs the
/// VERBATIM fetch template + the STATUS; the resolved value rides
/// AS-IS (the truthiness verdict splits Value / Falsy — the
/// falsy primitive QUIRK).
fn reference_request(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    answer: RequestFetch,
) -> RequestOutcome {
    let url = format!(
        "https://zen-browser.github.io/theme-store/themes/{}/theme.json",
        mod_id
    );
    order.borrow_mut().push(format!(
        "warn:[ZenMods]: Fetching mod {} info from {}",
        mod_id, url
    ));
    order.borrow_mut().push(format!("fetch:{url}"));
    match answer {
        RequestFetch::Json(handle) => RequestOutcome::Value(handle),
        RequestFetch::JsonFalsy(handle) => RequestOutcome::Falsy(handle),
        RequestFetch::JsonThrew(detail) => {
            order.borrow_mut().push(format!(
                "error:[ZenMods]: Error parsing mod {} info:|{}",
                mod_id, detail
            ));
            RequestOutcome::Null
        }
        RequestFetch::NotOk(status) => {
            order.borrow_mut().push(format!(
                "error:[ZenMods]: Error fetching mod {} info:|{}",
                mod_id, status
            ));
            RequestOutcome::Null
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs + answer equal the independent reference
    // (verdict matrix).
    let cases = [
        RequestFetch::Json(42),
        RequestFetch::JsonFalsy(7),
        RequestFetch::JsonThrew("Unexpected token <".to_string()),
        RequestFetch::NotOk(404),
    ];
    for answer in cases {
        let port_order = RefCell::new(Vec::new());
        let port = run_request(&port_order, MOD_ID, answer.clone());
        let ref_order = RefCell::new(Vec::new());
        let reference = reference_request(&ref_order, MOD_ID, answer);
        assert_eq!(port, reference, "answer mismatch");
        assert_eq!(*port_order.borrow(), *ref_order.borrow(), "leg mismatch");
    }
}

#[test]
fn branch_ok_path_value_rides() {
    // JS :690-694 — the ok + json-resolved path: the Value rides
    // (the handle AS-IS); NO error leg; the fetch seam sees the
    // COMPOSED url (the Q2015 template — the DIRECT call).
    let order = RefCell::new(Vec::new());
    let answer = run_request(&order, MOD_ID, RequestFetch::Json(42));
    assert_eq!(answer, RequestOutcome::Value(42));
    assert_eq!(
        *order.borrow(),
        vec![
            format!(
                "warn:[ZenMods]: Fetching mod {} info from {}",
                MOD_ID, API_URL
            ),
            format!("fetch:{API_URL}"),
        ]
    );
}

#[test]
fn branch_not_ok_logs_status() {
    // JS :698-703 — the !ok leg: the VERBATIM fetch template +
    // the STRINGIFIED status; the shared return null.
    let order = RefCell::new(Vec::new());
    let answer = run_request(&order, MOD_ID, RequestFetch::NotOk(404));
    assert_eq!(answer, RequestOutcome::Null);
    assert_eq!(
        *order.borrow(),
        vec![
            format!(
                "warn:[ZenMods]: Fetching mod {} info from {}",
                MOD_ID, API_URL
            ),
            format!("fetch:{API_URL}"),
            format!("error:[ZenMods]: Error fetching mod {} info:|404", MOD_ID),
        ]
    );
}

#[test]
fn branch_json_threw_falls_through() {
    // JS :695-697 — QUIRK: the json() rejection logs the VERBATIM
    // parse template (trailing colon) + the detail and FALLS
    // THROUGH to the shared `return null` — NOT a re-throw.
    let order = RefCell::new(Vec::new());
    let answer = run_request(
        &order,
        MOD_ID,
        RequestFetch::JsonThrew("Unexpected token <".to_string()),
    );
    assert_eq!(answer, RequestOutcome::Null);
    assert_eq!(
        *order.borrow(),
        vec![
            format!(
                "warn:[ZenMods]: Fetching mod {} info from {}",
                MOD_ID, API_URL
            ),
            format!("fetch:{API_URL}"),
            format!(
                "error:[ZenMods]: Error parsing mod {} info:|Unexpected token <",
                MOD_ID
            ),
        ]
    );
}

#[test]
fn branch_falsy_verdict_no_log() {
    // JS :692-694 — the falsy resolved value (0 / "" / false —
    // the QUIRK recorded): requestMod returns it AS-IS (the
    // Falsy verdict — NO log leg); the map !guard turns it null
    // downstream.
    let order = RefCell::new(Vec::new());
    let answer = run_request(&order, MOD_ID, RequestFetch::JsonFalsy(0));
    assert_eq!(answer, RequestOutcome::Falsy(0));
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("error:")));
    assert_eq!(legs.len(), 2);
}

#[test]
fn branch_url_template_raw_id() {
    // JS :682 + the Q2015 QUIRK — the RAW mod_id rides (NO
    // encodeURIComponent): a spaced id keeps the space; the EMPTY
    // id yields the DOUBLE-SLASH segment.
    let order = RefCell::new(Vec::new());
    let answer = run_request(&order, "my mod", RequestFetch::Json(1));
    assert_eq!(answer, RequestOutcome::Value(1));
    assert!(order.borrow()[0].contains("themes/my mod/theme.json"));

    let order_empty = RefCell::new(Vec::new());
    run_request(&order_empty, "", RequestFetch::NotOk(0));
    assert!(order_empty.borrow()[0].contains("themes//theme.json"));
}
