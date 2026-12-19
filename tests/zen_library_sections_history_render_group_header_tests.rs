// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderGroupHeader(key)` —
// src/zen/library/sections/ZenLibraryHistorySection.mjs:736-743
// (Q1624 — size 8): the h3 group header — THREE legs (typeof-number
// dispatch FIRST, then the string truthiness). Pins from probe
// b346_probe.js GH1-GH8 (Node v24 host-language reimplementation;
// NOT original-code runs). FAMILY: the B346 render template trio
// (decision 6 — QUESTIONS.md:205; the RenderNode descriptor is the
// B343 anchor downloads.rs:1079, sibling-module reference — the B344
// style). The formatDay leg rides as the pre-bound seam (the B343
// status_text precedent).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::history::{render_group_header, VisitsKey};
use std::cell::RefCell;

/// The run_-helper MIRRORS the port signature argument-for-argument
/// (the B270 convention — the argument order is structurally pinned).
fn run_render_group_header(key: &VisitsKey, format_day: impl FnOnce(i64) -> String) -> RenderNode {
    render_group_header(key, format_day)
}

/// The seam stub — «FD:» prefix + the raw day (the probe's fd stub).
fn fd(day: i64) -> String {
    format!("FD:{day}")
}

fn text(s: &str) -> RenderNode {
    RenderNode::Text(s.to_string())
}

fn h3(attrs: Vec<(&'static str, String)>, children: Vec<RenderNode>) -> RenderNode {
    RenderNode::Element {
        tag: "h3",
        attrs,
        children,
    }
}

/// IN-TEST independent reference for the original body (:736-743):
/// the type dispatch and the truthiness re-derived with explicit
/// concatenation and length comparison (NOT the port's match/guard/
/// is_empty form).
fn reference_header(key: &VisitsKey) -> RenderNode {
    match key {
        VisitsKey::Day(day) => {
            let joined = "FD:".to_string() + &day.to_string();
            h3(vec![], vec![text(&joined)])
        }
        VisitsKey::Site(site) => {
            if site.len() > 0 {
                h3(vec![], vec![text(site)])
            } else {
                h3(
                    vec![("data-l10n-id", "library-history-site-other".to_string())],
                    vec![],
                )
            }
        }
    }
}

#[test]
fn unit_day_key() {
    // GH1 (probe): the number key — the formatDay leg (h3, NO attrs,
    // the Text = the seam result).
    let key = VisitsKey::Day(1704067200000);
    let out = run_render_group_header(&key, fd);
    assert_eq!(out, h3(vec![], vec![text("FD:1704067200000")]));
}

#[test]
fn unit_site_key() {
    // GH2 (probe): the non-empty string — the TRUTHY leg (the Text =
    // the key itself, verbatim).
    let key = VisitsKey::Site("example.com".to_string());
    let out = run_render_group_header(&key, fd);
    assert_eq!(out, h3(vec![], vec![text("example.com")]));
}

#[test]
fn unit_site_empty_l10n() {
    // GH3 (probe): the EMPTY string — FALSY (B236) → the l10n «other»
    // leg (attr VERBATIM, children EMPTY).
    let key = VisitsKey::Site(String::new());
    let out = run_render_group_header(&key, fd);
    assert_eq!(
        out,
        h3(
            vec![("data-l10n-id", "library-history-site-other".to_string())],
            vec![]
        )
    );
}

#[test]
fn unit_day_zero_type_dispatch() {
    // GH4 (probe — the QUIRK pin): Day(0) — typeof 0 === "number" →
    // the formatDay leg (NOT the falsy leg — the TYPE dispatch fires
    // FIRST; the carrier has no falsy number).
    let key = VisitsKey::Day(0);
    let out = run_render_group_header(&key, fd);
    assert_eq!(out, h3(vec![], vec![text("FD:0")]));
}

#[test]
fn unit_seam_receives_raw_key() {
    // GH5 (probe): the seam receives the RAW day (no coercion inside
    // the port — the negative value passes through).
    let captured: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let key = VisitsKey::Day(-1000);
    let out = run_render_group_header(&key, |day| {
        captured.borrow_mut().push(day);
        fd(day)
    });
    assert_eq!(*captured.borrow(), vec![-1000i64]);
    assert_eq!(out, h3(vec![], vec![text("FD:-1000")]));
}

#[test]
fn unit_site_truthy_family() {
    // Family contrast (B236): EVERY non-empty string is TRUTHY —
    // «0», «false», whitespace ride as the Text leg (the JS truthiness
    // is the empty-string-only falsy case).
    for site in ["0", "false", " "] {
        let key = VisitsKey::Site(site.to_string());
        let out = run_render_group_header(&key, fd);
        assert_eq!(out, h3(vec![], vec![text(site)]), "site {site:?}");
    }
}

#[test]
fn unit_reference_domain_sweep() {
    // The independent reference agrees with the port over the carrier
    // domain (days: negative/zero/positive/MAX; sites: empty/short/
    // ASCII/Cyrillic) — the oracle leg (probe GH1-GH3 re-derived).
    let days = [0i64, 1, -1000, 1704067200000, i64::MAX, i64::MIN];
    for day in days {
        let key = VisitsKey::Day(day);
        assert_eq!(
            run_render_group_header(&key, fd),
            reference_header(&key),
            "day {day}"
        );
    }
    let sites = ["", "a", "0", "example.com", "Привет"];
    for site in sites {
        let key = VisitsKey::Site(site.to_string());
        assert_eq!(
            run_render_group_header(&key, fd),
            reference_header(&key),
            "site {site:?}"
        );
    }
}

#[test]
fn unit_purity_double_call() {
    // PURE: the key is read by reference; two calls with the same input
    // yield equal results (no hidden state — the seam is pure here).
    let key = VisitsKey::Site("example.com".to_string());
    let first = run_render_group_header(&key, fd);
    let second = run_render_group_header(&key, fd);
    assert_eq!(first, second);
    let day = VisitsKey::Day(42);
    assert_eq!(
        run_render_group_header(&day, fd),
        run_render_group_header(&day, fd)
    );
}

#[test]
fn unit_x1000_determinism() {
    // GH8 (probe): deterministic per key class over 1000 inputs.
    for i in 0..1000i64 {
        let key = if i % 3 == 0 {
            VisitsKey::Day(i)
        } else if i % 3 == 1 {
            VisitsKey::Site(format!("s{i}"))
        } else {
            VisitsKey::Site(String::new())
        };
        assert_eq!(
            run_render_group_header(&key, fd),
            run_render_group_header(&key, fd),
            "i {i}"
        );
    }
}
