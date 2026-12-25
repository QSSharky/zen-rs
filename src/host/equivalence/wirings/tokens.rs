// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The TOKENS family wirings — INTEGRATION-196
//! (the ONE wired queue row over tokens.mjs: cssValue Q3042
//! :85-90 — css_ops.rs :51, the B362 port; the dedicated
//! witness bin zen_tokens_css_value_tests, nine tests). The
//! scope note of the batch: the pointer-196 leader ZenTabRenamer
//! Q3037 halt turned out to be a SCAFFOLDING stub (the
//! println! placeholder of tab_renamer.rs — no seam surface, no
//! dedicated bin; the B178 / b358 precedent keeps it UNTOUCHED
//! as the intentional remainder).
//!
//! The cell is the PURE port shape: the typeof check (:86)
//! rides the HOST seam as the tagged carrier (light + dark
//! present -> the object leg; otherwise the as-is leg), so
//! the wire has NO legs — the result carries the CSS string
//! (the object leg formats the VERBATIM light-dark() template
//! with the comma-SPACE separator; NO escaping — the raw
//! characters interpolate; the empty legs ride raw; the plain
//! leg returns the value AS-IS). QUIRKS recorded NOT fixed
//! (port docs): the JS null value would take the object leg
//! into a TypeError (the port domain excludes null); NUMBER
//! values stringify on the host seam.
//! Witness: the dedicated bin (9 tests — the bin IS the
//! contract table; the purity/independence probes stay
//! witness-only).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::tokens::css_ops::{css_value, TokenValue};
use serde_json::Value;

/// The file-local string reader (the raw legs, borrowed from
/// the trace — the carrier holds the borrow until the port
/// call; the house f_* pattern — a module-private DUPLICATE
/// of the home name).
fn f_str<'v>(call: &'v Value, key: &str) -> &'v str {
    call[key]
        .as_str()
        .expect("the tokens-css-value trace carries the string field")
}

/// The file-local optional-string reader (absent or null ->
/// None — the carrier-tag dispatch; the house f_* pattern — a
/// module-private DUPLICATE of the home name).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_str()
                .expect("the tokens-css-value trace carries the string field")
                .to_string(),
        ),
    }
}

// ================================================================
// The css-value cell (Q3042)
// ================================================================

/// The Q3042 css_value wiring — the two-leg selection
/// (:85-90): the carrier tag rides in (light + dark present ->
/// the object leg; otherwise the as-is leg), the CSS string
/// rides out; NO seam legs (the pure port).
pub(in crate::host::equivalence) fn wire_tokens_css_value(spec: &TraceSpec) -> Verdict {
    let light = f_opt_str(&spec.call, "light");
    let dark = f_opt_str(&spec.call, "dark");
    let carrier = match (&light, &dark) {
        (Some(l), Some(d)) => TokenValue::Theme {
            light: l.as_str(),
            dark: d.as_str(),
        },
        _ => TokenValue::Plain(f_str(&spec.call, "value")),
    };
    let out = css_value(carrier);
    let result = serde_json::json!({
        "value": out,
    });
    let observed: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}
