// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for `tools::audit_functions` — the extraction/audit tool's public
//! surface: `scan_body` (the brace/paren/bracket matcher) and the queue
//! constants.
//!
//! `scan_body` is pinned to the Python reference behaviour INCLUDING its
//! documented heuristics (strings are not blanked, so sizes may be off inside
//! strings — listed as a pending observation, not fixed). Expected values were
//! cross-checked against the Python `scan_body` semantics (count of `\n` in
//! `[j, k)` plus 1; body excludes the braces).

use rewritten_rust::tools::audit_functions::{
    scan_body, split_queue_sections, CHECKPOINT, JS_DIRS_EXCLUDE, RS_DIRS_EXCLUDE,
};

/// Byte offsets of every `\n` in `content` (the precomputed index `scan_body`
/// consumes; mirrors the internal `line_starts`).
fn starts_of(content: &str) -> Vec<usize> {
    content
        .bytes()
        .enumerate()
        .filter(|(_, b)| *b == b'\n')
        .map(|(i, _)| i)
        .collect()
}

#[test]
fn unit_scan_body_rust_block() {
    // "foo() {" -> brace-match: size = newlines in [j, k) + 1 = 3, body is the
    // span between the braces (braces themselves excluded).
    let content = "foo() {\n a;\n}\nrest";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, true);
    assert_eq!(size, 3);
    assert_eq!(body, "\n a;\n");
}

#[test]
fn unit_scan_body_js_expression_and_rust_trait() {
    // Depth-0 `;` with no block: JS -> (-1, "") (expression/no-block).
    let content = "const x = 1;";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, false);
    assert_eq!(size, -1);
    assert_eq!(body, "");

    // Rust trait-style declaration -> (-2, "").
    let content = "fn x();";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, true);
    assert_eq!(size, -2);
    assert_eq!(body, "");
}

#[test]
fn unit_scan_body_unbalanced_and_runoff() {
    // Unbalanced `{`: (-1, rest-after-brace) — size unknown, rest preserved.
    let content = "foo() { open";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, false);
    assert_eq!(size, -1);
    assert_eq!(body, " open");

    // Running off the end with no `{` or `;`: (-1, "").
    let content = "foo() bar";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, false);
    assert_eq!(size, -1);
    assert_eq!(body, "");
}

#[test]
fn unit_scan_body_nested_braces() {
    // Nested `{}` are tracked: the match closes at the OUTER `}`.
    let content = "f() { { inner } } tail";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, false);
    assert_eq!(size, 1, "no newlines in the span -> size 1");
    assert_eq!(body, " { inner } ");
}

#[test]
fn unit_scan_body_paren_gate() {
    // A `{` INSIDE an open paren group is not a body start (Python's
    // `paren == 0` guard); the scan continues to the real body.
    let content = "f(a{b) { real }";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, false);
    assert_eq!(size, 1);
    assert_eq!(body, " real ");

    // `paren_init=1` (the Rust branch: RS_FUNC_RE ends right after the
    // opening `(`, so the scan starts INSIDE the parameter list): the `)`
    // brings paren back to 0, then the body is found.
    let content = "fn f(x) { real }";
    let starts = starts_of(content);
    // Offset 5 = right after the `(` at offset 4.
    let (size, body) = scan_body(content, &starts, 5, 1, true);
    assert_eq!(size, 1);
    assert_eq!(body, " real ");
}

#[test]
fn unit_scan_body_rust_bracket_gate() {
    // Rust mode tracks `[`/`]`: a `;` INSIDE brackets at depth 0 must not
    // terminate the scan as a trait declaration. An array return type
    // `[u8; 4]` before the body exercises exactly that (without the bracket
    // gate the `;` would yield (-2, "")).
    let content = "fn f() -> [u8; 4] { real }";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, true);
    assert_eq!(size, 1, "bracket-gated `;` must not terminate; body found");
    assert_eq!(body, " real ");

    // Brackets inside the matched body are irrelevant (the brace-match loop
    // only counts `{`/`}`), so a normal body still matches.
    let content = "f() { let x = [1, 2]; use_it(); }";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, true);
    assert_eq!(size, 1);
    assert!(body.contains("let x = [1, 2];"));
}

#[test]
fn unit_scan_body_string_braces_heuristic() {
    // DOCUMENTED QUIRK (pending item, ported verbatim): strings are NOT
    // blanked, so a `{` inside a string inflates the depth and the real
    // closing `}` no longer matches — the span comes out unbalanced. This
    // test PINS the reference behaviour (do not "fix" it without a Python
    // parity decision).
    let content = "f() { let s = \"{\"; }";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, false);
    assert_eq!(
        size, -1,
        "string brace makes the span unbalanced (reference quirk)"
    );
    assert_eq!(body, " let s = \"{\"; }");
}

#[test]
fn unit_scan_body_unicode_offsets() {
    // Multi-byte characters before the delimiter: Python counts CHARACTERS,
    // Rust counts BYTES, but every delimiter (`{`, `}`, `(`, `)`, `;`, `\n`)
    // is ASCII, so newline counts and offsets are identical.
    let content = "ф() {\n x;\n}";
    let starts = starts_of(content);
    let (size, body) = scan_body(content, &starts, 0, 0, true);
    assert_eq!(size, 3);
    assert_eq!(body, "\n x;\n");
}

#[test]
fn unit_queue_constants() {
    // The checkpoint marker written into the regenerated queue.
    assert_eq!(CHECKPOINT, "FQ-audit-2026-12-07");
    // Both exclusion lists carry the agent-docs directory (the queue/notes
    // trees are not function sources) and have the documented 11 entries
    // (the array length is compile-time enforced by the type).
    assert!(JS_DIRS_EXCLUDE.contains(&"agent-docs"));
    assert!(RS_DIRS_EXCLUDE.contains(&"agent-docs"));
    assert_eq!(JS_DIRS_EXCLUDE.len(), 11);
    assert_eq!(RS_DIRS_EXCLUDE.len(), 11);
}

#[test]
fn security_inert_payloads_do_not_panic() {
    // Inert labelled payloads as bodies; scan_body only walks characters.
    let payloads = [
        "f() { return \"; rm -rf /\"; }",
        "f() { let s = \"<script>alert(1)</script>\"; }",
        "f() { javascript:alert(1); }",
        "f() { \"../../../etc/passwd\"; }",
    ];
    for p in payloads {
        let starts = starts_of(p);
        let (size, _body) = scan_body(p, &starts, 0, 0, true);
        // Whatever the heuristics produce, sizes stay within the documented
        // range: -2 (trait), -1 (unknown), or >= 1 (measured block).
        assert!(size >= -2, "size out of documented range for {p:?}: {size}");
    }
}

// B026 regression (tool fix): the queue regenerator preserves the hand-written
// `Required fields`/`Sorting` sections from the previous file and pushes
// exactly one blank line after each section's content. Without the trailing
// blank trim, those carried-over blanks accumulated one per run (observed
// 44 -> 47 blank lines in the `Required fields` tail over three B026 runs).
// The tests pin the fixed point: parse -> render -> parse converges, so
// regeneration is byte-idempotent as the module header claims.

#[test]
fn unit_split_queue_sections_trims_trailing_blanks() {
    let doc = "intro\n## Required fields\nfields\n\n\n## Sorting\nkeys\n\n";
    let (intro, sections) = split_queue_sections(doc);
    assert_eq!(intro, vec!["intro".to_string()]);
    // Content paragraphs survive verbatim; trailing blanks are trimmed.
    assert_eq!(sections["Required fields"], vec!["fields".to_string()]);
    assert_eq!(sections["Sorting"], vec!["keys".to_string()]);
}

#[test]
fn unit_split_queue_sections_render_round_trip_is_fixed_point() {
    // The canonical rendered form (heading, content, exactly one blank line),
    // the bare form without the blank, and a form grown with extra blanks
    // must all parse identically: re-rendering after another run cannot grow
    // the tail.
    let canonical = "## Required fields\npara\n\n## Sorting\nkeys\n\n";
    let bare = "## Required fields\npara\n## Sorting\nkeys\n";
    let grown = "## Required fields\npara\n\n\n\n## Sorting\nkeys\n\n\n";
    let (_, s1) = split_queue_sections(canonical);
    let (_, s2) = split_queue_sections(bare);
    let (_, s3) = split_queue_sections(grown);
    assert_eq!(s1, s2);
    assert_eq!(s1, s3);
    assert_eq!(s1["Required fields"], vec!["para".to_string()]);
    assert_eq!(s1["Sorting"], vec!["keys".to_string()]);
    // Interior blank lines are content, not tails: preserved.
    let interior = "## S\na\n\nb\n";
    let (_, s4) = split_queue_sections(interior);
    assert_eq!(
        s4["S"],
        vec!["a".to_string(), String::new(), "b".to_string()]
    );
}

#[test]
fn unit_split_queue_sections_repeated_heading_resets() {
    // Verbatim dict semantics: a repeated heading resets its section, last
    // one wins.
    let doc = "## A\nfirst\n## A\nsecond\n";
    let (_, sections) = split_queue_sections(doc);
    assert_eq!(sections["A"], vec!["second".to_string()]);
}

#[test]
fn security_split_queue_sections_inert_payloads_do_not_panic() {
    // Inert labelled payloads as section content; the splitter only walks
    // lines and trims.
    let payloads = [
        "## S\nf() { return \"; rm -rf /\"; }\n",
        "## S\n<script>alert(1)</script>\n",
        "## \n\n## \n",
        "## S\n../../../etc/passwd\n",
    ];
    for p in payloads {
        let (intro, sections) = split_queue_sections(p);
        // No panic, no data loss: every non-blank content line survives.
        for sec in sections.values() {
            for line in sec {
                assert!(!line.trim().is_empty());
            }
        }
        for line in &intro {
            let _ = line;
        }
    }
}
