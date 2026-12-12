// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::rc::Rc;

use rewritten_rust::zen::common::{get_open_uilink_where, MozBrowser};

fn reference_dispatch(seen: &Cell<usize>) {
    // Independent test reference for
    // `getOpenUILinkWhere(url, browser, openUILinkWhere) { return
    //   this.#urlbar.getOpenUILinkWhere(url, browser, openUILinkWhere); }`
    // (ZenUIManager.mjs:642-644): one call = exactly one target dispatch
    // with the same three arguments; the returned String is the target's
    // result verbatim.
    seen.set(seen.get() + 1);
}

#[test]
fn unit_resolves_exactly_once_and_returns_target_result() {
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let browser = MozBrowser;
    let result = get_open_uilink_where(
        "https://example.org/",
        &browser,
        "current",
        move |_, _, _| {
            recorder.set(recorder.get() + 1);
            "tab".to_string()
        },
    );
    assert_eq!(calls.get(), 1);
    assert_eq!(result, "tab");
}

#[test]
fn edge_repeated_calls_are_independent() {
    // No hidden state, no dedup: every call dispatches once.
    let calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&calls);
    let browser = MozBrowser;
    let first = get_open_uilink_where("https://a.example/", &browser, "tab", move |_, _, _| {
        recorder.set(recorder.get() + 1);
        "tab".to_string()
    });
    let recorder = Rc::clone(&calls);
    let browser = MozBrowser;
    let second = get_open_uilink_where("https://b.example/", &browser, "window", move |_, _, _| {
        recorder.set(recorder.get() + 1);
        "window".to_string()
    });
    assert_eq!(calls.get(), 2);
    assert_eq!(first, "tab");
    assert_eq!(second, "window");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let impl_calls = Rc::new(Cell::new(0usize));
    let recorder = Rc::clone(&impl_calls);
    let browser = MozBrowser;
    let result = get_open_uilink_where(
        "https://example.org/",
        &browser,
        "current",
        move |_, _, _| {
            recorder.set(recorder.get() + 1);
            "current".to_string()
        },
    );

    let ref_calls = Cell::new(0usize);
    reference_dispatch(&ref_calls);

    assert_eq!(impl_calls.get(), ref_calls.get());
    assert_eq!(ref_calls.get(), 1);
    assert_eq!(result, "current");
}

#[test]
fn unit_forwards_all_three_arguments_verbatim() {
    // Observed contract: url, browser and openUILinkWhere reach the target
    // unchanged (ZenUIManager.mjs:643 forwards all three); the browser is
    // an opaque carrier (members not observed at this position), so its
    // identity is checked by equality.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let browser = MozBrowser;
    let _ = get_open_uilink_where(
        "https://example.org/",
        &browser,
        "current",
        move |url, b, where_| {
            recorder.set(url == "https://example.org/" && *b == browser && where_ == "current");
            "current".to_string()
        },
    );
    assert!(seen.get());
}

#[test]
fn security_inert_payloads_are_plain_data() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` as url / openUILinkWhere strings are forwarded verbatim
    // and never parsed, never executed — the delegation has no consumer of
    // their content (the controller's own parsing is a separate position,
    // `ZenUrlbarController.mjs:420-435`). No DOM, no FFI, no command
    // execution, no panic.
    let seen = Rc::new(Cell::new(false));
    let recorder = Rc::clone(&seen);
    let browser = MozBrowser;
    let result = get_open_uilink_where(
        "<script>alert(1)</script>",
        &browser,
        "; rm -rf /",
        move |url, _, where_| {
            recorder.set(url == "<script>alert(1)</script>" && where_ == "; rm -rf /");
            where_.to_string()
        },
    );
    assert!(seen.get());
    assert_eq!(result, "; rm -rf /");
}

#[test]
fn security_javascript_scheme_is_data_not_scheme() {
    // `javascript:` as openUILinkWhere stays data: the unit returns it
    // verbatim (observed fall-through `return openUILinkWhere;` at
    // `ZenUrlbarController.mjs:434` is the target's business, not the
    // delegation's).
    let browser = MozBrowser;
    let result = get_open_uilink_where(
        "https://example.org/",
        &browser,
        "javascript:",
        move |_, _, w| w.to_string(),
    );
    assert_eq!(result, "javascript:");
}
