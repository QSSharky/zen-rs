// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

//! Tests for the shared tool utilities in `tools::mod`: `py_splitlines`
//! (Python `str.splitlines()` semantics), the two UTF-8 decoders
//! (`errors='ignore'` and `utf-8-sig` + `errors='replace'`), `py_list_repr`,
//! and the `ToolError` display contract.
//!
//! Expected values were verified against CPython (`str.splitlines`,
//! `bytes.decode`).

use rewritten_rust::tools::{
    decode_utf8_ignore, decode_utf8_sig_replace, py_list_repr, py_splitlines, ToolError,
};

#[test]
fn unit_py_splitlines_basic() {
    assert_eq!(
        py_splitlines("a\n"),
        vec!["a"],
        "trailing newline: no empty piece"
    );
    assert_eq!(py_splitlines(""), Vec::<&str>::new(), "empty -> no lines");
    assert_eq!(
        py_splitlines("\n\n"),
        vec!["", ""],
        "two breaks -> two empty lines"
    );
    assert_eq!(py_splitlines("a\nb"), vec!["a", "b"]);
    assert_eq!(py_splitlines("no breaks"), vec!["no breaks"]);
}

#[test]
fn unit_py_splitlines_all_break_characters() {
    // Python splits on \n, \r, \r\n, \v, \f, \x1c-\x1e, \x85, \u2028, \u2029.
    assert_eq!(py_splitlines("a\r\nb"), vec!["a", "b"], "CRLF is ONE break");
    assert_eq!(py_splitlines("a\rb"), vec!["a", "b"]);
    assert_eq!(py_splitlines("a\r"), vec!["a"], "trailing lone CR");
    assert_eq!(py_splitlines("a\u{b}b"), vec!["a", "b"], "vertical tab");
    assert_eq!(py_splitlines("a\u{c}b"), vec!["a", "b"], "form feed");
    assert_eq!(py_splitlines("a\u{1c}b"), vec!["a", "b"], "file separator");
    assert_eq!(py_splitlines("a\u{1d}b"), vec!["a", "b"], "group separator");
    assert_eq!(
        py_splitlines("a\u{1e}b"),
        vec!["a", "b"],
        "record separator"
    );
    assert_eq!(py_splitlines("a\u{85}b"), vec!["a", "b"], "NEL");
    assert_eq!(
        py_splitlines("a\u{2028}b"),
        vec!["a", "b"],
        "line separator"
    );
    assert_eq!(
        py_splitlines("a\u{2029}b"),
        vec!["a", "b"],
        "paragraph separator"
    );
}

#[test]
fn unit_decode_utf8_ignore_drops_invalid() {
    // Python: b"abc\xffdef".decode("utf-8", "ignore") == "abcdef".
    assert_eq!(decode_utf8_ignore(b"abc\xffdef"), "abcdef");
    // Truncated trailing sequence: dropped entirely.
    assert_eq!(decode_utf8_ignore(b"caf\xe9"), "caf");
    assert_eq!(decode_utf8_ignore(b"\xe2\x82"), "");
    // Valid multi-byte sequences survive.
    assert_eq!(decode_utf8_ignore("a€z".as_bytes()), "a€z");
    assert_eq!(decode_utf8_ignore(b""), "");
    assert_eq!(decode_utf8_ignore(b"plain ascii"), "plain ascii");
}

#[test]
fn unit_decode_utf8_sig_replace_strips_bom_and_replaces() {
    // Python: encoding='utf-8-sig', errors='replace'.
    assert_eq!(
        decode_utf8_sig_replace(&[0xEF, 0xBB, 0xBF, b'a', b'b', b'c']),
        "abc"
    );
    assert_eq!(decode_utf8_sig_replace(&[0xEF, 0xBB, 0xBF]), "");
    // Invalid byte -> U+FFFD (one per invalid subsequence).
    assert_eq!(decode_utf8_sig_replace(b"abc\xff"), "abc\u{FFFD}");
    assert_eq!(decode_utf8_sig_replace(b"\xff\xfe"), "\u{FFFD}\u{FFFD}");
    // No BOM: plain lossy decode.
    assert_eq!(decode_utf8_sig_replace("привет".as_bytes()), "привет");
}

#[test]
fn unit_py_list_repr() {
    // Python list repr with single quotes.
    assert_eq!(py_list_repr(&[]), "[]");
    let one = vec!["applyOrdering".to_string()];
    assert_eq!(py_list_repr(&one), "['applyOrdering']");
    let two = vec!["a".to_string(), "b".to_string()];
    assert_eq!(py_list_repr(&two), "['a', 'b']");
}

#[test]
fn unit_tool_error_display_contract() {
    // The dispatcher prints these; the wording is part of the contract.
    assert_eq!(
        ToolError::Assert("boom".to_string()).to_string(),
        "assertion failed: boom"
    );
    assert_eq!(
        ToolError::Usage("bad flag".to_string()).to_string(),
        "usage error: bad flag"
    );
    assert_eq!(
        ToolError::Json("trailing comma".to_string()).to_string(),
        "json error: trailing comma"
    );
    assert_eq!(
        ToolError::Regex("([".to_string()).to_string(),
        "regex compile failed: (["
    );
    let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
    assert_eq!(ToolError::Io(io_err).to_string(), "io error: missing");
}

#[test]
fn security_inert_payloads_do_not_panic() {
    // Inert labelled payloads through every decoder/splitter; no panic.
    let payloads = [
        "; rm -rf /",
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "`$(whoami)`",
        "../../../etc/passwd",
    ];
    for p in payloads {
        let bytes = p.as_bytes();
        let _ = decode_utf8_ignore(bytes);
        let _ = decode_utf8_sig_replace(bytes);
        let _ = py_splitlines(p);
    }
    // Invalid UTF-8 payloads too.
    let _ = decode_utf8_ignore(&[0xC3, 0x28]); // truncated 2-byte sequence
    let _ = decode_utf8_sig_replace(&[0xC3, 0x28]);
}
