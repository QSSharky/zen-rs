// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `formatValueSync(l10nId)` —
// `src/zen/urlbar/ZenUBGlobalActions.sys.mjs:347`
// (Q3099 — size 3, the urlbar global-actions family quartet).
// Citation: ZenUBGlobalActions.sys.mjs:347 — the queue row Q3099
// (own line, exact). The one-hop l10n seam shape follows
// download_string (Q1104). Pins from probe b348_probe.js FV1–FV7
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::urlbar::format_value_sync;
use std::cell::{Cell, RefCell};

fn run_format_value_sync(l10n_id: &str, l10n_format: impl FnOnce(&str) -> String) -> String {
    format_value_sync(l10n_id, l10n_format)
}

#[test]
fn unit_seam_receives_id_verbatim() {
    // FV1: the seam receives the l10n id VERBATIM (the recorded
    // argument — the enable-pins precedent: no trim, no transform).
    let seen = RefCell::new(String::new());
    let out = run_format_value_sync("zen-action-focus-on", |id| {
        seen.replace(id.to_string());
        "X".to_string()
    });
    assert_eq!(out, "X");
    assert_eq!(seen.borrow().as_str(), "zen-action-focus-on");
}

#[test]
fn unit_result_rides_verbatim() {
    // FV2: the seam result rides VERBATIM (identity — unicode and
    // the em-dash included).
    let out = run_format_value_sync("k", |_| "Привет — world".to_string());
    assert_eq!(out, "Привет — world");
}

#[test]
fn unit_seam_called_once() {
    // FV3: the seam runs EXACTLY ONCE per call.
    let calls = Cell::new(0usize);
    let _out = run_format_value_sync("k", |_| {
        calls.set(calls.get() + 1);
        "v".to_string()
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_empty_result_passes() {
    // FV4: an EMPTY seam result rides verbatim (no falsy leg —
    // the one-hop is a pure pass-through; the caching quirk lives
    // in label_for Q3100, NOT here).
    let out = run_format_value_sync("k", |_| String::new());
    assert_eq!(out, "");
}

#[test]
fn unit_two_ids_two_legs() {
    // FV5: two different ids — two verbatim legs (order + values).
    let first = run_format_value_sync("first", |id| format!("a:{id}"));
    let second = run_format_value_sync("second", |id| format!("b:{id}"));
    assert_eq!(first, "a:first");
    assert_eq!(second, "b:second");
}

#[test]
fn unit_punctuation_no_escaping() {
    // FV6: punctuation rides UNESCAPED (the XUL-escaping family is
    // createValidXULText Q0820 — a DIFFERENT unit; this hop carries
    // the raw l10n answer).
    let out = run_format_value_sync("k", |_| "&<>\n\t".to_string());
    assert_eq!(out, "&<>\n\t");
}

#[test]
fn unit_unicode_passthrough() {
    // The unicode seam-limit note (the B343 precedent): the answer
    // rides byte-for-byte — no normalization on either hop (the
    // established non-ASCII set: Cyrillic + Latin-1 + em-dash —
    // CJK is FORBIDDEN repo-wide, the mission rule).
    let out = run_format_value_sync("k", |_| "café — Привет — мир".to_string());
    assert_eq!(out, "café — Привет — мир");
}

#[test]
fn purity_1000_deterministic() {
    // FV7: x1000 — deterministic per id.
    for i in 0..1000 {
        let id = format!("id{i}");
        assert_eq!(
            run_format_value_sync(&id, |x| x.to_uppercase()),
            id.to_uppercase(),
            "nondeterministic at i={i}"
        );
    }
}
