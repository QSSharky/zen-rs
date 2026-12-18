// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeTab(tab, { pinned = false }
// = {})` — `src/zen/share/ZenShareManager.mjs:241` (Q2315 — size 19
// — PRIVATE): the url guard (the JS `!url` TRUTHINESS + the
// SHAREABLE_URL_RE /^https?:\/\//i test) + the conditional
// label/image/isPinned legs (the serializeIcon delegation AFTER
// the label check — the JS leg order). Citation: ZenShareManager
// .mjs:241 — the queue row Q2315 (own line, exact, no range). Pins
// from probe b233_probe.js P3 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::share::serialize_tab;
use std::cell::RefCell;

fn run_st(
    order: &RefCell<Vec<String>>,
    tab: u64,
    url: Option<String>,
    label: Option<String>,
    icon: &str,
    pinned: bool,
) -> Option<rewritten_rust::zen::share::SerializedTab> {
    serialize_tab(tab, url, label, pinned, |handle| {
        order.borrow_mut().push(format!("serIcon:{handle}"));
        icon.to_string()
    })
}

fn reference_st(
    order: &RefCell<Vec<String>>,
    tab: u64,
    url: Option<String>,
    label: Option<String>,
    icon: &str,
    pinned: bool,
) -> Option<(String, Option<String>, Option<String>, bool)> {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:241-259): the url guard + the
    // /^https?:\/\//i regex + the conditional legs.
    let url = match url {
        Some(u) if !u.is_empty() => u,
        _ => return None,
    };
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return None;
    }
    let item_label = match label {
        Some(l) if !l.is_empty() => Some(l),
        _ => None,
    };
    order.borrow_mut().push(format!("serIcon:{tab}"));
    let image = if icon.is_empty() {
        None
    } else {
        Some(icon.to_string())
    };
    Some((url, item_label, image, pinned))
}

#[test]
fn unit_reference_delegation() {
    // The port answer equals the independent reference (the full
    // path — all fields present).
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    let port = run_st(
        &port_order,
        1,
        Some("https://x".to_string()),
        Some("Lab".to_string()),
        "data:img",
        true,
    );
    let reference = reference_st(
        &ref_order,
        1,
        Some("https://x".to_string()),
        Some("Lab".to_string()),
        "data:img",
        true,
    );
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
    // The whole answer tuple compares in one breath (shape +
    // contents — no destructuring needed).
    assert_eq!(
        port.map(|t| (t.url, t.label, t.image, t.is_pinned)),
        reference.map(|(u, l, i, p)| (u, l, i, p))
    );
}

#[test]
fn url_guard_truthiness() {
    // The `!url` guard: None and «» → None with ZERO legs (the
    // serializeIcon leg NEVER runs — the guard precedes it; the
    // probe P3 null/empty witnesses).
    let none = RefCell::new(Vec::new());
    assert!(run_st(&none, 1, None, Some("L".to_string()), "data:x", false).is_none());
    assert_eq!(none.borrow().len(), 0);
    let empty = RefCell::new(Vec::new());
    assert!(run_st(
        &empty,
        1,
        Some(String::new()),
        Some("L".to_string()),
        "data:x",
        false
    )
    .is_none());
    assert_eq!(empty.borrow().len(), 0);
}

#[test]
fn scheme_regex_mirror() {
    // The /^https?:\/\//i mirror: ftp:// rejected; http:// +
    // https:// accepted; the /i flag — HTTPS:// + HtTp:// accepted
    // (the case-folding; the URL itself flows UNCHANGED).
    let bad = RefCell::new(Vec::new());
    assert!(run_st(&bad, 1, Some("ftp://x".to_string()), None, "", false).is_none());
    let http = run_st(
        &RefCell::new(Vec::new()),
        1,
        Some("http://x".to_string()),
        None,
        "",
        false,
    );
    assert_eq!(http.map(|t| t.url), Some("http://x".to_string()));
    let upper = run_st(
        &RefCell::new(Vec::new()),
        1,
        Some("HTTPS://x".to_string()),
        None,
        "",
        false,
    );
    assert_eq!(upper.map(|t| t.url), Some("HTTPS://x".to_string()));
    let mixed = run_st(
        &RefCell::new(Vec::new()),
        1,
        Some("HtTp://x".to_string()),
        None,
        "",
        false,
    );
    assert_eq!(mixed.map(|t| t.url), Some("HtTp://x".to_string()));
}

#[test]
fn verbatim_type_kind_pin() {
    // The VERBATIM «tab» type literal (the port-side data
    // contract — the JS `type: "tab"` key).
    let item = run_st(
        &RefCell::new(Vec::new()),
        1,
        Some("https://x".to_string()),
        None,
        "",
        false,
    );
    assert_eq!(item.map(|t| t.kind), Some("tab"));
}

#[test]
fn label_truthiness() {
    // The `if (label)` mirror: «» → the field stays None; a
    // non-empty label flows verbatim (the probe P3 witnesses).
    let empty = run_st(
        &RefCell::new(Vec::new()),
        1,
        Some("https://x".to_string()),
        Some(String::new()),
        "",
        false,
    );
    // The item EXISTS; the label field stays None («» skipped).
    assert_eq!(empty.map(|t| t.label), Some(None));
    let named = run_st(
        &RefCell::new(Vec::new()),
        1,
        Some("https://x".to_string()),
        Some("Lab".to_string()),
        "",
        false,
    );
    assert_eq!(named.map(|t| t.label), Some(Some("Lab".to_string())));
}

#[test]
fn image_and_pinned_legs() {
    // The image TRUTHINESS (the «» icon → None field) + the
    // isPinned flow + the leg count (serializeIcon runs EXACTLY
    // once — the JS order after the label check).
    let order = RefCell::new(Vec::new());
    let no_icon = run_st(
        &order,
        1,
        Some("https://x".to_string()),
        Some("L".to_string()),
        "",
        false,
    );
    // The item EXISTS; the image field stays None («» skipped).
    assert_eq!(no_icon.as_ref().map(|t| t.image.clone()), Some(None));
    assert_eq!(*order.borrow(), vec!["serIcon:1".to_string()]);
    let with_icon = run_st(
        &RefCell::new(Vec::new()),
        2,
        Some("https://x".to_string()),
        None,
        "data:img",
        true,
    );
    assert_eq!(
        with_icon.as_ref().map(|t| t.image.clone()),
        Some(Some("data:img".to_string()))
    );
    assert_eq!(with_icon.as_ref().map(|t| t.is_pinned), Some(true));
}

#[test]
fn literal_leg_counts() {
    // The count: the guard corners 0 legs; the full path exactly
    // 1 leg (the single serializeIcon delegation).
    let guard = RefCell::new(Vec::new());
    run_st(&guard, 1, Some("ftp://x".to_string()), None, "", false);
    assert_eq!(guard.borrow().len(), 0);
    let full = RefCell::new(Vec::new());
    run_st(&full, 1, Some("https://x".to_string()), None, "", false);
    assert_eq!(full.borrow().len(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard + the legs stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let out = run_st(&order, i, Some(format!("https://x{i}")), None, "", false);
        assert!(out.is_some(), "iteration {i}");
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        assert!(
            run_st(&guard, i, Some(format!("ftp://x{i}")), None, "", false).is_none(),
            "iteration {i}"
        );
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char url/label flow verbatim (the
    // port carries everything — no truncation).
    let long_url = format!("https://{}", "x".repeat(4090));
    let long_label = "z".repeat(4096);
    let item = run_st(
        &RefCell::new(Vec::new()),
        u64::MAX,
        Some(long_url.clone()),
        Some(long_label.clone()),
        "chrome://icon",
        true,
    );
    assert!(item.is_some(), "full path");
    let parts = item
        .as_ref()
        .map(|t| (t.url.clone(), t.label.clone(), t.image.clone()));
    assert_eq!(
        parts,
        Some((
            long_url,
            Some(long_label),
            Some("chrome://icon".to_string())
        ))
    );
}
