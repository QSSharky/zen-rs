// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of `formatRelativeTime` (queue Q1110, original
//! `src/zen/folders/ZenFolders.mjs:6-30`). That DONE row's Rust host
//! (`folders_manager.rs:31`) is an INCORRECT implementation, not a
//! println mock: seconds-based thresholds with a "seconds ago" bucket,
//! always-plural units and no month bucket — while the original floors
//! millisecond differences into second/minute/hour/day/month buckets,
//! returns "Just now" below 60 seconds, and pluralizes via the strict
//! `=== 1` check. The host and its internal test are LEFT UNTOUCHED
//! (P4 welcome lockWindowSize precedent: divergence recorded in
//! FINDINGS, host not fixed).
//!
//! Fidelity model: both operands are f64 milliseconds (JS `Date.now()`
//! and the timestamp argument are doubles). IEEE semantics are used
//! directly: `Math.floor` is `f64::floor`, the divisions and `<`
//! comparisons are the same IEEE operations, so NaN and Infinity fall
//! through EVERY guard (NaN < 60 is false, and so on) and reach the
//! month arm — the original prints "NaN months ago" / "Infinity months
//! ago" for those inputs, and so does this port (pinned by tests).
//! A future timestamp makes the difference negative: the seconds
//! guard catches it and the result is "Just now".
//!
//! Recorded divergence (FINDINGS, not modeled): JS `String(value)`
//! switches to exponential notation for magnitudes >= 1e21 ("1e+21
//! months ago") while Rust Display keeps positional notation.

/// JS `String(value)` for the values printed here: NaN prints "NaN"
/// and the infinities "Infinity"/"-Infinity" (Rust Display would print
/// "NaN"/"inf"/"-inf"); finite values are floored integers whose
/// positional decimal matches JS below 1e21.
fn js_number_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-Infinity".to_string()
        } else {
            "Infinity".to_string()
        };
    }
    format!("{}", value)
}

/// One `${value} unit${value === 1 ? "" : "s"} ago` template: the
/// singular suffix is chosen by STRICT equality with 1 (NaN and every
/// other value take the plural "s").
fn pluralized_ago(value: f64, unit: &str) -> String {
    let suffix = if value == 1.0 { "" } else { "s" };
    format!("{} {}{} ago", js_number_string(value), unit, suffix)
}

/// Clean-room `formatRelativeTime(timestamp)`. Original
/// `ZenFolders.mjs:6-30`: `now = Date.now()` (an input here — the
/// original reads the clock at call time), floor-based buckets
/// seconds -> minutes -> hours -> days -> months, the guards
/// `< 60 / < 60 / < 24 / < 30` with "Just now" first, and the final
/// month bucket has NO upper bound. details: FUNCTIONS.md
/// (format_relative_time).
#[must_use]
pub fn format_relative_time(now_ms: f64, timestamp: f64) -> String {
    // const sec = Math.floor((now - timestamp) / 1000);
    let sec = ((now_ms - timestamp) / 1000.0).floor();
    if sec < 60.0 {
        return "Just now".to_string();
    }

    // const min = Math.floor(sec / 60);
    let min = (sec / 60.0).floor();
    if min < 60.0 {
        return pluralized_ago(min, "minute");
    }

    // const hour = Math.floor(min / 60);
    let hour = (min / 60.0).floor();
    if hour < 24.0 {
        return pluralized_ago(hour, "hour");
    }

    // const day = Math.floor(hour / 24);
    let day = (hour / 24.0).floor();
    if day < 30.0 {
        return pluralized_ago(day, "day");
    }

    // const month = Math.floor(day / 30); — no final guard.
    let month = (day / 30.0).floor();
    pluralized_ago(month, "month")
}
