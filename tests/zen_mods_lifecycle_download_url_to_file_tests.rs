// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#downloadUrlToFile()` —
// `src/zen/mods/ZenMods.mjs:326` (Q2016 — size 52): the HTTPS
// guard BEFORE the retry loop + the !ok-throw-into-catch + the
// silent exhaustion QUIRK. Citation: ZenMods.mjs:326 — the queue
// row Q2016 (own line, exact, no range). Pins from probe
// b203_probe.js P1 (Node v24 host-language reimplementation;
// NOT original-code runs). Complexity 52 > 20 — PER-BRANCH unit
// tests on every branch (the GOAL §3 rule).
use rewritten_rust::zen::mods::{download_url_to_file, DownloadFetch};
use std::cell::RefCell;

const URL_OK: &str = "https://example.com/a.css";
const PATH_OUT: &str = "/root/zen-mods/theme-x/chrome.css";
const BODY: &str = "css-body";

/// The port run — the script answers the fetches in order (the
/// last answer REPEATS when the script runs dry — the retry loop
/// needs a stable tail).
fn run_download(
    order: &RefCell<Vec<String>>,
    url: &str,
    path: &str,
    max_retries: Option<u32>,
    retry_delay_ms: Option<u64>,
    script: Vec<DownloadFetch>,
) -> Result<(), String> {
    let cell = RefCell::new((script, None));
    download_url_to_file(
        url,
        path,
        max_retries,
        retry_delay_ms,
        |u| {
            order.borrow_mut().push(format!("parse:{u}"));
            if u.starts_with("https://") {
                Ok("https:".to_string())
            } else if u.starts_with("http://") {
                Ok("http:".to_string())
            } else {
                Err("invalid url".to_string())
            }
        },
        |u| {
            order.borrow_mut().push(format!("fetch:{u}"));
            let mut state = cell.borrow_mut();
            if state.0.is_empty() {
                state
                    .1
                    .clone()
                    .unwrap_or_else(|| DownloadFetch::Ok(String::new()))
            } else {
                let answer = state.0.remove(0);
                state.1 = Some(answer.clone());
                answer
            }
        },
        |p, text| {
            order.borrow_mut().push(format!("write:{p}:{text}"));
        },
        |msg, u, detail| {
            order.borrow_mut().push(format!("error:{msg}|{u}|{detail}"));
        },
        |msg, u, detail| {
            order.borrow_mut().push(format!("warn:{msg}|{u}|{detail}"));
        },
        |ms| {
            order.borrow_mut().push(format!("sleep:{ms}"));
        },
    )
}

/// Independent test reference for the original body
/// (ZenMods.mjs:326-377): the HTTPS guard BEFORE the loop — the
/// invalid URL and the non-HTTPS throw OUT (the VERBATIM messages
/// port-owned; the parse detail discarded); the retry loop
/// (attempt < maxRetries — the defaults 3/500 fire ONLY on
/// undefined) — the !ok answer throws the port-owned VERBATIM
/// «HTTP error!...» INTO the retry catch; success — write +
/// return (loop exit); the catch — attempt++; the LAST attempt
/// logs the VERBATIM error and RETURNS SILENTLY (QUIRK — no
/// throw); otherwise the VERBATIM warn template + the sleep.
fn reference_download(
    order: &RefCell<Vec<String>>,
    url: &str,
    path: &str,
    max_retries: Option<u32>,
    retry_delay_ms: Option<u64>,
    script: Vec<DownloadFetch>,
) -> Result<(), String> {
    let max = max_retries.unwrap_or(3);
    let delay = retry_delay_ms.unwrap_or(500);
    order.borrow_mut().push(format!("parse:{url}"));
    if !url.starts_with("https://") {
        if url.starts_with("http://") {
            return Err(format!(
                "[ZenMods]: Refusing non-HTTPS mod asset URL: {}",
                url
            ));
        }
        return Err(format!("[ZenMods]: Invalid mod asset URL: {}", url));
    }
    let mut attempt = 0u32;
    let mut script = script;
    let mut last: Option<DownloadFetch> = None;
    while attempt < max {
        order.borrow_mut().push(format!("fetch:{url}"));
        let answer = if script.is_empty() {
            last.clone()
                .unwrap_or_else(|| DownloadFetch::Ok(String::new()))
        } else {
            let answer = script.remove(0);
            last = Some(answer.clone());
            answer
        };
        let detail = match answer {
            DownloadFetch::Ok(text) => {
                order.borrow_mut().push(format!("write:{path}:{text}"));
                return Ok(());
            }
            DownloadFetch::Http(status) => {
                format!("HTTP error! status: {} for url: {}", status, url)
            }
            DownloadFetch::Threw(detail) => detail,
        };
        attempt += 1;
        if attempt >= max {
            order.borrow_mut().push(format!(
                "error:[ZenMods]: Error downloading file after retries|{url}|{detail}"
            ));
        } else {
            order.borrow_mut().push(format!(
                "warn:[ZenMods]: Download failed (attempt {} of {}), retrying in {}ms...|{url}|{detail}",
                attempt, max, delay
            ));
            order.borrow_mut().push(format!("sleep:{delay}"));
        }
    }
    Ok(())
}

#[test]
fn unit_reference_matrix() {
    // The port legs + answer equal the independent reference
    // (script/outcome matrix).
    let cases: Vec<(Vec<DownloadFetch>, Option<u32>, Option<u64>)> = vec![
        (vec![DownloadFetch::Ok(BODY.to_string())], None, None),
        (
            vec![
                DownloadFetch::Http(500),
                DownloadFetch::Ok(BODY.to_string()),
            ],
            None,
            None,
        ),
        (
            vec![DownloadFetch::Threw("ECONNRESET".to_string())],
            None,
            None,
        ),
        (vec![DownloadFetch::Http(404)], Some(1), None),
        (vec![DownloadFetch::Ok(BODY.to_string())], Some(0), None),
    ];
    for (script, mr, rd) in cases {
        let port_order = RefCell::new(Vec::new());
        let port = run_download(&port_order, URL_OK, PATH_OUT, mr, rd, script.clone());
        let ref_order = RefCell::new(Vec::new());
        let reference = reference_download(&ref_order, URL_OK, PATH_OUT, mr, rd, script);
        assert_eq!(port, reference, "answer mismatch");
        assert_eq!(*port_order.borrow(), *ref_order.borrow(), "leg mismatch");
    }
}

#[test]
fn branch_guard_invalid_url() {
    // JS :331-335 — the parse catch THROWS OUT (before the loop):
    // the VERBATIM message; the parse detail DISCARDED (QUIRK);
    // NO fetch/write legs.
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        "not-a-url",
        PATH_OUT,
        None,
        None,
        vec![DownloadFetch::Ok(BODY.to_string())],
    );
    assert_eq!(
        answer,
        Err("[ZenMods]: Invalid mod asset URL: not-a-url".to_string())
    );
    assert_eq!(*order.borrow(), vec!["parse:not-a-url".to_string()]);
}

#[test]
fn branch_guard_non_https() {
    // JS :336-338 — the protocol guard THROWS OUT: «https:»
    // VERBATIM compare (the http: protocol fails).
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        "http://example.com/a.css",
        PATH_OUT,
        None,
        None,
        vec![DownloadFetch::Ok(BODY.to_string())],
    );
    assert_eq!(
        answer,
        Err("[ZenMods]: Refusing non-HTTPS mod asset URL: http://example.com/a.css".to_string())
    );
    assert_eq!(
        *order.borrow(),
        vec!["parse:http://example.com/a.css".to_string()]
    );
}

#[test]
fn branch_success_first_attempt() {
    // JS :344-358 — the ok leg: fetch → text → write → return
    // (the loop exit); the answer Ok(()) (JS undefined).
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        URL_OK,
        PATH_OUT,
        None,
        None,
        vec![DownloadFetch::Ok(BODY.to_string())],
    );
    assert_eq!(answer, Ok(()));
    assert_eq!(
        *order.borrow(),
        vec![
            format!("parse:{URL_OK}"),
            format!("fetch:{URL_OK}"),
            format!("write:{PATH_OUT}:{BODY}"),
        ]
    );
}

#[test]
fn branch_http_retry_then_success() {
    // JS :346-350 — the !ok answer throws the port-owned VERBATIM
    // «HTTP error!...» INTO the retry catch (NOT an out-throw);
    // the warn template + sleep ride between attempts.
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        URL_OK,
        PATH_OUT,
        None,
        None,
        vec![
            DownloadFetch::Http(500),
            DownloadFetch::Ok(BODY.to_string()),
        ],
    );
    assert_eq!(answer, Ok(()));
    assert_eq!(
        *order.borrow(),
        vec![
            format!("parse:{URL_OK}"),
            format!("fetch:{URL_OK}"),
            format!(
                "warn:[ZenMods]: Download failed (attempt 1 of 3), retrying in 500ms...|{URL_OK}|HTTP error! status: 500 for url: {URL_OK}"
            ),
            "sleep:500".to_string(),
            format!("fetch:{URL_OK}"),
            format!("write:{PATH_OUT}:{BODY}"),
        ]
    );
}

#[test]
fn branch_exhaustion_silent() {
    // JS :359-376 — QUIRK: the exhaustion logs the VERBATIM error
    // on the LAST attempt and RETURNS SILENTLY (Ok(())) — the
    // throw NEVER escapes (installMod sees nothing).
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        URL_OK,
        PATH_OUT,
        None,
        None,
        vec![DownloadFetch::Threw("ECONNRESET".to_string())],
    );
    assert_eq!(answer, Ok(()));
    assert_eq!(
        *order.borrow(),
        vec![
            format!("parse:{URL_OK}"),
            format!("fetch:{URL_OK}"),
            format!(
                "warn:[ZenMods]: Download failed (attempt 1 of 3), retrying in 500ms...|{URL_OK}|ECONNRESET"
            ),
            "sleep:500".to_string(),
            format!("fetch:{URL_OK}"),
            format!(
                "warn:[ZenMods]: Download failed (attempt 2 of 3), retrying in 500ms...|{URL_OK}|ECONNRESET"
            ),
            "sleep:500".to_string(),
            format!("fetch:{URL_OK}"),
            format!(
                "error:[ZenMods]: Error downloading file after retries|{URL_OK}|ECONNRESET"
            ),
        ]
    );
}

#[test]
fn branch_explicit_max_retries_one() {
    // JS :326 — the EXPLICIT maxRetries=1: ONE attempt; the
    // failure hits attempt >= maxRetries IMMEDIATELY — the error
    // leg, NO warn/sleep.
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        URL_OK,
        PATH_OUT,
        Some(1),
        None,
        vec![DownloadFetch::Http(404)],
    );
    assert_eq!(answer, Ok(()));
    assert_eq!(
        *order.borrow(),
        vec![
            format!("parse:{URL_OK}"),
            format!("fetch:{URL_OK}"),
            format!(
                "error:[ZenMods]: Error downloading file after retries|{URL_OK}|HTTP error! status: 404 for url: {URL_OK}"
            ),
        ]
    );
}

#[test]
fn branch_explicit_delay_and_zero_retries() {
    // JS :326 — the EXPLICIT retryDelayMs=250 rides the warn
    // template + the sleep (the defaults NOT fired); maxRetries=0
    // — the loop NEVER runs (recorded edge — unreachable via
    // installMod): silent Ok(()), NO legs beyond the guard.
    let order = RefCell::new(Vec::new());
    let answer = run_download(
        &order,
        URL_OK,
        PATH_OUT,
        None,
        Some(250),
        vec![DownloadFetch::Threw("ECONNRESET".to_string())],
    );
    assert_eq!(answer, Ok(()));
    let legs = order.borrow();
    assert!(legs.iter().any(
        |l| l.starts_with("warn:[ZenMods]: Download failed (attempt 1 of 3), retrying in 250ms...")
    ));
    assert!(legs.iter().any(|l| l == "sleep:250"));

    let order0 = RefCell::new(Vec::new());
    let answer0 = run_download(
        &order0,
        URL_OK,
        PATH_OUT,
        Some(0),
        None,
        vec![DownloadFetch::Ok(BODY.to_string())],
    );
    assert_eq!(answer0, Ok(()));
    assert_eq!(*order0.borrow(), vec![format!("parse:{URL_OK}")]);
}
