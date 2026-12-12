// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::words;
use std::cell::Cell;

/// Independent reference (distinct algorithm): ECMAScript
/// `split(/\s+/)` + `filter(Boolean)` semantics over the pinned
/// `\s` membership set (node v24.22.1 witness set), implemented as
/// a maximal-run scan instead of the unit's per-char split plus
/// non-empty filter.
fn reference_words(lowered: &str) -> Vec<String> {
    fn is_ws(c: char) -> bool {
        matches!(
            c,
            '\t' | '\n'
                | '\u{000B}'
                | '\u{000C}'
                | '\r'
                | ' '
                | '\u{00A0}'
                | '\u{1680}'
                | '\u{2000}'
                | '\u{2001}'
                | '\u{2002}'
                | '\u{2003}'
                | '\u{2004}'
                | '\u{2005}'
                | '\u{2006}'
                | '\u{2007}'
                | '\u{2008}'
                | '\u{2009}'
                | '\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
        )
    }
    let chars: Vec<char> = lowered.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if is_ws(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && !is_ws(chars[i]) {
            i += 1;
        }
        out.push(chars[start..i].iter().collect());
    }
    out
}

#[test]
fn unit_lower_then_split_filter_contract() {
    // Observed contract (`ZenSettingsFilter.mjs:52-54`): the
    // injected `lower` closure receives the raw input value exactly
    // once; its result is split on `\s+` runs and empty tokens are
    // dropped (`filter(Boolean)`).
    let mut seen: Option<String> = None;
    let result = words("Hello World", |v| {
        seen = Some(v.to_string());
        v.to_lowercase()
    });
    assert_eq!(seen.as_deref(), Some("Hello World"));
    assert_eq!(result, vec!["hello".to_string(), "world".to_string()]);
}

#[test]
fn whitespace_class_membership_pinned() {
    // Node v24.22.1 independent witness: each ES `\s` member splits
    // the token; U+0085 (NEL) and U+200B (ZWSP) do NOT (Rust
    // `char::is_whitespace` diverges on U+0085 — recorded, not
    // followed); ordinary letters never split.
    let members = [
        '\t', '\n', '\u{000B}', '\u{000C}', '\r', ' ', '\u{00A0}', '\u{1680}', '\u{2000}',
        '\u{200A}', '\u{2028}', '\u{2029}', '\u{202F}', '\u{205F}', '\u{3000}', '\u{FEFF}',
    ];
    for ws in members {
        let result = words(&format!("a{ws}b"), |v| v.to_string());
        assert_eq!(
            result,
            vec!["a".to_string(), "b".to_string()],
            "U+{:04X} must split",
            ws as u32
        );
    }
    let non_members = ['\u{0085}', '\u{200B}', 'x', '1'];
    for non in non_members {
        let result = words(&format!("a{non}b"), |v| v.to_string());
        assert_eq!(
            result,
            vec![format!("a{non}b")],
            "U+{:04X} must not split",
            non as u32
        );
    }
}

#[test]
fn edge_runs_leading_trailing_and_empty() {
    // Edge: empty input yields no tokens; whitespace-only input
    // yields none (every token is empty and filtered); leading,
    // trailing and run-boundary empties are dropped; U+FEFF is
    // whitespace (splits), U+0085 is not (glues).
    assert_eq!(words("", |v| v.to_string()), Vec::<String>::new());
    assert_eq!(words("   ", |v| v.to_string()), Vec::<String>::new());
    assert_eq!(words("\t\n\r ", |v| v.to_string()), Vec::<String>::new());
    assert_eq!(words("\u{FEFF}", |v| v.to_string()), Vec::<String>::new());
    assert_eq!(
        words("\u{0085}", |v| v.to_string()),
        vec!["\u{0085}".to_string()]
    );
    assert_eq!(words(" a ", |v| v.to_string()), vec!["a".to_string()]);
    assert_eq!(
        words("a  \t b", |v| v.to_string()),
        vec!["a".to_string(), "b".to_string()]
    );
    assert_eq!(
        words("a\u{0085} b", |v| v.to_string()),
        vec!["a\u{0085}".to_string(), "b".to_string()]
    );
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: identical inputs yield
    // identical outputs — witnessed by repeats around an unrelated
    // mutation of another string.
    let first = words("Mixed CASE Text", |v| v.to_lowercase());
    let mut unrelated = String::new();
    unrelated.push('z');
    let second = words("Mixed CASE Text", |v| v.to_lowercase());
    assert_eq!(first, second);
    assert_eq!(
        first,
        vec!["mixed".to_string(), "case".to_string(), "text".to_string()]
    );
}

#[test]
fn behavioral_exhaustive_small_domain_reference() {
    // Exhaustive domain (independent reference): every string of
    // length 0..=3 over the alphabet {a, SP, NEL, FEFF, TAB, NBSP}
    // — 1 + 6 + 36 + 216 = 259 strings — the unit output equals
    // the maximal-run-scan reference for the identity lower
    // closure, including every whitespace adjacency combination.
    let alphabet = ['a', ' ', '\u{0085}', '\u{FEFF}', '\t', '\u{00A0}'];
    let mut count = 0u64;
    for n in 0..=3 {
        let total = alphabet.len().pow(n as u32);
        for idx in 0..total {
            let mut s = String::new();
            let mut v = idx;
            for _ in 0..n {
                s.push(alphabet[v % alphabet.len()]);
                v /= alphabet.len();
            }
            let got = words(&s, |x| x.to_string());
            let want = reference_words(&s);
            assert_eq!(got, want, "mismatch for input {s:?}");
            count += 1;
        }
    }
    assert_eq!(count, 259);
}

#[test]
fn family_pin_consumer_shape_and_closure_contract() {
    // Family pin: the consumer `#onInput` (`:67-68`) branches on
    // `words.length` (`if (!words.length)` — the empty path);
    // siblings (observed only): `isActive` (`:48-50`), `clear`
    // (`:56-64`), `#filter` (`:96-132`) consume the token list.
    // Closure contract: exactly one call with the exact raw value.
    assert_eq!(words("", |v| v.to_string()).len(), 0);
    assert_eq!(words(" \t ", |v| v.to_string()).len(), 0);
    assert_eq!(words("solo", |v| v.to_string()).len(), 1);
    let calls = Cell::new(0u64);
    let mut seen: Option<String> = None;
    let result = words("raw VALUE", |v| {
        calls.set(calls.get() + 1);
        seen = Some(v.to_string());
        v.to_lowercase()
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(seen.as_deref(), Some("raw VALUE"));
    assert_eq!(result, vec!["raw".to_string(), "value".to_string()]);
}

#[test]
fn adversarial_payloads_exact_token_passthrough() {
    // Security: adversarial inputs pass through as tokens
    // byte-identical — NUL byte, traversal segments, slash runs,
    // unicode, 10 000-char token — no interpretation, no I/O; a
    // panicking lower closure propagates (the unit swallows
    // nothing) and later invocations still work.
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "событие", long.as_str()];
    for case in cases {
        let result = words(case, |v| v.to_string());
        if case.is_empty() {
            assert!(result.is_empty());
        } else {
            assert_eq!(result, vec![case.to_string()]);
        }
    }
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        words("boom", |_| -> String { panic!("boom") });
    }));
    assert!(panicked.is_err());
    let result = words("after-panic", |v| v.to_string());
    assert_eq!(result, vec!["after-panic".to_string()]);
}
