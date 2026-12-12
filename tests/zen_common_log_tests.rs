// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{log, PGO_LOG_PREFIX};

/// Run the unit; returns exactly what the `dump` target received.
fn run(message: &str) -> String {
    let mut captured = String::new();
    log(message, |dumped| captured = dumped);
    captured
}

/// Independent reference model: the template restated with its own copy of
/// the observed literals — a distinct code path from the unit.
fn reference_log(message: &str) -> String {
    format!("[ZenPGOTraining] {message}\n")
}

#[test]
fn unit_interpolates_between_prefix_and_newline() {
    // Observed contract (`ZenPGOTraining.sys.mjs:10-12`): the message sits
    // between the pinned prefix and the trailing newline.
    assert_eq!(run("hello"), "[ZenPGOTraining] hello\n");
}

#[test]
fn edge_empty_message_and_extremes() {
    // The empty message yields prefix + newline only; a long message and a
    // multi-byte-unicode message pass through verbatim (no truncation, no
    // re-encoding at the unit).
    assert_eq!(run(""), "[ZenPGOTraining] \n");
    let long = "x".repeat(1000);
    assert_eq!(run(&long), format!("[ZenPGOTraining] {long}\n"));
    assert_eq!(run("привет 🦊"), "[ZenPGOTraining] привет 🦊\n");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over message shapes against the reference template.
    let repeated = "y".repeat(257);
    for message in ["", "a", "hello world", "привет 🦊", repeated.as_str()] {
        assert_eq!(run(message), reference_log(message), "message={message:?}");
    }
}

#[test]
fn prefix_and_suffix_pin() {
    // The prefix literal pins character-wise (also as the exported const),
    // the suffix is the strict trailing newline, the middle is the message.
    assert_eq!(PGO_LOG_PREFIX, "[ZenPGOTraining] ");
    let out = run("mid");
    let prefix_len = "[ZenPGOTraining] ".len();
    assert!(out.starts_with("[ZenPGOTraining] "));
    assert!(out.ends_with('\n'));
    assert_eq!(&out[prefix_len..out.len() - 1], "mid");
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: the same message yields the same output on every
    // call; the unit keeps nothing between calls.
    for _ in 0..3 {
        assert_eq!(run("stable"), "[ZenPGOTraining] stable\n");
        assert_eq!(run(""), "[ZenPGOTraining] \n");
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — used as the message (the one string seam): each is
    // interpolated verbatim between prefix and newline — compared/formatted,
    // never interpreted. No DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let expected = format!("[ZenPGOTraining] {payload}\n");
        assert_eq!(run(payload), expected, "payload={payload:?}");
    }
}
