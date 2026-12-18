// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeIcon(tab)` —
// `src/zen/share/ZenShareManager.mjs:261` (Q2316 — size 12 —
// PRIVATE): the getAttribute(«image») || «» leg + the
// «moz-remote-image:» unwrap ladder (the try-catch → «» path) +
// the SHAREABLE_ICON_RE /^(data:|chrome:)/ prefix test. Citation:
// ZenShareManager.mjs:261 — the queue row Q2316 (own line, exact,
// no range). Pins from probe b233_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::share::serialize_icon;
use std::cell::RefCell;

fn run_si(
    order: &RefCell<Vec<String>>,
    tab: u64,
    attr_raw: Option<String>,
    unwrap_result: Option<Option<String>>,
) -> String {
    // unwrap_result: None = the seam is never reached in the test
    // (plain icons); Some(None) = the seam answers None (the JS
    // catch path); Some(Some(s)) = the seam answers the url.
    serialize_icon(
        tab,
        |handle, attr| {
            order.borrow_mut().push(format!("getAttr:{handle}:{attr}"));
            attr_raw.clone()
        },
        |icon| {
            order.borrow_mut().push(format!("unwrap:{icon}"));
            match unwrap_result {
                Some(inner) => inner,
                None => Some(String::new()), // unreachable in practice.
            }
        },
    )
}

fn reference_si(
    order: &RefCell<Vec<String>>,
    tab: u64,
    attr_raw: Option<String>,
    unwrap_result: Option<Option<String>>,
) -> String {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:261-272): the getAttribute || «» + the
    // remote unwrap (catch → «») + the /^(data:|chrome:)/ test.
    let mut icon = attr_raw.unwrap_or_default();
    order.borrow_mut().push(format!("getAttr:{tab}:image"));
    if icon.starts_with("moz-remote-image:") {
        order.borrow_mut().push(format!("unwrap:{icon}"));
        match unwrap_result {
            Some(None) => return String::new(), // JS catch.
            Some(Some(s)) => icon = s,
            None => icon = String::new(), // unreachable.
        }
    }
    if icon.starts_with("data:") || icon.starts_with("chrome:") {
        icon
    } else {
        String::new()
    }
}

#[test]
fn unit_reference_plain() {
    // The port answer equals the independent reference (the plain
    // data: path).
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    let port = run_si(&port_order, 1, Some("data:img".to_string()), None);
    let reference = reference_si(&ref_order, 1, Some("data:img".to_string()), None);
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
    assert_eq!(port, reference);
}

#[test]
fn get_attr_leg_verbatim() {
    // The VERBATIM «image» attribute name rides the getAttr leg +
    // the null fallback (getAttribute null → «»).
    let order = RefCell::new(Vec::new());
    let out = run_si(&order, 1, None, None);
    assert_eq!(order.borrow()[0], "getAttr:1:image");
    assert_eq!(out, String::new()); // «» attr → the regex fails → «».
}

#[test]
fn plain_prefixes_pass() {
    // The /^(data:|chrome:)/ mirror: data: + chrome: prefixes pass
    // VERBATIM; other prefixes (file:) → «» (the probe P4 plain
    // witnesses).
    assert_eq!(
        run_si(
            &RefCell::new(Vec::new()),
            1,
            Some("data:image/png".to_string()),
            None
        ),
        "data:image/png"
    );
    assert_eq!(
        run_si(
            &RefCell::new(Vec::new()),
            1,
            Some("chrome://x".to_string()),
            None
        ),
        "chrome://x"
    );
    assert_eq!(
        run_si(
            &RefCell::new(Vec::new()),
            1,
            Some("file://x".to_string()),
            None
        ),
        String::new()
    );
}

#[test]
fn remote_unwrap_flow() {
    // The «moz-remote-image:» ladder: the unwrap seam runs (the
    // leg records the raw icon) + the Some answer flows through
    // the final regex (the probe P4 remote-data witness).
    let order = RefCell::new(Vec::new());
    let out = run_si(
        &order,
        1,
        Some("moz-remote-image:https://x".to_string()),
        Some(Some("data:img".to_string())),
    );
    assert_eq!(out, "data:img");
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert_eq!(legs[0], "getAttr:1:image");
    assert_eq!(legs[1], "unwrap:moz-remote-image:https://x");
}

#[test]
fn remote_catch_path() {
    // The seam None answer = the JS catch path → the port returns
    // «» IMMEDIATELY (the final regex NEVER runs — the leg count
    // stays 2; the probe P4 catch witness).
    let order = RefCell::new(Vec::new());
    let out = run_si(
        &order,
        1,
        Some("moz-remote-image:x".to_string()),
        Some(None),
    );
    assert_eq!(out, String::new());
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn remote_non_shareable_answer() {
    // The unwrap Some(«file://x») → the final regex REJECTS → «»
    // (the remote path still passes through the regex — the probe
    // P4 remote-reject witness).
    let out = run_si(
        &RefCell::new(Vec::new()),
        1,
        Some("moz-remote-image:https://x".to_string()),
        Some(Some("https://x".to_string())),
    );
    assert_eq!(out, String::new());
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the ladder stable (no drift).
    for i in 0..1000u64 {
        let plain = RefCell::new(Vec::new());
        let out = run_si(&plain, i, Some(format!("data:x{i}")), None);
        assert_eq!(out, format!("data:x{i}"), "iteration {i}");
        let remote = RefCell::new(Vec::new());
        let out2 = run_si(
            &remote,
            i,
            Some(format!("moz-remote-image:x{i}")),
            Some(Some(format!("chrome://c{i}"))),
        );
        assert_eq!(out2, format!("chrome://c{i}"), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char icon value flow verbatim.
    let long = format!("data:{}", "z".repeat(4090));
    let order = RefCell::new(Vec::new());
    let out = run_si(&order, u64::MAX, Some(long.clone()), None);
    assert_eq!(out, long);
    assert_eq!(order.borrow()[0], format!("getAttr:{}:image", u64::MAX));
}
