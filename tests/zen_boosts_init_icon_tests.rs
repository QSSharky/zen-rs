// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init_icon` — `src/zen/boosts/ZenBoostShare
// Dialog.mjs:131` (Q0425 — size 25, ASYNC): the page-icon resolver —
// the fallback template `page-icon:${pageUri?.spec ?? https://domain/}
// #size=128` (the ?? NULLISH — an empty spec SURVIVES), the `if (pageUri)`
// gate (the nullish URI skips the await), the HOST-SIDE await seam
// (Result — Err = the caught value stringified), the iconDataUrl
// written-state return, the TWO-arg console.error catch leg, the
// `!win.closed` gate. Pins from probe b402_probe.mjs I1-I6.
use rewritten_rust::zen::boosts::init_icon;
use std::cell::RefCell;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног + чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The FIXED handles: favicon=101, screenshot_favicon=102.
const FAVICON_EL: u64 = 101;
const SCREENSHOT_FAVICON_EL: u64 = 102;
const DOMAIN: &str = "example.com";

/// The run — ALL witness seams onto ONE shared log (order witness). The
/// favicon seam logs the ICON_SIZE argument and delivers the RESOLVED
/// await result (the B205 precedent — the await is HOST-SIDE); the
/// set_src seam logs both writes; the log_error seam carries the TWO
/// console.error arguments.
fn run(
    log: &RefCell<Vec<String>>,
    page_uri_spec: Option<&str>,
    favicon_result: Result<Option<String>, String>,
    win_closed: bool,
) -> Option<String> {
    init_icon(
        page_uri_spec,
        DOMAIN,
        {
            move |size: i64| {
                log.borrow_mut().push(format!("favicon-seam:{size}"));
                favicon_result.clone()
            }
        },
        win_closed,
        FAVICON_EL,
        SCREENSHOT_FAVICON_EL,
        {
            move |el: u64, src: &str| {
                log.borrow_mut().push(format!("src:{el}={src}"));
            }
        },
        {
            move |msg: &str, ex: String| {
                log.borrow_mut().push(format!("log-error:{msg}:{ex}"));
            }
        },
    )
}

#[test]
fn unit_no_uri_nested_fallback() {
    // I1: the nullish browser/currentURI -> the NESTED https fallback +
    // the await SKIPPED ENTIRELY (the gate :137) + BOTH .src writes.
    let log = new_leg_log();
    let result = run(&log, None, Ok(None), false);
    assert_legs(
        &log,
        &[
            "src:101=page-icon:https://example.com/#size=128",
            "src:102=page-icon:https://example.com/#size=128",
        ],
    );
    assert_eq!(result, None); // iconDataUrl unwritten
}

#[test]
fn unit_uri_spec_prefix_and_icon_write() {
    // I2: the pageUri spec prefixes the template; the favicon dataURI
    // writes iconDataUrl (the B251 return) + swaps src.
    let log = new_leg_log();
    let result = run(
        &log,
        Some("https://site.org/path"),
        Ok(Some("data:image/png;base64,AAA".to_string())),
        false,
    );
    assert_legs(
        &log,
        &[
            "favicon-seam:128",
            "src:101=data:image/png;base64,AAA",
            "src:102=data:image/png;base64,AAA",
        ],
    );
    assert_eq!(result, Some("data:image/png;base64,AAA".to_string()));
}

#[test]
fn unit_icon_size_verbatim() {
    // I2a: the ICON_SIZE 128 argument flows VERBATIM to the seam.
    let log = new_leg_log();
    run(&log, Some("https://site.org/path"), Ok(None), false);
    assert!(log.borrow().contains(&"favicon-seam:128".to_string()));
}

#[test]
fn unit_empty_spec_survives_nullish() {
    // I2-QUIRK (recorded, not fixed): the ?? is NULLISH — an EMPTY spec
    // SURVIVES (no https fallback): «page-icon:#size=128».
    let log = new_leg_log();
    run(&log, Some(""), Ok(None), false);
    assert!(log
        .borrow()
        .contains(&"src:101=page-icon:#size=128".to_string()));
}

#[test]
fn unit_favicon_null_no_write() {
    // I3/I6: the nullish favicon (Ok(None) = the nullish favicon OR the
    // nullish dataURI) -> NO iconDataUrl write, src stays the fallback.
    let log = new_leg_log();
    let result = run(&log, Some("https://site.org/path"), Ok(None), false);
    assert_legs(
        &log,
        &[
            "favicon-seam:128",
            "src:101=page-icon:https://site.org/path#size=128",
            "src:102=page-icon:https://site.org/path#size=128",
        ],
    );
    assert_eq!(result, None);
}

#[test]
fn unit_catch_logs_and_continues() {
    // I4: the await THROWS -> the TWO-arg console.error seam (the caught
    // value travels AS DATA) + the legs CONTINUE with the fallback src.
    let log = new_leg_log();
    let result = run(
        &log,
        Some("https://site.org/path"),
        Err("boom".to_string()),
        false,
    );
    assert_legs(
        &log,
        &[
            "favicon-seam:128",
            "log-error:ZenBoostShare: could not read the page icon::boom",
            "src:101=page-icon:https://site.org/path#size=128",
            "src:102=page-icon:https://site.org/path#size=128",
        ],
    );
    assert_eq!(result, None);
}

#[test]
fn unit_win_closed_no_writes() {
    // I5: the closed window -> NO .src writes (the gate :151).
    let log = new_leg_log();
    let result = run(&log, None, Ok(None), true);
    assert_legs(&log, &[]);
    assert_eq!(result, None);
}

#[test]
fn unit_both_src_writes_same_value_in_order() {
    // I1d: the TWO writes carry the SAME src value, favicon FIRST.
    let log = new_leg_log();
    run(
        &log,
        Some("https://site.org/path"),
        Ok(Some("data:image/x-icon;base64,BB".to_string())),
        false,
    );
    let legs = log.borrow();
    assert_eq!(legs[1], "src:101=data:image/x-icon;base64,BB");
    assert_eq!(legs[2], "src:102=data:image/x-icon;base64,BB");
}

#[test]
fn purity_1000_calls_identical_result() {
    // The resolver is deterministic given its inputs (the RESULT is what
    // purity compares — the leg log diverges across calls by design).
    let first = purity_x1000(|| {
        let log = new_leg_log();
        run(
            &log,
            Some("https://site.org/path"),
            Ok(Some("data:image/png;base64,AAA".to_string())),
            false,
        )
    });
    assert_eq!(first, Some("data:image/png;base64,AAA".to_string()));
}
