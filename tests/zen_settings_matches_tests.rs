// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::settings::matches;

/// Independent reference: manual char-level scan, no std substring
/// helpers — witnesses the same contract by a distinct code path.
fn reference_every_token_occurs(hay: &str, needles: &[&str]) -> bool {
    let hay_chars: Vec<char> = hay.chars().collect();
    needles.iter().all(|needle| {
        let nd_chars: Vec<char> = needle.chars().collect();
        if nd_chars.is_empty() {
            return true;
        }
        if nd_chars.len() > hay_chars.len() {
            return false;
        }
        (0..=(hay_chars.len() - nd_chars.len()))
            .any(|start| (0..nd_chars.len()).all(|k| hay_chars[start + k] == nd_chars[k]))
    })
}

#[test]
fn unit_every_word_must_occur_as_substring() {
    // Observed contract (`ZenSettingsFilter.mjs:154-156`):
    // `words.every(word => text.includes(word))` — true only when
    // every token is a plain substring of the text (case-sensitive,
    // no regex, no normalization).
    assert!(matches("zen settings window", &["zen", "settings"]));
    assert!(matches("zen settings window", &["settings"]));
    assert!(!matches("zen settings window", &["browser"]));
    assert!(!matches("zen settings window", &["zen", "tabs"]));
}

#[test]
fn contract_pinned_vacuous_truth_and_plain_substring() {
    // Pin 1: empty `words` is vacuously true — `Array.prototype
    // .every` on an empty array returns true (the observed
    // no-query state shows everything; `:142` `!rows.length ||`
    // short-circuit aside, the unit itself is vacuous-true).
    assert!(matches("any text", &[]));
    assert!(matches("", &[]));
    // Pin 2: the empty word occurs in every text (JS
    // `includes("")` is true; Rust `contains("")` is true).
    assert!(matches("abc", &[""]));
    assert!(matches("", &[""]));
    // Pin 3: plain substring, not whole-word, not regex —
    // metacharacters are literal.
    assert!(matches("settings", &["ttin"]));
    assert!(matches("a.b", &["."]));
    assert!(!matches("aXb", &["."]));
    // Pin 4: case-sensitive both sides (the consumers lowercase
    // the text via `textOf`/`toLowerCase`, the unit itself does
    // not fold case).
    assert!(!matches("Zen", &["zen"]));
    assert!(matches("zen", &["zen"]));
}

#[test]
fn exhaustive_small_domain_vs_independent_reference() {
    // Exhaustive domain: every string of length 0..=3 over the
    // alphabet {a, b, ""} (40 texts) against the independent
    // char-level reference, for single-token and two-token word
    // lists plus the empty list.
    let alphabet: [&str; 3] = ["a", "b", ""];
    let mut texts: Vec<String> = vec![String::new()];
    for len in 1..=3 {
        let mut prev: Vec<String> = texts.clone();
        for letter in ["a", "b"] {
            for base in &prev {
                let mut next = base.clone();
                next.push_str(letter);
                texts.push(next);
            }
        }
        let _ = len;
    }
    texts.sort();
    texts.dedup();
    assert_eq!(texts.len(), 15); // "", a, b, aa, ab, ba, bb, aaa..bbb
    let word_lists: Vec<Vec<&str>> = vec![
        vec![],
        alphabet.to_vec(),
        vec!["a", "b"],
        vec!["b", "a"],
        vec!["a", "a"],
        vec!["ab", "ba"],
        vec!["", "a"],
    ];
    let mut checked = 0usize;
    for text in &texts {
        for list in &word_lists {
            let refs: Vec<&str> = list.clone();
            let got = matches(text, &refs);
            let want = reference_every_token_occurs(text, &refs);
            assert_eq!(got, want, "text={text:?} words={refs:?}");
            checked += 1;
        }
        for word in &texts {
            let word: &str = word;
            let got = matches(text, &[word]);
            let want = reference_every_token_occurs(text, &[word]);
            assert_eq!(got, want, "text={text:?} word={word:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, texts.len() * (word_lists.len() + texts.len()));
}

#[test]
fn no_state_deterministic() {
    // Distinct invocations cannot drift: the unit is a pure
    // conjunction of substring tests — repeated calls with the
    // same inputs yield identical results.
    for _ in 0..3 {
        assert!(matches("zen settings", &["zen"]));
        assert!(!matches("zen settings", &["tabs"]));
        assert!(matches("x", &[]));
    }
}

#[test]
fn behavioral_consumer_branch_witness() {
    // Independent witness (distinct code path): the observed
    // consumers branch on the unit — `:105` label check, `:142`
    // `showAll = !rows.length || (heading && matches(...))`,
    // `:143` `groupMatches = showAll && matches(...)`, `:146`
    // `rowMatches = !hidden && (showAll || matches(...))`. The
    // ported value drives the observed shapes to the observed
    // outcomes (the `isHiddenWithin` host seam is outside the
    // witness shape).
    let rows: [&str; 2] = ["dark theme", "light theme"];
    let group_text = "dark theme light theme";
    let words = ["dark"];
    // Scenario A: heading contains the token -> showAll; group
    // and every row match.
    let heading_a = "dark appearance";
    let show_all_a = heading_a.is_empty() || matches(heading_a, &words);
    assert!(show_all_a);
    let group_matches_a = show_all_a && matches(group_text, &words);
    assert!(group_matches_a);
    let row_matches_a: Vec<bool> = rows
        .iter()
        .map(|row| show_all_a || matches(row, &words))
        .collect();
    assert_eq!(row_matches_a, vec![true, true]);
    // Scenario B: heading lacks the token -> showAll false; the
    // group short-circuits to false (`:143` `showAll &&`), rows
    // are evaluated individually (`:146` `showAll ||`).
    let heading_b = "appearance";
    let show_all_b = heading_b.is_empty() || matches(heading_b, &words);
    assert!(!show_all_b);
    let group_matches_b = show_all_b && matches(group_text, &words);
    assert!(!group_matches_b);
    let row_matches_b: Vec<bool> = rows
        .iter()
        .map(|row| show_all_b || matches(row, &words))
        .collect();
    assert_eq!(row_matches_b, vec![true, false]);
    // No-query shape: empty words -> everything shows.
    assert!(matches(heading_b, &[]));
    assert!(!matches("appearance", &["dark"]));
}

#[test]
fn family_pin_helper_constants_and_name_collision() {
    // Family pin: siblings of the module scope (observed only,
    // not ported): `textOf` (`:158-163`), `isHiddenWithin`
    // (`:165-172`), constants `kUnfilteredPanes` (`:12`),
    // `kMissAttribute` (`:13`). The observed name collision —
    // local `const matches` boolean inside `#filterShortcuts`
    // (`ZenSettingsShortcuts.mjs:373-376`) — is a different
    // meaning (per-row boolean), not this function; the unit
    // stays distinct from the carrier's other pinned shapes
    // (window_type/window_url literals, the `words` splitter).
    use rewritten_rust::zen::settings::{window_type, window_url, words};
    assert_ne!("matches", window_type());
    assert_ne!("matches", window_url());
    let token_list = words("  a b  ", |s| s.to_string());
    assert_eq!(token_list, vec!["a".to_string(), "b".to_string()]);
    let refs: Vec<&str> = token_list.iter().map(String::as_str).collect();
    assert!(matches("a b c", &refs));
    assert!(!matches("a c", &refs));
    assert_eq!("data-filter-miss".len(), 16);
}

#[test]
fn adversarial_payloads_total_no_panic() {
    // Security: adversarial payloads are compared, never
    // interpreted — NUL byte, regex metacharacters, traversal
    // segments, unicode, astral characters, ZWSP (not stripped),
    // 10 000-char string: every input yields a bool without
    // panic (the unit is total).
    let long = "z".repeat(10_000);
    let cases: [&str; 9] = [
        "a\0b",
        ".*",
        "(?i)",
        "../..",
        "тоггл",
        "🦀",
        "a\u{200B}b",
        "",
        "z",
    ];
    for case in cases {
        let result = matches(long.as_str(), &[case]);
        let _ = result;
        assert!(matches("🦀 crab", &["🦀"]));
        assert!(!matches("abc", &["\\d+"]));
    }
    assert!(matches(&long, &["zzz"]));
    assert!(!matches(&long, &["qqq"]));
    // Empty-word and empty-text extremes stay total.
    assert!(matches("", &["", ""]));
    assert!(!matches("", &[" "]));
}
