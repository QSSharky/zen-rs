// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shareBoost(parentWindow, boost, browser =
// null)` — `src/zen/boosts/ZenBoostsManager.sys.mjs:809` (queue row
// Q0562 — own line, exact, no range; size 6): ONE delegation to
// `parentWindow.gDialogBox.open(URL, { parentWindow, browser, boost })`.
// Pins from probe b245_probe.js S1–S6 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{
    share_boost, ShareBoostData, ShareBoostDialogArgs, ShareBoostEntry, ShareDialogBoost,
};
use std::cell::RefCell;

/// The observed boost carrier (:807 doc «The boost: { id, domain,
/// boostEntry }» — the ShareDialogBoost shape).
fn sample_boost() -> ShareDialogBoost {
    ShareDialogBoost {
        id: "boost-1".to_string(),
        domain: "example.com".to_string(),
        boost_entry: ShareBoostEntry {
            boost_data: ShareBoostData {
                boost_name: "probe".to_string(),
            },
        },
    }
}

/// Recording seam for `parentWindow.gDialogBox.open`: captures the URL
/// and the argument object, returns the host handle passed in.
fn recording_open<'a>(
    url_out: &'a RefCell<Option<String>>,
    args_out: &'a RefCell<Option<(u64, Option<u64>, ShareDialogBoost)>>,
    handle: u64,
) -> impl for<'x> FnOnce(&str, ShareBoostDialogArgs<'x>) -> u64 + 'a {
    move |url: &str, args: ShareBoostDialogArgs| {
        *url_out.borrow_mut() = Some(url.to_string());
        *args_out.borrow_mut() = Some((args.parent_window, args.browser, args.boost.clone()));
        handle
    }
}

/// Independent test reference for the original body
/// (ZenBoostsManager.sys.mjs:809-814): the URL literal + the three-field
/// argument object + the open-result passthrough.
fn reference_share_boost(
    parent_window: u64,
    boost: &ShareDialogBoost,
    browser: Option<u64>,
    open: &dyn Fn(&str, (u64, Option<u64>, &ShareDialogBoost)) -> u64,
) -> u64 {
    let url = "chrome://browser/content/zen-components/windows/zen-boost-share.xhtml";
    open(url, (parent_window, browser, boost))
}

#[test]
fn unit_url_verbatim() {
    // Probe S1: the URL literal is port-owned VERBATIM.
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 7);
    let _r = share_boost(1, &boost, None, open);
    assert_eq!(
        url_out.borrow().as_deref(),
        Some("chrome://browser/content/zen-components/windows/zen-boost-share.xhtml")
    );
}

#[test]
fn unit_args_parent_window_passthrough() {
    // Probe S2: parentWindow rides into the argument object UNCHANGED
    // (the same handle the JS reads as the gDialogBox receiver).
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 7);
    let _r = share_boost(42, &boost, None, open);
    let (parent_window, _, _) = args_out.borrow().clone().expect("args recorded");
    assert_eq!(parent_window, 42);
}

#[test]
fn unit_args_browser_default_none() {
    // Probe S3: the JS default `browser = null` → the carrier's None.
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 7);
    let _r = share_boost(1, &boost, None, open);
    let (_, browser, _) = args_out.borrow().clone().expect("args recorded");
    assert_eq!(browser, None);
}

#[test]
fn unit_args_browser_value() {
    // Probe S6: a supplied browser value passes through as-is.
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 7);
    let _r = share_boost(1, &boost, Some(99), open);
    let (_, browser, _) = args_out.borrow().clone().expect("args recorded");
    assert_eq!(browser, Some(99));
}

#[test]
fn unit_args_boost_identity() {
    // Probe S2 (boost leg): the boost object rides into the argument
    // object (the carrier PartialEq — the field-level identity).
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 7);
    let _r = share_boost(1, &boost, None, open);
    let (_, _, boost_arg) = args_out.borrow().clone().expect("args recorded");
    assert_eq!(boost_arg, boost);
}

#[test]
fn unit_return_passthrough() {
    // Probe S4: the port returns the open call's result UNCHANGED (the
    // Promise handle is host-side — the B224 convention).
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 42);
    let r = share_boost(1, &boost, None, open);
    assert_eq!(r, 42);
}

#[test]
fn unit_open_called_once() {
    // Probe S5: exactly ONE open call with exactly the two arguments
    // (url, args) — the port adds no legs of its own.
    let url_out = RefCell::new(None);
    let args_out = RefCell::new(None);
    let calls = RefCell::new(0usize);
    let boost = sample_boost();
    let open = recording_open(&url_out, &args_out, 7);
    // Wrap the recording seam to count invocations.
    let counting = |url: &str, args: ShareBoostDialogArgs| {
        *calls.borrow_mut() += 1;
        open(url, args)
    };
    let _r = share_boost(1, &boost, None, counting);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_reference_matrix() {
    // The port equals the independent reference over the window ×
    // browser matrix (the boost carrier is fixed).
    let boost = sample_boost();
    for parent_window in [1u64, 42, u64::MAX] {
        for browser in [None, Some(99)] {
            let url_out = RefCell::new(None);
            let args_out = RefCell::new(None);
            let open = recording_open(&url_out, &args_out, 7);
            let port_r = share_boost(parent_window, &boost, browser, open);
            let ref_r = reference_share_boost(parent_window, &boost, browser, &|url: &str,
                                                                                (pw, br, b): (
                u64,
                Option<u64>,
                &ShareDialogBoost,
            )| {
                assert_eq!(
                    url,
                    "chrome://browser/content/zen-components/windows/zen-boost-share.xhtml"
                );
                assert_eq!(pw, parent_window);
                assert_eq!(br, browser);
                assert_eq!(b, &boost);
                7
            });
            assert_eq!(port_r, ref_r);
        }
    }
}
